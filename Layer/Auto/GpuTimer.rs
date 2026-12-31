// GpuTimer.rs - stamps the GPU clock around the game's
// work and logs how long the GPU was busy per frame.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use crate::pick_scale::scale;
use crate::spare_image::load_calls;
use ash::vk::{self, Handle};
use std::collections::BTreeMap;
use std::mem::transmute;
use std::ptr::null;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SLOTS: u32 = 256;
// A frame is added up this many frames later, when its stamps have been read.
const READ_DELAY: u32 = 6;
const LOG_EVERY: Duration = Duration::from_secs(2);
// Every Vulkan timestamp has at least 36 good bits.
const GOOD_BITS: u64 = (1 << 36) - 1;

const BEGIN_BUFFER: u8 = 0;
const END_BUFFER: u8 = 1;
const SUBMIT: u8 = 2;
const PRESENT: u8 = 3;

#[derive(Clone, Copy)]
struct Slot {
    index: u32,
    frame: Option<u32>,
}

struct Timer {
    device: vk::Device,
    calls: ash::DeviceFnV1_0,
    pool: vk::QueryPool,
    slots: BTreeMap<u64, Slot>,
    frames: BTreeMap<u32, Vec<(u64, u64)>>,
    number: u32,
    busy_ticks: u64,
    counted: u32,
    fresh_ticks: u64,
    fresh_counted: u32,
    presents: u32,
    since: Instant,
}

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static PERIODS: Mutex<BTreeMap<usize, f32>> = Mutex::new(BTreeMap::new());
static TIMERS: Mutex<BTreeMap<usize, Timer>> = Mutex::new(BTreeMap::new());

// remember_period: keeps the nanoseconds per GPU tick; calls dispatch_key, insert.
pub unsafe fn remember_period(device: vk::Device, nanoseconds: f32) {
    if let Ok(mut periods) = PERIODS.lock() {
        periods.insert(unsafe { dispatch_key(device) }, nanoseconds);
    }
}

// hook: saves the next function and gives ours; calls dispatch_key, make_timer.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkBeginCommandBuffer" => (BEGIN_BUFFER, begin_buffer as *const ()),
        b"vkEndCommandBuffer" => (END_BUFFER, end_buffer as *const ()),
        b"vkQueueSubmit" => (SUBMIT, submit as *const ()),
        b"vkQueuePresentKHR" => (PRESENT, present as *const ()),
        _ => return found,
    };
    unsafe {
        let key = dispatch_key(device);
        if slot == BEGIN_BUFFER {
            make_timer(device, key);
        }
        let Ok(mut table) = NEXT.lock() else {
            return found;
        };
        table.insert((key, slot), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(ours)
    }
}

// make_timer: creates the query pool once per device; calls load_calls, create_query_pool.
unsafe fn make_timer(device: vk::Device, key: usize) {
    let Ok(mut timers) = TIMERS.lock() else {
        return;
    };
    if timers.contains_key(&key) {
        return;
    }
    let Some(calls) = (unsafe { load_calls(device) }) else {
        return;
    };
    let info = vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(SLOTS * 2);
    let mut pool = vk::QueryPool::null();
    if unsafe { (calls.create_query_pool)(device, &info, null(), &mut pool) } != vk::Result::SUCCESS {
        return;
    }
    let timer = Timer {
        device,
        calls,
        pool,
        slots: BTreeMap::new(),
        frames: BTreeMap::new(),
        number: 0,
        busy_ticks: 0,
        counted: 0,
        fresh_ticks: 0,
        fresh_counted: 0,
        presents: 0,
        since: Instant::now(),
    };
    timers.insert(key, timer);
}

// destroy_timer: frees the query pool of a device; calls dispatch_key, destroy_query_pool.
pub unsafe fn destroy_timer(device: vk::Device) {
    let key = unsafe { dispatch_key(device) };
    let timer = TIMERS.lock().ok().and_then(|mut timers| timers.remove(&key));
    if let Some(timer) = timer {
        unsafe { (timer.calls.destroy_query_pool)(device, timer.pool, null()) };
    }
}

// next_for: finds the saved next function; calls dispatch_key.
unsafe fn next_for<H: Handle>(handle: H, slot: u8) -> vk::PFN_vkVoidFunction {
    let key = unsafe { dispatch_key(handle) };
    NEXT.lock().ok().and_then(|table| table.get(&(key, slot)).copied())
}

// begin_buffer: begins, then stamps the start; calls next vkBeginCommandBuffer, stamp_start.
unsafe extern "system" fn begin_buffer(
    buffer: vk::CommandBuffer,
    info: *const vk::CommandBufferBeginInfo<'_>,
) -> vk::Result {
    unsafe {
        let Some(raw) = next_for(buffer, BEGIN_BUFFER) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkBeginCommandBuffer = transmute(raw);
        let result = next(buffer, info);
        let inside_pass = (*info).flags.contains(vk::CommandBufferUsageFlags::RENDER_PASS_CONTINUE);
        if result == vk::Result::SUCCESS && !inside_pass {
            stamp_start(buffer);
        }
        result
    }
}

// stamp_start: reads the old stamps, records a new start; calls read_slot, cmd_reset_query_pool, cmd_write_timestamp.
unsafe fn stamp_start(buffer: vk::CommandBuffer) {
    let key = unsafe { dispatch_key(buffer) };
    let Ok(mut timers) = TIMERS.lock() else {
        return;
    };
    let Some(timer) = timers.get_mut(&key) else {
        return;
    };
    let fresh = Slot { index: timer.slots.len() as u32, frame: None };
    if fresh.index >= SLOTS && !timer.slots.contains_key(&buffer.as_raw()) {
        return;
    }
    let slot = *timer.slots.entry(buffer.as_raw()).or_insert(fresh);
    unsafe {
        // The game may only re-record a finished buffer, so its old stamps are ready.
        read_slot(timer, slot);
        (timer.calls.cmd_reset_query_pool)(buffer, timer.pool, slot.index * 2, 2);
        let stage = vk::PipelineStageFlags::TOP_OF_PIPE;
        (timer.calls.cmd_write_timestamp)(buffer, stage, timer.pool, slot.index * 2);
    }
    timer.slots.insert(buffer.as_raw(), Slot { frame: None, ..slot });
}

// read_slot: saves the start and end of a submitted buffer; calls get_query_pool_results, push.
unsafe fn read_slot(timer: &mut Timer, slot: Slot) {
    let Some(frame) = slot.frame else {
        return;
    };
    let mut stamps = [0_u64; 2];
    let result = unsafe {
        (timer.calls.get_query_pool_results)(
            timer.device,
            timer.pool,
            slot.index * 2,
            2,
            size_of_val(&stamps),
            stamps.as_mut_ptr().cast(),
            size_of::<u64>() as vk::DeviceSize,
            vk::QueryResultFlags::TYPE_64,
        )
    };
    if result == vk::Result::SUCCESS {
        timer.frames.entry(frame).or_default().push((stamps[0] & GOOD_BITS, stamps[1] & GOOD_BITS));
    }
}

// end_buffer: stamps the end, then ends; calls stamp_end, next vkEndCommandBuffer.
unsafe extern "system" fn end_buffer(buffer: vk::CommandBuffer) -> vk::Result {
    unsafe {
        stamp_end(buffer);
        let Some(raw) = next_for(buffer, END_BUFFER) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkEndCommandBuffer = transmute(raw);
        next(buffer)
    }
}

// stamp_end: records the end stamp of a tracked buffer; calls get, cmd_write_timestamp.
unsafe fn stamp_end(buffer: vk::CommandBuffer) {
    let key = unsafe { dispatch_key(buffer) };
    let Ok(timers) = TIMERS.lock() else {
        return;
    };
    let Some(timer) = timers.get(&key) else {
        return;
    };
    if let Some(slot) = timer.slots.get(&buffer.as_raw()) {
        let stage = vk::PipelineStageFlags::BOTTOM_OF_PIPE;
        unsafe { (timer.calls.cmd_write_timestamp)(buffer, stage, timer.pool, slot.index * 2 + 1) };
    }
}

// submit: tags submitted buffers with the frame; calls tag, next vkQueueSubmit.
unsafe extern "system" fn submit(
    queue: vk::Queue,
    count: u32,
    submits: *const vk::SubmitInfo<'_>,
    fence: vk::Fence,
) -> vk::Result {
    unsafe {
        if count > 0 {
            tag(queue, std::slice::from_raw_parts(submits, count as usize));
        }
        let Some(raw) = next_for(queue, SUBMIT) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkQueueSubmit = transmute(raw);
        next(queue, count, submits, fence)
    }
}

// tag: marks each submitted buffer with the frame number; calls dispatch_key, get_mut.
unsafe fn tag(queue: vk::Queue, submits: &[vk::SubmitInfo<'_>]) {
    let key = unsafe { dispatch_key(queue) };
    let Ok(mut timers) = TIMERS.lock() else {
        return;
    };
    let Some(timer) = timers.get_mut(&key) else {
        return;
    };
    for submit in submits.iter().filter(|submit| submit.command_buffer_count > 0) {
        let count = submit.command_buffer_count as usize;
        for buffer in unsafe { std::slice::from_raw_parts(submit.p_command_buffers, count) } {
            if let Some(slot) = timer.slots.get_mut(&buffer.as_raw()) {
                slot.frame = Some(timer.number);
            }
        }
    }
}

// present: closes the frame, passes on; calls end_frame, next vkQueuePresentKHR.
unsafe extern "system" fn present(queue: vk::Queue, info: *const vk::PresentInfoKHR<'_>) -> vk::Result {
    unsafe {
        end_frame(queue);
        let Some(raw) = next_for(queue, PRESENT) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkQueuePresentKHR = transmute(raw);
        next(queue, info)
    }
}

// end_frame: adds up old frames and logs now and then; calls busy_time, report.
unsafe fn end_frame(queue: vk::Queue) {
    let key = unsafe { dispatch_key(queue) };
    let Ok(mut timers) = TIMERS.lock() else {
        return;
    };
    let Some(timer) = timers.get_mut(&key) else {
        return;
    };
    timer.number += 1;
    timer.presents += 1;
    while let Some(entry) = timer.frames.first_entry() {
        if *entry.key() + READ_DELAY > timer.number {
            break;
        }
        let busy = busy_time(entry.remove());
        timer.busy_ticks += busy;
        timer.counted += 1;
        timer.fresh_ticks += busy;
        timer.fresh_counted += 1;
    }
    if timer.since.elapsed() >= LOG_EVERY {
        report(key, timer);
    }
}

// take_gpu_fps: gives the FPS the GPU work alone allows since last asked; calls find, get.
pub fn take_gpu_fps() -> Option<f32> {
    let mut timers = TIMERS.lock().ok()?;
    let (key, timer) = timers.iter_mut().find(|(_, timer)| timer.fresh_counted > 0)?;
    let period = PERIODS.lock().ok()?.get(key).copied()?;
    let milliseconds = timer.fresh_ticks as f64 * f64::from(period) / 1e6 / f64::from(timer.fresh_counted);
    timer.fresh_ticks = 0;
    timer.fresh_counted = 0;
    (milliseconds > 0.0).then_some((1e3 / milliseconds) as f32)
}

// busy_time: adds the stamped spans without counting overlaps twice; calls sort_unstable.
fn busy_time(mut spans: Vec<(u64, u64)>) -> u64 {
    spans.sort_unstable();
    let (mut total, mut covered) = (0, 0);
    for (start, end) in spans {
        if end > covered.max(start) {
            total += end - covered.max(start);
            covered = end;
        }
    }
    total
}

// report: logs average GPU and frame time, then restarts; calls get, write_line, scale.
fn report(key: usize, timer: &mut Timer) {
    let period = PERIODS.lock().ok().and_then(|periods| periods.get(&key).copied());
    if let Some(period) = period
        && timer.counted > 0
        && timer.presents > 0
    {
        let gpu = timer.busy_ticks as f64 * f64::from(period) / 1e6 / f64::from(timer.counted);
        let frame = timer.since.elapsed().as_secs_f64() * 1e3 / f64::from(timer.presents);
        let size = scale() * 100.0;
        write_line(&format!("GPU: busy {gpu:.1} ms, full frame {frame:.1} ms, scale {size:.0}%"));
    }
    timer.busy_ticks = 0;
    timer.counted = 0;
    timer.presents = 0;
    timer.since = Instant::now();
}
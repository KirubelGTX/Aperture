// FrameOrder.rs - spies on the step order of two
// frames: render passes and compute jobs, as submitted.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use crate::scene_color::image_of;
use ash::vk::{self, Handle};
use std::collections::BTreeMap;
use std::mem::transmute;
use std::slice::from_raw_parts;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

const SKIP_FRAMES: u32 = 60;
const LOG_FRAMES: u32 = 2;
const MAX_STEPS: usize = 2000;

const BEGIN_BUFFER: u8 = 0;
const BEGIN_PASS: u8 = 1;
const DISPATCH: u8 = 2;
const DISPATCH_INDIRECT: u8 = 3;
const SUBMIT: u8 = 4;
const PRESENT: u8 = 5;

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static TEAMS: Mutex<BTreeMap<u64, (u32, u32, usize, vk::ImageView)>> = Mutex::new(BTreeMap::new());
static BUFFERS: Mutex<BTreeMap<u64, Vec<String>>> = Mutex::new(BTreeMap::new());
static FRAME: Mutex<Vec<String>> = Mutex::new(Vec::new());
static FRAMES: AtomicU32 = AtomicU32::new(0);

// remember: keeps size, output count and first view of a framebuffer; calls as_raw, insert.
pub fn remember(framebuffer: vk::Framebuffer, width: u32, height: u32, views: &[vk::ImageView]) {
    if let (Ok(mut teams), Some(first)) = (TEAMS.lock(), views.first()) {
        teams.insert(framebuffer.as_raw(), (width, height, views.len(), *first));
    }
}

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkBeginCommandBuffer" => (BEGIN_BUFFER, begin_buffer as *const ()),
        b"vkCmdBeginRenderPass" => (BEGIN_PASS, begin_pass as *const ()),
        b"vkCmdDispatch" => (DISPATCH, dispatch as *const ()),
        b"vkCmdDispatchIndirect" => (DISPATCH_INDIRECT, dispatch_indirect as *const ()),
        b"vkQueueSubmit" => (SUBMIT, submit as *const ()),
        b"vkQueuePresentKHR" => (PRESENT, present as *const ()),
        _ => return found,
    };
    unsafe {
        let Ok(mut table) = NEXT.lock() else {
            return found;
        };
        table.insert((dispatch_key(device), slot), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(ours)
    }
}

// next_for: finds the saved next function; calls dispatch_key.
unsafe fn next_for<H: Handle>(handle: H, slot: u8) -> vk::PFN_vkVoidFunction {
    let key = unsafe { dispatch_key(handle) };
    NEXT.lock().ok().and_then(|table| table.get(&(key, slot)).copied())
}

// add_step: adds one step to a command buffer list; calls entry, push.
fn add_step(buffer: vk::CommandBuffer, step: String) {
    if let Ok(mut buffers) = BUFFERS.lock() {
        let steps = buffers.entry(buffer.as_raw()).or_default();
        if steps.len() < MAX_STEPS {
            steps.push(step);
        }
    }
}

// begin_buffer: empties the list on a new recording; calls remove, next vkBeginCommandBuffer.
unsafe extern "system" fn begin_buffer(
    buffer: vk::CommandBuffer,
    info: *const vk::CommandBufferBeginInfo<'_>,
) -> vk::Result {
    if let Ok(mut buffers) = BUFFERS.lock() {
        buffers.remove(&buffer.as_raw());
    }
    unsafe {
        let Some(raw) = next_for(buffer, BEGIN_BUFFER) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkBeginCommandBuffer = transmute(raw);
        next(buffer, info)
    }
}

// begin_pass: notes a render pass step; calls pass_step, add_step, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        add_step(buffer, pass_step((*begin).framebuffer));
        if let Some(raw) = next_for(buffer, BEGIN_PASS) {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// pass_step: describes a pass by its framebuffer; calls as_raw, get, image_of, format.
fn pass_step(framebuffer: vk::Framebuffer) -> String {
    let team = TEAMS.lock().ok().and_then(|teams| teams.get(&framebuffer.as_raw()).copied());
    match team {
        Some((width, height, count, view)) => {
            format!("Pass {width}x{height} attachments={count} first image={:x?}", image_of(view))
        }
        None => "Pass unknown".to_owned(),
    }
}

// dispatch: notes a compute job; calls add_step, next vkCmdDispatch.
unsafe extern "system" fn dispatch(buffer: vk::CommandBuffer, x: u32, y: u32, z: u32) {
    add_step(buffer, "Compute".to_owned());
    unsafe {
        if let Some(raw) = next_for(buffer, DISPATCH) {
            let next: vk::PFN_vkCmdDispatch = transmute(raw);
            next(buffer, x, y, z);
        }
    }
}

// dispatch_indirect: notes a compute job sized by the GPU; calls add_step, next vkCmdDispatchIndirect.
unsafe extern "system" fn dispatch_indirect(buffer: vk::CommandBuffer, list: vk::Buffer, offset: vk::DeviceSize) {
    add_step(buffer, "Compute".to_owned());
    unsafe {
        if let Some(raw) = next_for(buffer, DISPATCH_INDIRECT) {
            let next: vk::PFN_vkCmdDispatchIndirect = transmute(raw);
            next(buffer, list, offset);
        }
    }
}

// submit: collects steps in submit order; calls collect, next vkQueueSubmit.
unsafe extern "system" fn submit(
    queue: vk::Queue,
    count: u32,
    submits: *const vk::SubmitInfo<'_>,
    fence: vk::Fence,
) -> vk::Result {
    unsafe {
        if count > 0 {
            collect(from_raw_parts(submits, count as usize));
        }
        let Some(raw) = next_for(queue, SUBMIT) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkQueueSubmit = transmute(raw);
        next(queue, count, submits, fence)
    }
}

// collect: copies each buffer list into the frame; calls from_raw_parts, get, extend.
unsafe fn collect(submits: &[vk::SubmitInfo<'_>]) {
    let (Ok(buffers), Ok(mut frame)) = (BUFFERS.lock(), FRAME.lock()) else {
        return;
    };
    for submit in submits.iter().filter(|submit| submit.command_buffer_count > 0) {
        let count = submit.command_buffer_count as usize;
        for buffer in unsafe { from_raw_parts(submit.p_command_buffers, count) } {
            if let Some(steps) = buffers.get(&buffer.as_raw()) {
                frame.extend(steps.iter().cloned());
            }
        }
    }
}

// present: ends the frame, passes on; calls end_frame, next vkQueuePresentKHR.
unsafe extern "system" fn present(queue: vk::Queue, info: *const vk::PresentInfoKHR<'_>) -> vk::Result {
    end_frame();
    unsafe {
        let Some(raw) = next_for(queue, PRESENT) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkQueuePresentKHR = transmute(raw);
        next(queue, info)
    }
}

// end_frame: logs the chosen frames, empties the list; calls fetch_add, take, chunk_by, write_line.
fn end_frame() {
    let number = FRAMES.fetch_add(1, Ordering::Relaxed);
    let Ok(mut frame) = FRAME.lock() else {
        return;
    };
    let steps = std::mem::take(&mut *frame);
    if (SKIP_FRAMES..SKIP_FRAMES + LOG_FRAMES).contains(&number) {
        for (index, run) in steps.chunk_by(|a, b| a == b).enumerate() {
            write_line(&format!("Order: frame {number} step {index}: {} x{}", run[0], run.len()));
        }
    }
}
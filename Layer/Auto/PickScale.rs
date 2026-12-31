// PickScale.rs - reads GPU time (or FPS) and picks
// the drawing scale that chases the FPS goal.

use crate::gpu_timer::take_gpu_fps;
use crate::log::write_line;
use crate::next_table::dispatch_key;
use crate::read_settings::{lowest_height, stretching, target_fps};
use crate::swapchain_size::window_size;
use ash::vk;
use std::collections::BTreeMap;
use std::mem::transmute;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

const CHECK_EVERY: Duration = Duration::from_millis(250);
const STALL: Duration = Duration::from_secs(1);
const LOG_EVERY: Duration = Duration::from_secs(2);
// Not a quality limit: only stops the picture from reaching zero pixels.
const ZERO_GUARD: f32 = 0.01;
const DEAD_ZONE: f32 = 0.02;
const MOST_DOWN: f32 = 0.75;
const MOST_UP: f32 = 1.25;

struct Meter {
    since: Option<Instant>,
    logged: Option<Instant>,
    frames: u32,
    goal: f32,
}

static NEXT: Mutex<BTreeMap<usize, unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static METER: Mutex<Meter> = Mutex::new(Meter { since: None, logged: None, frames: 0, goal: 0.0 });
static SCALE: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

// scale: gives the current drawing scale; calls load, from_bits.
pub fn scale() -> f32 {
    f32::from_bits(SCALE.load(Ordering::Relaxed))
}

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    if name != b"vkQueuePresentKHR" {
        return found;
    }
    let Ok(mut table) = NEXT.lock() else {
        return found;
    };
    unsafe {
        table.insert(dispatch_key(device), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(present as *const ())
    }
}

// present: counts the frame, passes on; calls count_frame, dispatch_key, next vkQueuePresentKHR.
unsafe extern "system" fn present(queue: vk::Queue, info: *const vk::PresentInfoKHR<'_>) -> vk::Result {
    count_frame();
    unsafe {
        let key = dispatch_key(queue);
        let raw = NEXT.lock().ok().and_then(|table| table.get(&key).copied());
        let Some(raw) = raw else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkQueuePresentKHR = transmute(raw);
        next(queue, info)
    }
}

// count_frame: checks the FPS now and then; calls start, elapsed, adjust.
fn count_frame() {
    let Ok(mut meter) = METER.lock() else {
        return;
    };
    let Some(since) = meter.since else {
        start(&mut meter);
        return;
    };
    meter.frames += 1;
    let passed = since.elapsed();
    if passed < CHECK_EVERY {
        return;
    }
    if passed < STALL {
        adjust(&mut meter, passed);
    }
    meter.since = Some(Instant::now());
    meter.frames = 0;
}

// start: reads the settings and logs them; calls target_fps, stretching, write_line.
fn start(meter: &mut Meter) {
    meter.goal = target_fps();
    meter.since = Some(Instant::now());
    let mode = if stretching() { "stretch" } else { "native" };
    write_line(&format!("Auto: mode={mode} goal={} FPS", meter.goal));
    if let Some(height) = lowest_height() {
        write_line(&format!("Limit: lowest height={height}"));
    }
}

// adjust: moves the scale toward the goal; calls scale, take_gpu_fps, next_scale, store, write_line.
fn adjust(meter: &mut Meter, passed: Duration) {
    let fps = meter.frames as f32 / passed.as_secs_f32();
    let old = scale();
    let new = next_scale(old, take_gpu_fps().unwrap_or(fps), meter.goal).max(lowest_scale());
    SCALE.store(new.to_bits(), Ordering::Relaxed);
    if new != old && meter.logged.is_none_or(|last| last.elapsed() >= LOG_EVERY) {
        meter.logged = Some(Instant::now());
        write_line(&format!("Auto: fps={fps:.0} scale={:.0}%", new * 100.0));
    }
}

// lowest_scale: the smallest scale the user's height limit allows; calls lowest_height, window_size.
fn lowest_scale() -> f32 {
    let (_, height) = window_size();
    lowest_height().map_or(ZERO_GUARD, |lowest| (lowest / height as f32).clamp(ZERO_GUARD, 1.0))
}

// next_scale: jumps by how far FPS is from the goal; calls sqrt, clamp.
fn next_scale(old: f32, fps: f32, goal: f32) -> f32 {
    let ratio = fps / goal;
    if (ratio - 1.0).abs() <= DEAD_ZONE {
        return old;
    }
    // Pixel work grows with scale squared, so the square root estimates the right jump.
    let jump = ratio.sqrt().clamp(MOST_DOWN, MOST_UP);
    (old * jump).clamp(ZERO_GUARD, 1.0)
}
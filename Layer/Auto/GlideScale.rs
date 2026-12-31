// GlideScale.rs - glide mode (native only): when APERTURE_GLIDE
// is "on", slides the drawing size to each new scale.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use crate::pick_scale::scale;
use crate::read_settings::{gliding, stretching};
use ash::vk;
use std::collections::BTreeMap;
use std::mem::transmute;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

// Same as the picker's check time, so a slide ends about when the next size comes.
const GLIDE: Duration = Duration::from_millis(250);

struct Slide {
    from: f32,
    to: f32,
    started: Option<Instant>,
}

static NEXT: Mutex<BTreeMap<usize, unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static SLIDE: Mutex<Slide> = Mutex::new(Slide { from: 1.0, to: 1.0, started: None });
static SHOWN: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

// shown: gives the scale to draw with now; calls active, load, scale.
pub fn shown() -> f32 {
    if active() { f32::from_bits(SHOWN.load(Ordering::Relaxed)) } else { scale() }
}

// active: true in glide mode without stretch; calls gliding, stretching.
fn active() -> bool {
    gliding() && !stretching()
}

// hook: in glide mode saves the next present and gives ours; calls active, write_line, dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    if name != b"vkQueuePresentKHR" || !active() {
        return found;
    }
    let Ok(mut table) = NEXT.lock() else {
        return found;
    };
    write_line("Glide: on");
    unsafe {
        table.insert(dispatch_key(device), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(present as *const ())
    }
}

// present: moves the size one step between frames; calls step, dispatch_key, next vkQueuePresentKHR.
unsafe extern "system" fn present(queue: vk::Queue, info: *const vk::PresentInfoKHR<'_>) -> vk::Result {
    step();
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

// step: slides the shown scale toward the picked one; calls scale, shown, elapsed, store.
fn step() {
    let Ok(mut slide) = SLIDE.lock() else {
        return;
    };
    let target = scale();
    if target != slide.to {
        slide.from = shown();
        slide.to = target;
        slide.started = Some(Instant::now());
    }
    let part = slide.started.map_or(1.0, |started| (started.elapsed().as_secs_f32() / GLIDE.as_secs_f32()).min(1.0));
    let now = slide.from + (slide.to - slide.from) * part;
    SHOWN.store(now.to_bits(), Ordering::Relaxed);
}
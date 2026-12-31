// HoldFps.rs - wait mode: when APERTURE_WAIT is "on",
// delays fast frames so FPS does not run above the goal.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use crate::read_settings::{target_fps, waiting};
use ash::vk;
use std::collections::BTreeMap;
use std::hint::spin_loop;
use std::mem::transmute;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

// Sleeping can wake late, so the last bit is waited by checking the clock.
const SPIN: Duration = Duration::from_millis(1);

static NEXT: Mutex<BTreeMap<usize, unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static DUE: Mutex<Option<Instant>> = Mutex::new(None);

// hook: in wait mode saves the next present and gives ours; calls waiting, write_line, dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    if name != b"vkQueuePresentKHR" || !waiting() {
        return found;
    }
    let Ok(mut table) = NEXT.lock() else {
        return found;
    };
    write_line(&format!("Wait: on, goal={} FPS", target_fps()));
    unsafe {
        table.insert(dispatch_key(device), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(present as *const ())
    }
}

// present: waits if early, then passes on; calls hold, dispatch_key, next vkQueuePresentKHR.
unsafe extern "system" fn present(queue: vk::Queue, info: *const vk::PresentInfoKHR<'_>) -> vk::Result {
    hold();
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

// hold: waits until this frame is due, then plans the next; calls target_fps, sleep, spin_loop.
fn hold() {
    let Ok(mut due) = DUE.lock() else {
        return;
    };
    let gap = Duration::from_secs_f32(1.0 / target_fps().max(1.0));
    let now = Instant::now();
    // A late frame goes at once and the schedule restarts from now.
    let time = due.map_or(now, |time| time.max(now));
    if let Some(rest) = time.checked_duration_since(now + SPIN) {
        sleep(rest);
    }
    while Instant::now() < time {
        spin_loop();
    }
    *due = Some(time + gap);
}
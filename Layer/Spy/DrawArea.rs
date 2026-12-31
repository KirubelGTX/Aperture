// DrawArea.rs - spies on viewport changes and
// logs each new size only once.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use ash::vk;
use std::collections::{BTreeMap, BTreeSet};
use std::mem::transmute;
use std::slice::from_raw_parts;
use std::sync::Mutex;

static NEXT: Mutex<BTreeMap<usize, unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    if name != b"vkCmdSetViewport" {
        return found;
    }
    let Ok(mut table) = NEXT.lock() else {
        return found;
    };
    unsafe {
        table.insert(dispatch_key(device), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(set_viewport as *const ())
    }
}

// set_viewport: logs, passes on; calls log_new, dispatch_key, next vkCmdSetViewport.
unsafe extern "system" fn set_viewport(
    buffer: vk::CommandBuffer,
    first: u32,
    count: u32,
    viewports: *const vk::Viewport,
) {
    unsafe {
        if count > 0 {
            log_new(from_raw_parts(viewports, count as usize));
        }
        let key = dispatch_key(buffer);
        let raw = NEXT.lock().ok().and_then(|table| table.get(&key).copied());
        if let Some(raw) = raw {
            let next: vk::PFN_vkCmdSetViewport = transmute(raw);
            next(buffer, first, count, viewports);
        }
    }
}

// log_new: writes sizes not seen before; calls insert, write_line.
fn log_new(viewports: &[vk::Viewport]) {
    let Ok(mut seen) = SEEN.lock() else {
        return;
    };
    for area in viewports {
        let line = format!("Viewport: {}x{}", area.width, area.height);
        if seen.insert(line.clone()) {
            write_line(&line);
        }
    }
}
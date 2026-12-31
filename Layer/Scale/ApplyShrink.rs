// ApplyShrink.rs - swaps viewports inside the scene
// pass for shrunk ones before passing them on.

use crate::next_table::dispatch_key;
use crate::scene_pass::in_scene;
use crate::shrink_area::shrink;
use ash::vk;
use std::collections::BTreeMap;
use std::mem::transmute;
use std::slice::from_raw_parts;
use std::sync::Mutex;

static NEXT: Mutex<BTreeMap<usize, unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());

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

// set_viewport: shrinks in scene, passes on; calls in_scene, shrink, dispatch_key, next vkCmdSetViewport.
unsafe extern "system" fn set_viewport(
    buffer: vk::CommandBuffer,
    first: u32,
    count: u32,
    viewports: *const vk::Viewport,
) {
    unsafe {
        let areas: Vec<vk::Viewport>;
        let mut passed = viewports;
        if count > 0 && in_scene(buffer) {
            let asked = from_raw_parts(viewports, count as usize);
            areas = asked.iter().map(|area| shrink(*area)).collect();
            passed = areas.as_ptr();
        }
        let key = dispatch_key(buffer);
        let raw = NEXT.lock().ok().and_then(|table| table.get(&key).copied());
        if let Some(raw) = raw {
            let next: vk::PFN_vkCmdSetViewport = transmute(raw);
            next(buffer, first, count, passed);
        }
    }
}
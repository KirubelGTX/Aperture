// DrawStart.rs - spies on where drawing starts and
// logs each road (old or new Vulkan way) only once.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use ash::vk;
use std::collections::BTreeMap;
use std::mem::transmute;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

const PASS: u8 = 1;
const PASS2: u8 = 2;
const PASS2_KHR: u8 = 4;
const RENDERING: u8 = 8;
const RENDERING_KHR: u8 = 16;

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static SEEN: AtomicU8 = AtomicU8::new(0);

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (road, ours) = match name {
        b"vkCmdBeginRenderPass" => (PASS, begin_pass as *const ()),
        b"vkCmdBeginRenderPass2" => (PASS2, begin_pass2 as *const ()),
        b"vkCmdBeginRenderPass2KHR" => (PASS2_KHR, begin_pass2_khr as *const ()),
        b"vkCmdBeginRendering" => (RENDERING, begin_rendering as *const ()),
        b"vkCmdBeginRenderingKHR" => (RENDERING_KHR, begin_rendering_khr as *const ()),
        _ => return found,
    };
    unsafe {
        let Ok(mut table) = NEXT.lock() else {
            return found;
        };
        table.insert((dispatch_key(device), road), next);
        transmute::<*const (), vk::PFN_vkVoidFunction>(ours)
    }
}

// take_road: logs a road once, returns the next function; calls dispatch_key, write_line.
unsafe fn take_road(buffer: vk::CommandBuffer, road: u8, text: &str) -> vk::PFN_vkVoidFunction {
    if SEEN.fetch_or(road, Ordering::Relaxed) & road == 0 {
        write_line(text);
    }
    let key = unsafe { dispatch_key(buffer) };
    NEXT.lock().ok().and_then(|table| table.get(&(key, road)).copied())
}

// begin_pass: old road; calls take_road, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        if let Some(raw) = take_road(buffer, PASS, "Draw road: vkCmdBeginRenderPass") {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// begin_pass2: old road, version 2; calls take_road, next vkCmdBeginRenderPass2.
unsafe extern "system" fn begin_pass2(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    subpass: *const vk::SubpassBeginInfo<'_>,
) {
    unsafe {
        if let Some(raw) = take_road(buffer, PASS2, "Draw road: vkCmdBeginRenderPass2") {
            let next: vk::PFN_vkCmdBeginRenderPass2 = transmute(raw);
            next(buffer, begin, subpass);
        }
    }
}

// begin_pass2_khr: KHR name of version 2; calls take_road, next vkCmdBeginRenderPass2KHR.
unsafe extern "system" fn begin_pass2_khr(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    subpass: *const vk::SubpassBeginInfo<'_>,
) {
    unsafe {
        if let Some(raw) = take_road(buffer, PASS2_KHR, "Draw road: vkCmdBeginRenderPass2KHR") {
            let next: vk::PFN_vkCmdBeginRenderPass2 = transmute(raw);
            next(buffer, begin, subpass);
        }
    }
}

// begin_rendering: new road; calls take_road, next vkCmdBeginRendering.
unsafe extern "system" fn begin_rendering(buffer: vk::CommandBuffer, info: *const vk::RenderingInfo<'_>) {
    unsafe {
        if let Some(raw) = take_road(buffer, RENDERING, "Draw road: vkCmdBeginRendering") {
            let next: vk::PFN_vkCmdBeginRendering = transmute(raw);
            next(buffer, info);
        }
    }
}

// begin_rendering_khr: KHR name of the new road; calls take_road, next vkCmdBeginRenderingKHR.
unsafe extern "system" fn begin_rendering_khr(buffer: vk::CommandBuffer, info: *const vk::RenderingInfo<'_>) {
    unsafe {
        if let Some(raw) = take_road(buffer, RENDERING_KHR, "Draw road: vkCmdBeginRenderingKHR") {
            let next: vk::PFN_vkCmdBeginRendering = transmute(raw);
            next(buffer, info);
        }
    }
}
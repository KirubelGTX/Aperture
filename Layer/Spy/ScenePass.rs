// ScenePass.rs - tracks which command buffers are
// inside the scene render pass right now.

use crate::next_table::dispatch_key;
use ash::vk::{self, Handle};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::transmute;
use std::sync::Mutex;

const BEGIN_BUFFER: u8 = 0;
const BEGIN_PASS: u8 = 1;
const END_PASS: u8 = 2;

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static SCENES: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());
static INSIDE: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());

// remember: marks a 1 or 4 color + D32 framebuffer as the scene; calls as_raw, insert, remove.
pub fn remember(framebuffer: vk::Framebuffer, formats: &[Option<vk::Format>]) {
    let Ok(mut scenes) = SCENES.lock() else {
        return;
    };
    if matches!(formats.len(), 2 | 5) && formats.last() == Some(&Some(vk::Format::D32_SFLOAT)) {
        scenes.insert(framebuffer.as_raw());
    } else {
        scenes.remove(&framebuffer.as_raw());
    }
}

// in_scene: says if this buffer is inside the scene pass; calls as_raw, contains.
pub fn in_scene(buffer: vk::CommandBuffer) -> bool {
    INSIDE.lock().is_ok_and(|inside| inside.contains(&buffer.as_raw()))
}

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkBeginCommandBuffer" => (BEGIN_BUFFER, begin_buffer as *const ()),
        b"vkCmdBeginRenderPass" => (BEGIN_PASS, begin_pass as *const ()),
        b"vkCmdEndRenderPass" => (END_PASS, end_pass as *const ()),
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
unsafe fn next_for(buffer: vk::CommandBuffer, slot: u8) -> vk::PFN_vkVoidFunction {
    let key = unsafe { dispatch_key(buffer) };
    NEXT.lock().ok().and_then(|table| table.get(&(key, slot)).copied())
}

// forget: marks this buffer as outside the scene; calls as_raw, remove.
fn forget(buffer: vk::CommandBuffer) {
    if let Ok(mut inside) = INSIDE.lock() {
        inside.remove(&buffer.as_raw());
    }
}

// begin_buffer: forgets old state on a new recording; calls forget, next vkBeginCommandBuffer.
unsafe extern "system" fn begin_buffer(
    buffer: vk::CommandBuffer,
    info: *const vk::CommandBufferBeginInfo<'_>,
) -> vk::Result {
    forget(buffer);
    unsafe {
        let Some(raw) = next_for(buffer, BEGIN_BUFFER) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkBeginCommandBuffer = transmute(raw);
        next(buffer, info)
    }
}

// begin_pass: notes when the scene pass starts; calls note_begin, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        note_begin(buffer, (*begin).framebuffer);
        if let Some(raw) = next_for(buffer, BEGIN_PASS) {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// note_begin: marks the buffer if this pass is the scene; calls contains, insert.
fn note_begin(buffer: vk::CommandBuffer, framebuffer: vk::Framebuffer) {
    let is_scene = SCENES.lock().is_ok_and(|scenes| scenes.contains(&framebuffer.as_raw()));
    if is_scene && let Ok(mut inside) = INSIDE.lock() {
        inside.insert(buffer.as_raw());
    }
}

// end_pass: leaves the scene, passes on; calls forget, next vkCmdEndRenderPass.
unsafe extern "system" fn end_pass(buffer: vk::CommandBuffer) {
    forget(buffer);
    unsafe {
        if let Some(raw) = next_for(buffer, END_PASS) {
            let next: vk::PFN_vkCmdEndRenderPass = transmute(raw);
            next(buffer);
        }
    }
}
// ScenePass.rs - spies on the scene pass order: was the
// viewport set before it starts, or inside it?

use crate::log::write_line;
use crate::next_table::dispatch_key;
use ash::vk::{self, Handle};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::transmute;
use std::sync::Mutex;

const BEGIN_BUFFER: u8 = 0;
const SET_VIEWPORT: u8 = 1;
const BEGIN_PASS: u8 = 2;
const END_PASS: u8 = 3;

#[derive(Clone, Copy, Default)]
struct State {
    viewport_set: bool,
    scene: Option<Scene>,
}

#[derive(Clone, Copy)]
struct Scene {
    set_before: bool,
    set_inside: bool,
    contents: vk::SubpassContents,
}

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static SCENES: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());
static STATES: Mutex<BTreeMap<u64, State>> = Mutex::new(BTreeMap::new());
static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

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

// in_scene: says if this buffer is inside the scene pass; calls as_raw, get.
pub fn in_scene(buffer: vk::CommandBuffer) -> bool {
    STATES.lock().is_ok_and(|states| states.get(&buffer.as_raw()).is_some_and(|state| state.scene.is_some()))
}

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkBeginCommandBuffer" => (BEGIN_BUFFER, begin_buffer as *const ()),
        b"vkCmdSetViewport" => (SET_VIEWPORT, set_viewport as *const ()),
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

// begin_buffer: forgets old state on a new recording; calls remove, next vkBeginCommandBuffer.
unsafe extern "system" fn begin_buffer(
    buffer: vk::CommandBuffer,
    info: *const vk::CommandBufferBeginInfo<'_>,
) -> vk::Result {
    if let Ok(mut states) = STATES.lock() {
        states.remove(&buffer.as_raw());
    }
    unsafe {
        let Some(raw) = next_for(buffer, BEGIN_BUFFER) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkBeginCommandBuffer = transmute(raw);
        next(buffer, info)
    }
}

// set_viewport: notes that a viewport was set; calls entry, next vkCmdSetViewport.
unsafe extern "system" fn set_viewport(
    buffer: vk::CommandBuffer,
    first: u32,
    count: u32,
    viewports: *const vk::Viewport,
) {
    if let Ok(mut states) = STATES.lock() {
        let state = states.entry(buffer.as_raw()).or_default();
        state.viewport_set = true;
        if let Some(scene) = state.scene.as_mut() {
            scene.set_inside = true;
        }
    }
    unsafe {
        if let Some(raw) = next_for(buffer, SET_VIEWPORT) {
            let next: vk::PFN_vkCmdSetViewport = transmute(raw);
            next(buffer, first, count, viewports);
        }
    }
}

// begin_pass: notes when the scene pass starts; calls note_begin, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        note_begin(buffer, (*begin).framebuffer, contents);
        if let Some(raw) = next_for(buffer, BEGIN_PASS) {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// note_begin: starts watching if this is the scene; calls contains, entry.
fn note_begin(buffer: vk::CommandBuffer, framebuffer: vk::Framebuffer, contents: vk::SubpassContents) {
    let is_scene = SCENES.lock().is_ok_and(|scenes| scenes.contains(&framebuffer.as_raw()));
    if let Ok(mut states) = STATES.lock()
        && is_scene
    {
        let state = states.entry(buffer.as_raw()).or_default();
        state.scene = Some(Scene { set_before: state.viewport_set, set_inside: false, contents });
    }
}

// end_pass: reports the finished scene pass; calls report, next vkCmdEndRenderPass.
unsafe extern "system" fn end_pass(buffer: vk::CommandBuffer) {
    report(buffer);
    unsafe {
        if let Some(raw) = next_for(buffer, END_PASS) {
            let next: vk::PFN_vkCmdEndRenderPass = transmute(raw);
            next(buffer);
        }
    }
}

// report: writes each different scene order once; calls take, insert, write_line.
fn report(buffer: vk::CommandBuffer) {
    let scene = STATES
        .lock()
        .ok()
        .and_then(|mut states| states.get_mut(&buffer.as_raw()).and_then(|state| state.scene.take()));
    let Some(scene) = scene else {
        return;
    };
    let line = format!(
        "Scene order: viewport before={} inside={} contents={:?}",
        scene.set_before, scene.set_inside, scene.contents
    );
    if let Ok(mut seen) = SEEN.lock()
        && seen.insert(line.clone())
    {
        write_line(&line);
    }
}
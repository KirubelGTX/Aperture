// StretchScene.rs - after the last scene pass, stretches
// the small scene picture back to full size.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use crate::read_settings::stretching;
use crate::scene_color::scene_target;
use crate::shrink_area::shrink;
use crate::spare_image::{load_calls, spare_for};
use crate::swapchain_size::window_size;
use ash::vk::{self, Handle};
use std::collections::BTreeMap;
use std::mem::transmute;
use std::ptr::null;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const BEGIN_BUFFER: u8 = 0;
const BEGIN_PASS: u8 = 1;
const END_PASS: u8 = 2;

// GravityMark draws two 1 color scene passes; the second one is the last.
const LAST_SKY_PASS: u32 = 2;

#[derive(Clone, Copy, Default)]
struct State {
    sky_passes: u32,
    target: Option<Target>,
}

#[derive(Clone, Copy)]
struct Target {
    image: vk::Image,
    size: vk::Extent2D,
    format: vk::Format,
}

#[derive(Clone)]
struct Tools {
    device: vk::Device,
    calls: ash::DeviceFnV1_0,
}

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static TOOLS: Mutex<BTreeMap<usize, Tools>> = Mutex::new(BTreeMap::new());
static STATES: Mutex<BTreeMap<u64, State>> = Mutex::new(BTreeMap::new());
static LOGGED: AtomicBool = AtomicBool::new(false);

// hook: saves the next function and gives ours; calls dispatch_key, load_calls.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkBeginCommandBuffer" => (BEGIN_BUFFER, begin_buffer as *const ()),
        b"vkCmdBeginRenderPass" => (BEGIN_PASS, begin_pass as *const ()),
        b"vkCmdEndRenderPass" => (END_PASS, end_pass as *const ()),
        _ => return found,
    };
    unsafe {
        let key = dispatch_key(device);
        if slot == END_PASS
            && let Some(calls) = load_calls(device)
            && let Ok(mut tools) = TOOLS.lock()
        {
            tools.insert(key, Tools { device, calls });
        }
        let Ok(mut table) = NEXT.lock() else {
            return found;
        };
        table.insert((key, slot), next);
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

// begin_pass: notes the pass target, passes on; calls note_pass, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        note_pass(buffer, (*begin).framebuffer);
        if let Some(raw) = next_for(buffer, BEGIN_PASS) {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// note_pass: counts scene passes and picks the last one; calls scene_target, entry.
fn note_pass(buffer: vk::CommandBuffer, framebuffer: vk::Framebuffer) {
    let scene = scene_target(framebuffer);
    let Ok(mut states) = STATES.lock() else {
        return;
    };
    let state = states.entry(buffer.as_raw()).or_default();
    state.target = None;
    match scene {
        Some((5, ..)) => state.sky_passes = 0,
        Some((2, image, size, format, usage)) => {
            state.sky_passes += 1;
            let copy = vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST;
            if state.sky_passes == LAST_SKY_PASS && usage.contains(copy) {
                state.target = Some(Target { image, size, format });
            }
        }
        _ => {}
    }
}

// end_pass: ends the pass, then stretches if it was the last; calls next vkCmdEndRenderPass, take, stretch.
unsafe extern "system" fn end_pass(buffer: vk::CommandBuffer) {
    unsafe {
        if let Some(raw) = next_for(buffer, END_PASS) {
            let next: vk::PFN_vkCmdEndRenderPass = transmute(raw);
            next(buffer);
        }
    }
    let target = STATES
        .lock()
        .ok()
        .and_then(|mut states| states.get_mut(&buffer.as_raw()).and_then(|state| state.target.take()));
    if let Some(target) = target {
        unsafe { stretch(buffer, target) };
    }
}

// stretch: copies the small corner to a spare, stretches it back; calls small_size, spare_for, barrier, write_line.
unsafe fn stretch(buffer: vk::CommandBuffer, target: Target) {
    let key = unsafe { dispatch_key(buffer) };
    let Some(tools) = TOOLS.lock().ok().and_then(|tools| tools.get(&key).cloned()) else {
        return;
    };
    let Some(small) = small_size(target.size) else {
        return;
    };
    let calls = &tools.calls;
    let Some(spare) = (unsafe { spare_for(tools.device, calls, target.size, target.format) }) else {
        return;
    };
    let layers = vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).layer_count(1);
    let corner = |size: vk::Extent2D| {
        [vk::Offset3D::default(), vk::Offset3D { x: size.width as i32, y: size.height as i32, z: 1 }]
    };
    let copy = vk::ImageCopy {
        src_subresource: layers,
        dst_subresource: layers,
        extent: vk::Extent3D { width: small.width, height: small.height, depth: 1 },
        ..Default::default()
    };
    let blit = vk::ImageBlit {
        src_subresource: layers,
        src_offsets: corner(small),
        dst_subresource: layers,
        dst_offsets: corner(target.size),
    };
    use vk::ImageLayout as Layout;
    unsafe {
        barrier(calls, buffer, target.image, Layout::COLOR_ATTACHMENT_OPTIMAL, Layout::TRANSFER_SRC_OPTIMAL);
        barrier(calls, buffer, spare, Layout::UNDEFINED, Layout::TRANSFER_DST_OPTIMAL);
        (calls.cmd_copy_image)(
            buffer,
            target.image,
            Layout::TRANSFER_SRC_OPTIMAL,
            spare,
            Layout::TRANSFER_DST_OPTIMAL,
            1,
            &copy,
        );
        barrier(calls, buffer, spare, Layout::TRANSFER_DST_OPTIMAL, Layout::TRANSFER_SRC_OPTIMAL);
        barrier(calls, buffer, target.image, Layout::TRANSFER_SRC_OPTIMAL, Layout::TRANSFER_DST_OPTIMAL);
        (calls.cmd_blit_image)(
            buffer,
            spare,
            Layout::TRANSFER_SRC_OPTIMAL,
            target.image,
            Layout::TRANSFER_DST_OPTIMAL,
            1,
            &blit,
            vk::Filter::LINEAR,
        );
        barrier(calls, buffer, target.image, Layout::TRANSFER_DST_OPTIMAL, Layout::COLOR_ATTACHMENT_OPTIMAL);
    }
    if !LOGGED.swap(true, Ordering::Relaxed) {
        let (full, part) = (target.size, small);
        write_line(&format!("Stretch: {}x{} -> {}x{}", part.width, part.height, full.width, full.height));
    }
}

// small_size: gives the size to stretch from, if needed; calls stretching, window_size, shrink.
fn small_size(full: vk::Extent2D) -> Option<vk::Extent2D> {
    if !stretching() || (full.width, full.height) != window_size() {
        return None;
    }
    let area = shrink(vk::Viewport { width: full.width as f32, height: full.height as f32, ..Default::default() });
    let small = vk::Extent2D { width: area.width as u32, height: area.height as u32 };
    (small.width < full.width).then_some(small)
}

// barrier: waits for earlier work and changes the layout; calls cmd_pipeline_barrier.
unsafe fn barrier(
    calls: &ash::DeviceFnV1_0,
    buffer: vk::CommandBuffer,
    image: vk::Image,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
) {
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1);
    let change = vk::ImageMemoryBarrier::default()
        .src_access_mask(vk::AccessFlags::MEMORY_WRITE)
        .dst_access_mask(vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE)
        .old_layout(old)
        .new_layout(new)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range);
    unsafe {
        (calls.cmd_pipeline_barrier)(
            buffer,
            vk::PipelineStageFlags::ALL_COMMANDS,
            vk::PipelineStageFlags::ALL_COMMANDS,
            vk::DependencyFlags::empty(),
            0,
            null(),
            0,
            null(),
            1,
            &change,
        );
    }
}
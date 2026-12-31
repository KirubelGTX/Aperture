// SceneColor.rs - spies on the scene color picture:
// which image it is, its layouts and allowed uses.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use ash::vk::{self, Handle};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::transmute;
use std::slice::from_raw_parts;
use std::sync::Mutex;

const MAX_LINES: usize = 40;

const CREATE_PASS: u8 = 0;
const BEGIN_PASS: u8 = 1;

type Facts = (vk::Format, vk::ImageUsageFlags, vk::Extent2D);

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static IMAGES: Mutex<BTreeMap<u64, Facts>> = Mutex::new(BTreeMap::new());
static VIEWS: Mutex<BTreeMap<u64, u64>> = Mutex::new(BTreeMap::new());
static SCENES: Mutex<BTreeMap<u64, (usize, vk::ImageView)>> = Mutex::new(BTreeMap::new());
static PASSES: Mutex<BTreeMap<u64, vk::AttachmentDescription>> = Mutex::new(BTreeMap::new());
static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

// remember_image: keeps format, uses and size of an image; calls as_raw, insert.
pub fn remember_image(image: vk::Image, format: vk::Format, usage: vk::ImageUsageFlags, size: vk::Extent2D) {
    if let Ok(mut images) = IMAGES.lock() {
        images.insert(image.as_raw(), (format, usage, size));
    }
}

// remember_view: keeps which image a view shows; calls as_raw, insert.
pub fn remember_view(view: vk::ImageView, image: vk::Image) {
    if let Ok(mut views) = VIEWS.lock() {
        views.insert(view.as_raw(), image.as_raw());
    }
}

// image_of: gives the image a view shows; calls as_raw, get.
pub fn image_of(view: vk::ImageView) -> Option<u64> {
    VIEWS.lock().ok().and_then(|views| views.get(&view.as_raw()).copied())
}

// scene_target: gives the color picture of a scene framebuffer; calls get, image_of, from_raw.
pub fn scene_target(
    framebuffer: vk::Framebuffer,
) -> Option<(usize, vk::Image, vk::Extent2D, vk::Format, vk::ImageUsageFlags)> {
    let (count, view) = SCENES.lock().ok()?.get(&framebuffer.as_raw()).copied()?;
    let image = image_of(view)?;
    let (format, usage, size) = IMAGES.lock().ok()?.get(&image).copied()?;
    Some((count, vk::Image::from_raw(image), size, format, usage))
}

// remember_team: keeps the first view of a scene framebuffer; calls as_raw, insert, remove.
pub fn remember_team(framebuffer: vk::Framebuffer, formats: &[Option<vk::Format>], views: &[vk::ImageView]) {
    let Ok(mut scenes) = SCENES.lock() else {
        return;
    };
    let scene = matches!(formats.len(), 2 | 5) && formats.last() == Some(&Some(vk::Format::D32_SFLOAT));
    match views.first() {
        Some(view) if scene => scenes.insert(framebuffer.as_raw(), (formats.len(), *view)),
        _ => scenes.remove(&framebuffer.as_raw()),
    };
}

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkCreateRenderPass" => (CREATE_PASS, create_pass as *const ()),
        b"vkCmdBeginRenderPass" => (BEGIN_PASS, begin_pass as *const ()),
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

// create_pass: passes creation on, saves the first attachment; calls next vkCreateRenderPass, insert.
unsafe extern "system" fn create_pass(
    device: vk::Device,
    create_info: *const vk::RenderPassCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    render_pass: *mut vk::RenderPass,
) -> vk::Result {
    unsafe {
        let key = dispatch_key(device);
        let raw = NEXT.lock().ok().and_then(|table| table.get(&(key, CREATE_PASS)).copied());
        let Some(raw) = raw else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateRenderPass = transmute(raw);
        let result = next(device, create_info, allocator, render_pass);
        let info = &*create_info;
        if result == vk::Result::SUCCESS
            && info.attachment_count > 0
            && let Ok(mut passes) = PASSES.lock()
        {
            let first = from_raw_parts(info.p_attachments, 1)[0];
            passes.insert((*render_pass).as_raw(), first);
        }
        result
    }
}

// begin_pass: reports the scene color, passes on; calls report, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        report((*begin).render_pass, (*begin).framebuffer);
        let key = dispatch_key(buffer);
        let raw = NEXT.lock().ok().and_then(|table| table.get(&(key, BEGIN_PASS)).copied());
        if let Some(raw) = raw {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// report: writes each different scene color once; calls get, describe, insert, write_line.
fn report(render_pass: vk::RenderPass, framebuffer: vk::Framebuffer) {
    let scene = SCENES.lock().ok().and_then(|scenes| scenes.get(&framebuffer.as_raw()).copied());
    let Some((count, view)) = scene else {
        return;
    };
    let line = describe(render_pass, count, view);
    if let Ok(mut seen) = SEEN.lock()
        && seen.len() < MAX_LINES
        && seen.insert(line.clone())
    {
        write_line(&line);
    }
}

// describe: builds the log line from the saved facts; calls image_of, as_raw, get, format.
fn describe(render_pass: vk::RenderPass, count: usize, view: vk::ImageView) -> String {
    let image = image_of(view);
    let facts = image.and_then(|image| IMAGES.lock().ok().and_then(|images| images.get(&image).copied()));
    let facts = facts.map(|(format, usage, _)| (format, usage));
    let first = PASSES.lock().ok().and_then(|passes| passes.get(&render_pass.as_raw()).copied());
    let layouts = first.map(|a| (a.initial_layout, a.final_layout, a.load_op, a.store_op));
    format!("SceneColor: attachments={count} image={image:x?} facts={facts:?} start/end/load/store={layouts:?}")
}
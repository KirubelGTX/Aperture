// DrawCount.rs - spies on each render pass and logs
// which pictures it uses and how much it draws.

use crate::log::write_line;
use crate::next_table::dispatch_key;
use ash::vk::{self, Handle};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::transmute;
use std::sync::Mutex;

const MAX_LINES: usize = 40;

const BEGIN_PASS: u8 = 0;
const END_PASS: u8 = 1;
const SET_VIEWPORT: u8 = 2;
const DRAW: u8 = 3;
const INDEXED: u8 = 4;
const INDIRECT: u8 = 5;
const INDEXED_INDIRECT: u8 = 6;
const COUNT: u8 = 7;
const COUNT_KHR: u8 = 8;
const INDEXED_COUNT: u8 = 9;
const INDEXED_COUNT_KHR: u8 = 10;

#[derive(Default)]
struct Pass {
    framebuffer: u64,
    viewport_inside: bool,
    direct: u32,
    most_points: u32,
    most_copies: u32,
    indirect: u32,
    most_listed: u32,
}

static NEXT: Mutex<BTreeMap<(usize, u8), unsafe extern "system" fn()>> = Mutex::new(BTreeMap::new());
static TEAMS: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());
static PASSES: Mutex<BTreeMap<u64, Pass>> = Mutex::new(BTreeMap::new());
static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

// remember: keeps the team text of a framebuffer; calls as_raw, insert.
pub fn remember(framebuffer: vk::Framebuffer, team: &str) {
    if let Ok(mut teams) = TEAMS.lock() {
        teams.insert(framebuffer.as_raw(), team.to_owned());
    }
}

// hook: saves the next function and gives ours; calls dispatch_key.
pub unsafe fn hook(device: vk::Device, name: &[u8], found: vk::PFN_vkVoidFunction) -> vk::PFN_vkVoidFunction {
    let next = found?;
    let (slot, ours) = match name {
        b"vkCmdBeginRenderPass" => (BEGIN_PASS, begin_pass as *const ()),
        b"vkCmdEndRenderPass" => (END_PASS, end_pass as *const ()),
        b"vkCmdSetViewport" => (SET_VIEWPORT, set_viewport as *const ()),
        b"vkCmdDraw" => (DRAW, draw as *const ()),
        b"vkCmdDrawIndexed" => (INDEXED, draw_indexed as *const ()),
        b"vkCmdDrawIndirect" => (INDIRECT, draw_indirect as *const ()),
        b"vkCmdDrawIndexedIndirect" => (INDEXED_INDIRECT, draw_indexed_indirect as *const ()),
        b"vkCmdDrawIndirectCount" => (COUNT, draw_count as *const ()),
        b"vkCmdDrawIndirectCountKHR" => (COUNT_KHR, draw_count_khr as *const ()),
        b"vkCmdDrawIndexedIndirectCount" => (INDEXED_COUNT, indexed_count as *const ()),
        b"vkCmdDrawIndexedIndirectCountKHR" => (INDEXED_COUNT_KHR, indexed_count_khr as *const ()),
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

// note: changes the running pass of this buffer; calls get_mut, change.
fn note(buffer: vk::CommandBuffer, change: impl FnOnce(&mut Pass)) {
    if let Ok(mut passes) = PASSES.lock()
        && let Some(pass) = passes.get_mut(&buffer.as_raw())
    {
        change(pass);
    }
}

// note_direct: counts a normal draw; calls note.
fn note_direct(buffer: vk::CommandBuffer, points: u32, copies: u32) {
    note(buffer, |pass| {
        pass.direct += 1;
        pass.most_points = pass.most_points.max(points);
        pass.most_copies = pass.most_copies.max(copies);
    });
}

// note_indirect: counts a draw read from a GPU list; calls note.
fn note_indirect(buffer: vk::CommandBuffer, listed: u32) {
    note(buffer, |pass| {
        pass.indirect += 1;
        pass.most_listed = pass.most_listed.max(listed);
    });
}

// report: writes a different pass once, up to a limit; calls remove, get, insert, write_line.
fn report(buffer: vk::CommandBuffer) {
    let Some(pass) = PASSES.lock().ok().and_then(|mut passes| passes.remove(&buffer.as_raw())) else {
        return;
    };
    let team = TEAMS.lock().ok().and_then(|teams| teams.get(&pass.framebuffer).cloned());
    let line = format!(
        "Pass: {} | viewport inside={} draws={} most points={} most copies={} indirect={} most listed={}",
        team.unwrap_or_else(|| "unknown team".to_owned()),
        pass.viewport_inside,
        pass.direct,
        pass.most_points,
        pass.most_copies,
        pass.indirect,
        pass.most_listed
    );
    if let Ok(mut seen) = SEEN.lock()
        && seen.len() < MAX_LINES
        && seen.insert(line.clone())
    {
        write_line(&line);
    }
}

// begin_pass: starts a new pass record; calls insert, next vkCmdBeginRenderPass.
unsafe extern "system" fn begin_pass(
    buffer: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    unsafe {
        if let Ok(mut passes) = PASSES.lock() {
            let framebuffer = (*begin).framebuffer.as_raw();
            passes.insert(buffer.as_raw(), Pass { framebuffer, ..Pass::default() });
        }
        if let Some(raw) = next_for(buffer, BEGIN_PASS) {
            let next: vk::PFN_vkCmdBeginRenderPass = transmute(raw);
            next(buffer, begin, contents);
        }
    }
}

// end_pass: reports the pass; calls report, next vkCmdEndRenderPass.
unsafe extern "system" fn end_pass(buffer: vk::CommandBuffer) {
    report(buffer);
    unsafe {
        if let Some(raw) = next_for(buffer, END_PASS) {
            let next: vk::PFN_vkCmdEndRenderPass = transmute(raw);
            next(buffer);
        }
    }
}

// set_viewport: notes a viewport set inside a pass; calls note, next vkCmdSetViewport.
unsafe extern "system" fn set_viewport(
    buffer: vk::CommandBuffer,
    first: u32,
    count: u32,
    viewports: *const vk::Viewport,
) {
    note(buffer, |pass| pass.viewport_inside = true);
    unsafe {
        if let Some(raw) = next_for(buffer, SET_VIEWPORT) {
            let next: vk::PFN_vkCmdSetViewport = transmute(raw);
            next(buffer, first, count, viewports);
        }
    }
}

// draw: counts, passes on; calls note_direct, next vkCmdDraw.
unsafe extern "system" fn draw(
    buffer: vk::CommandBuffer,
    vertices: u32,
    instances: u32,
    first_vertex: u32,
    first_instance: u32,
) {
    note_direct(buffer, vertices, instances);
    unsafe {
        if let Some(raw) = next_for(buffer, DRAW) {
            let next: vk::PFN_vkCmdDraw = transmute(raw);
            next(buffer, vertices, instances, first_vertex, first_instance);
        }
    }
}

// draw_indexed: counts, passes on; calls note_direct, next vkCmdDrawIndexed.
unsafe extern "system" fn draw_indexed(
    buffer: vk::CommandBuffer,
    indices: u32,
    instances: u32,
    first_index: u32,
    vertex_offset: i32,
    first_instance: u32,
) {
    note_direct(buffer, indices, instances);
    unsafe {
        if let Some(raw) = next_for(buffer, INDEXED) {
            let next: vk::PFN_vkCmdDrawIndexed = transmute(raw);
            next(buffer, indices, instances, first_index, vertex_offset, first_instance);
        }
    }
}

// draw_indirect: counts, passes on; calls note_indirect, next vkCmdDrawIndirect.
unsafe extern "system" fn draw_indirect(
    buffer: vk::CommandBuffer,
    list: vk::Buffer,
    offset: vk::DeviceSize,
    count: u32,
    stride: u32,
) {
    note_indirect(buffer, count);
    unsafe {
        if let Some(raw) = next_for(buffer, INDIRECT) {
            let next: vk::PFN_vkCmdDrawIndirect = transmute(raw);
            next(buffer, list, offset, count, stride);
        }
    }
}

// draw_indexed_indirect: counts, passes on; calls note_indirect, next vkCmdDrawIndexedIndirect.
unsafe extern "system" fn draw_indexed_indirect(
    buffer: vk::CommandBuffer,
    list: vk::Buffer,
    offset: vk::DeviceSize,
    count: u32,
    stride: u32,
) {
    note_indirect(buffer, count);
    unsafe {
        if let Some(raw) = next_for(buffer, INDEXED_INDIRECT) {
            let next: vk::PFN_vkCmdDrawIndexedIndirect = transmute(raw);
            next(buffer, list, offset, count, stride);
        }
    }
}

// draw_count: counts, passes on; calls note_indirect, next vkCmdDrawIndirectCount.
unsafe extern "system" fn draw_count(
    buffer: vk::CommandBuffer,
    list: vk::Buffer,
    offset: vk::DeviceSize,
    count_list: vk::Buffer,
    count_offset: vk::DeviceSize,
    max_count: u32,
    stride: u32,
) {
    note_indirect(buffer, max_count);
    unsafe {
        if let Some(raw) = next_for(buffer, COUNT) {
            let next: vk::PFN_vkCmdDrawIndirectCount = transmute(raw);
            next(buffer, list, offset, count_list, count_offset, max_count, stride);
        }
    }
}

// draw_count_khr: counts, passes on; calls note_indirect, next vkCmdDrawIndirectCountKHR.
unsafe extern "system" fn draw_count_khr(
    buffer: vk::CommandBuffer,
    list: vk::Buffer,
    offset: vk::DeviceSize,
    count_list: vk::Buffer,
    count_offset: vk::DeviceSize,
    max_count: u32,
    stride: u32,
) {
    note_indirect(buffer, max_count);
    unsafe {
        if let Some(raw) = next_for(buffer, COUNT_KHR) {
            let next: vk::PFN_vkCmdDrawIndirectCount = transmute(raw);
            next(buffer, list, offset, count_list, count_offset, max_count, stride);
        }
    }
}

// indexed_count: counts, passes on; calls note_indirect, next vkCmdDrawIndexedIndirectCount.
unsafe extern "system" fn indexed_count(
    buffer: vk::CommandBuffer,
    list: vk::Buffer,
    offset: vk::DeviceSize,
    count_list: vk::Buffer,
    count_offset: vk::DeviceSize,
    max_count: u32,
    stride: u32,
) {
    note_indirect(buffer, max_count);
    unsafe {
        if let Some(raw) = next_for(buffer, INDEXED_COUNT) {
            let next: vk::PFN_vkCmdDrawIndexedIndirectCount = transmute(raw);
            next(buffer, list, offset, count_list, count_offset, max_count, stride);
        }
    }
}

// indexed_count_khr: counts, passes on; calls note_indirect, next vkCmdDrawIndexedIndirectCountKHR.
unsafe extern "system" fn indexed_count_khr(
    buffer: vk::CommandBuffer,
    list: vk::Buffer,
    offset: vk::DeviceSize,
    count_list: vk::Buffer,
    count_offset: vk::DeviceSize,
    max_count: u32,
    stride: u32,
) {
    note_indirect(buffer, max_count);
    unsafe {
        if let Some(raw) = next_for(buffer, INDEXED_COUNT_KHR) {
            let next: vk::PFN_vkCmdDrawIndexedIndirectCount = transmute(raw);
            next(buffer, list, offset, count_list, count_offset, max_count, stride);
        }
    }
}
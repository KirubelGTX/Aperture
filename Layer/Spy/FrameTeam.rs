// FrameTeam.rs - spies on framebuffer creation and
// logs each different picture team only once.

use crate::log::write_line;
use crate::next_table::{DEVICES, dispatch_key};
use crate::view_info::format_of;
use ash::vk;
use std::collections::BTreeSet;
use std::mem::transmute;
use std::slice::from_raw_parts;
use std::sync::Mutex;

static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

// create_framebuffer: passes creation on, logs the team; calls dispatch_key, next vkCreateFramebuffer, log_team.
pub unsafe extern "system" fn create_framebuffer(
    device: vk::Device,
    create_info: *const vk::FramebufferCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    framebuffer: *mut vk::Framebuffer,
) -> vk::Result {
    unsafe {
        let key = dispatch_key(device);
        let entry = DEVICES.lock().ok().and_then(|table| table.get(&key).copied());
        let Some(raw) = entry.and_then(|next| next(device, c"vkCreateFramebuffer".as_ptr())) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateFramebuffer = transmute(raw);
        let result = next(device, create_info, allocator, framebuffer);
        if result == vk::Result::SUCCESS {
            log_team(&*create_info);
        }
        result
    }
}

// log_team: writes size and formats if new; calls from_raw_parts, format_of, write_line.
unsafe fn log_team(info: &vk::FramebufferCreateInfo<'_>) {
    let imageless = info.flags.contains(vk::FramebufferCreateFlags::IMAGELESS);
    let formats: Vec<Option<vk::Format>> = if imageless || info.attachment_count == 0 {
        Vec::new()
    } else {
        let views = unsafe { from_raw_parts(info.p_attachments, info.attachment_count as usize) };
        views.iter().map(|view| format_of(*view)).collect()
    };
    let team = format!("Team: {}x{} {formats:?}", info.width, info.height);
    if let Ok(mut seen) = SEEN.lock()
        && seen.insert(team.clone())
    {
        write_line(&team);
    }
}
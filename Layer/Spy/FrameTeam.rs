// FrameTeam.rs - spies on framebuffer creation and
// shares each picture team with the scene trackers.

use crate::next_table::{DEVICES, dispatch_key};
use crate::scene_color::remember_team;
use crate::scene_pass::remember;
use crate::view_info::format_of;
use ash::vk;
use std::mem::transmute;
use std::slice::from_raw_parts;

// create_framebuffer: passes creation on, shares the team; calls dispatch_key, next vkCreateFramebuffer, share_team.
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
            share_team(*framebuffer, &*create_info);
        }
        result
    }
}

// share_team: gives views and formats to the trackers; calls from_raw_parts, format_of, remember_team, remember.
unsafe fn share_team(framebuffer: vk::Framebuffer, info: &vk::FramebufferCreateInfo<'_>) {
    let imageless = info.flags.contains(vk::FramebufferCreateFlags::IMAGELESS);
    let views = if imageless || info.attachment_count == 0 {
        &[]
    } else {
        unsafe { from_raw_parts(info.p_attachments, info.attachment_count as usize) }
    };
    let formats: Vec<Option<vk::Format>> = views.iter().map(|view| format_of(*view)).collect();
    remember_team(framebuffer, &formats, views);
    remember(framebuffer, &formats);
}
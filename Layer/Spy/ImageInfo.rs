// ImageInfo.rs - spies on image creation and logs
// the pictures the game can draw into.

use crate::log::write_line;
use crate::next_table::{DEVICES, dispatch_key};
use ash::vk;
use std::mem::transmute;

// create_image: passes creation on, logs draw targets; calls dispatch_key, next vkCreateImage, write_line.
pub unsafe extern "system" fn create_image(
    device: vk::Device,
    create_info: *const vk::ImageCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    image: *mut vk::Image,
) -> vk::Result {
    unsafe {
        let key = dispatch_key(device);
        let entry = DEVICES.lock().ok().and_then(|table| table.get(&key).copied());
        let Some(raw) = entry.and_then(|next| next(device, c"vkCreateImage".as_ptr())) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateImage = transmute(raw);
        let result = next(device, create_info, allocator, image);
        let info = &*create_info;
        let targets = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
        if result == vk::Result::SUCCESS && info.usage.intersects(targets) {
            let (size, format, usage) = (info.extent, info.format, info.usage);
            write_line(&format!("Image: {}x{} {format:?} {usage:?}", size.width, size.height));
        }
        result
    }
}

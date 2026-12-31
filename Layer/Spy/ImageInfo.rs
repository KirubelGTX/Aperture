// ImageInfo.rs - spies on image creation, adds copy
// rights and remembers each image.

use crate::allow_copy::allow_copy;
use crate::next_table::{DEVICES, dispatch_key};
use crate::scene_color::remember_image;
use ash::vk;
use std::mem::transmute;

// create_image: passes creation on, remembers it; calls dispatch_key, allow_copy, next vkCreateImage, remember_image.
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
        let info = allow_copy(*create_info);
        let result = next(device, &info, allocator, image);
        if result == vk::Result::SUCCESS {
            let size = vk::Extent2D { width: info.extent.width, height: info.extent.height };
            remember_image(*image, info.format, info.usage, size);
        }
        result
    }
}
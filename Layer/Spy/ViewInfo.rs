// ViewInfo.rs - spies on image view creation and
// remembers which format each view shows.

use crate::next_table::{DEVICES, dispatch_key};
use crate::scene_color::remember_view;
use ash::vk::{self, Handle};
use std::collections::BTreeMap;
use std::mem::transmute;
use std::sync::Mutex;

static FORMATS: Mutex<BTreeMap<u64, vk::Format>> = Mutex::new(BTreeMap::new());

// format_of: gives the remembered format of a view; calls as_raw.
pub fn format_of(view: vk::ImageView) -> Option<vk::Format> {
    FORMATS.lock().ok().and_then(|table| table.get(&view.as_raw()).copied())
}

// create_image_view: passes creation on, saves format; calls dispatch_key, next vkCreateImageView, remember_view.
pub unsafe extern "system" fn create_image_view(
    device: vk::Device,
    create_info: *const vk::ImageViewCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    view: *mut vk::ImageView,
) -> vk::Result {
    unsafe {
        let key = dispatch_key(device);
        let entry = DEVICES.lock().ok().and_then(|table| table.get(&key).copied());
        let Some(raw) = entry.and_then(|next| next(device, c"vkCreateImageView".as_ptr())) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateImageView = transmute(raw);
        let result = next(device, create_info, allocator, view);
        if result == vk::Result::SUCCESS {
            remember_view(*view, (*create_info).image);
            if let Ok(mut table) = FORMATS.lock() {
                table.insert((*view).as_raw(), (*create_info).format);
            }
        }
        result
    }
}
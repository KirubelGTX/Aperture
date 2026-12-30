// SwapchainSize.rs - spies on swapchain creation
// and logs the window picture size.

use crate::log::write_line;
use crate::next_table::{DEVICES, dispatch_key};
use ash::vk;
use std::mem::transmute;
use std::sync::atomic::{AtomicU64, Ordering};

static SIZE: AtomicU64 = AtomicU64::new(0);

// window_size: gives the last swapchain width and height; calls load.
pub fn window_size() -> (u32, u32) {
    let packed = SIZE.load(Ordering::Relaxed);
    ((packed >> 32) as u32, packed as u32)
}

// create_swapchain: passes creation on, saves and logs size; calls dispatch_key, next vkCreateSwapchainKHR, write_line.
pub unsafe extern "system" fn create_swapchain(
    device: vk::Device,
    create_info: *const vk::SwapchainCreateInfoKHR<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    swapchain: *mut vk::SwapchainKHR,
) -> vk::Result {
    unsafe {
        let key = dispatch_key(device);
        let entry = DEVICES.lock().ok().and_then(|table| table.get(&key).copied());
        let Some(raw) = entry.and_then(|next| next(device, c"vkCreateSwapchainKHR".as_ptr())) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateSwapchainKHR = transmute(raw);
        let result = next(device, create_info, allocator, swapchain);
        if result == vk::Result::SUCCESS {
            let size = (*create_info).image_extent;
            SIZE.store((u64::from(size.width) << 32) | u64::from(size.height), Ordering::Relaxed);
            write_line(&format!("Swapchain size: {}x{}", size.width, size.height));
        }
        result
    }
}
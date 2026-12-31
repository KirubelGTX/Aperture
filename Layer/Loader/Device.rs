// Device.rs - passes device create and destroy
// to the next layer or driver.

use crate::link_types::{DEVICE_CHAIN_TYPE, DeviceLink, find_link_info};
use crate::next_table::{DEVICES, INSTANCES, dispatch_key};
use crate::spare_image::destroy_spares;
use ash::vk;
use std::mem::transmute;

// create_device: passes creation on; calls find_link_info, dispatch_key, next vkCreateDevice.
pub unsafe extern "system" fn create_device(
    physical_device: vk::PhysicalDevice,
    create_info: *const vk::DeviceCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    device: *mut vk::Device,
) -> vk::Result {
    unsafe {
        let Some(chain) = find_link_info::<DeviceLink>((*create_info).p_next, DEVICE_CHAIN_TYPE) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let link = (*chain).layer_info;
        let get_instance = (*link).get_instance_proc_addr;
        let get_device = (*link).get_device_proc_addr;
        (*chain).layer_info = (*link).next;
        let key = dispatch_key(physical_device);
        let Some(owner) = INSTANCES.lock().ok().and_then(|table| table.get(&key).copied()) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let Some(raw) = get_instance(owner.instance, c"vkCreateDevice".as_ptr()) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateDevice = transmute(raw);
        let result = next(physical_device, create_info, allocator, device);
        if result == vk::Result::SUCCESS && let Ok(mut table) = DEVICES.lock() {
            table.insert(dispatch_key(*device), get_device);
        }
        result
    }
}

// destroy_device: frees spares, forgets the device; calls destroy_spares, dispatch_key, next vkDestroyDevice.
pub unsafe extern "system" fn destroy_device(
    device: vk::Device,
    allocator: *const vk::AllocationCallbacks<'_>,
) {
    if device == vk::Device::null() {
        return;
    }
    unsafe {
        destroy_spares(device);
        let key = dispatch_key(device);
        let entry = DEVICES.lock().ok().and_then(|mut table| table.remove(&key));
        if let Some(get_proc_addr) = entry
            && let Some(raw) = get_proc_addr(device, c"vkDestroyDevice".as_ptr())
        {
            let next: vk::PFN_vkDestroyDevice = transmute(raw);
            next(device, allocator);
        }
    }
}
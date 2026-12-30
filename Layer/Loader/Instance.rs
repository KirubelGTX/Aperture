// Instance.rs - passes instance create and destroy
// to the next layer or driver.

use crate::link_types::{INSTANCE_CHAIN_TYPE, InstanceLink, find_link_info};
use crate::log::write_line;
use crate::next_table::{INSTANCES, InstanceNext, dispatch_key};
use ash::vk;
use std::mem::transmute;

// create_instance: passes creation on; calls find_link_info, next vkCreateInstance, write_line.
pub unsafe extern "system" fn create_instance(
    create_info: *const vk::InstanceCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    instance: *mut vk::Instance,
) -> vk::Result {
    unsafe {
        let Some(chain) = find_link_info::<InstanceLink>((*create_info).p_next, INSTANCE_CHAIN_TYPE) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let link = (*chain).layer_info;
        let get_proc_addr = (*link).get_instance_proc_addr;
        (*chain).layer_info = (*link).next;
        let Some(raw) = get_proc_addr(vk::Instance::null(), c"vkCreateInstance".as_ptr()) else {
            return vk::Result::ERROR_INITIALIZATION_FAILED;
        };
        let next: vk::PFN_vkCreateInstance = transmute(raw);
        let result = next(create_info, allocator, instance);
        if result == vk::Result::SUCCESS && let Ok(mut table) = INSTANCES.lock() {
            let entry = InstanceNext { instance: *instance, get_proc_addr };
            table.insert(dispatch_key(*instance), entry);
            write_line("Aperture loaded");
        }
        result
    }
}

// destroy_instance: forgets the instance; calls dispatch_key, next vkDestroyInstance.
pub unsafe extern "system" fn destroy_instance(
    instance: vk::Instance,
    allocator: *const vk::AllocationCallbacks<'_>,
) {
    if instance == vk::Instance::null() {
        return;
    }
    unsafe {
        let key = dispatch_key(instance);
        let entry = INSTANCES.lock().ok().and_then(|mut table| table.remove(&key));
        if let Some(entry) = entry
            && let Some(raw) = (entry.get_proc_addr)(instance, c"vkDestroyInstance".as_ptr())
        {
            let next: vk::PFN_vkDestroyInstance = transmute(raw);
            next(instance, allocator);
        }
    }
}
// LinkTypes.rs - loader structs that `ash` does not have.
// Layouts follow the Vulkan header vk_layer.h.

use ash::vk;
use std::ffi::c_void;

pub const INSTANCE_CHAIN_TYPE: i32 = 47;
pub const DEVICE_CHAIN_TYPE: i32 = 48;
pub const LINK_INFO: i32 = 0;

#[repr(C)]
pub struct NegotiateLayerInterface {
    pub struct_type: i32,
    pub p_next: *mut c_void,
    pub interface_version: u32,
    pub get_instance_proc_addr: Option<vk::PFN_vkGetInstanceProcAddr>,
    pub get_device_proc_addr: Option<vk::PFN_vkGetDeviceProcAddr>,
    pub get_physical_device_proc_addr: Option<vk::PFN_vkGetInstanceProcAddr>,
}

#[repr(C)]
pub struct InstanceLink {
    pub next: *mut InstanceLink,
    pub get_instance_proc_addr: vk::PFN_vkGetInstanceProcAddr,
    pub get_physical_device_proc_addr: Option<vk::PFN_vkGetInstanceProcAddr>,
}

#[repr(C)]
pub struct DeviceLink {
    pub next: *mut DeviceLink,
    pub get_instance_proc_addr: vk::PFN_vkGetInstanceProcAddr,
    pub get_device_proc_addr: vk::PFN_vkGetDeviceProcAddr,
}

#[repr(C)]
pub struct ChainInfo<T> {
    pub struct_type: i32,
    pub p_next: *const c_void,
    pub function: i32,
    pub layer_info: *mut T,
}

// find_link_info: finds the loader's link struct in a pNext chain; calls nothing.
pub unsafe fn find_link_info<T>(mut p_next: *const c_void, wanted: i32) -> Option<*mut ChainInfo<T>> {
    while !p_next.is_null() {
        let info = p_next as *mut ChainInfo<T>;
        unsafe {
            if (*info).struct_type == wanted && (*info).function == LINK_INFO {
                return Some(info);
            }
            p_next = (*info).p_next;
        }
    }
    None
}

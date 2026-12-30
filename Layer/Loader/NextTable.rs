// NextTable.rs - remembers who is next in the chain
// for each instance and device.

use ash::vk;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Copy)]
pub struct InstanceNext {
    pub instance: vk::Instance,
    pub get_proc_addr: vk::PFN_vkGetInstanceProcAddr,
}

pub static INSTANCES: Mutex<BTreeMap<usize, InstanceNext>> = Mutex::new(BTreeMap::new());
pub static DEVICES: Mutex<BTreeMap<usize, vk::PFN_vkGetDeviceProcAddr>> = Mutex::new(BTreeMap::new());

// dispatch_key: reads the loader's table pointer inside a handle; calls as_raw.
pub unsafe fn dispatch_key<H: vk::Handle>(handle: H) -> usize {
    unsafe { *(handle.as_raw() as usize as *const usize) }
}

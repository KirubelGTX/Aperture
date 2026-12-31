// SpareImage.rs - makes, reuses and destroys the
// spare pictures the stretch draws into.

use crate::next_table::{DEVICES, dispatch_key};
use ash::vk::{self, Handle};
use std::collections::BTreeMap;
use std::mem::transmute;
use std::ptr::null;
use std::sync::Mutex;

type Key = (u64, u32, u32, i32);

static SPARES: Mutex<BTreeMap<Key, (vk::Image, vk::DeviceMemory)>> = Mutex::new(BTreeMap::new());

// load_calls: loads the next device functions; calls dispatch_key, DeviceFnV1_0::load.
pub unsafe fn load_calls(device: vk::Device) -> Option<ash::DeviceFnV1_0> {
    let key = unsafe { dispatch_key(device) };
    let next = DEVICES.lock().ok().and_then(|table| table.get(&key).copied())?;
    Some(ash::DeviceFnV1_0::load(|name| unsafe { transmute(next(device, name.as_ptr())) }))
}

// spare_for: gives a spare of this size and format; calls get, make, insert.
pub unsafe fn spare_for(
    device: vk::Device,
    calls: &ash::DeviceFnV1_0,
    size: vk::Extent2D,
    format: vk::Format,
) -> Option<vk::Image> {
    let key = (device.as_raw(), size.width, size.height, format.as_raw());
    let mut spares = SPARES.lock().ok()?;
    if let Some((image, _)) = spares.get(&key) {
        return Some(*image);
    }
    let made = unsafe { make(device, calls, size, format)? };
    spares.insert(key, made);
    Some(made.0)
}

// make: creates an image with its memory; calls create_image, allocate_memory, bind_image_memory.
unsafe fn make(
    device: vk::Device,
    calls: &ash::DeviceFnV1_0,
    size: vk::Extent2D,
    format: vk::Format,
) -> Option<(vk::Image, vk::DeviceMemory)> {
    let info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(format)
        .extent(vk::Extent3D { width: size.width, height: size.height, depth: 1 })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST);
    unsafe {
        let mut image = vk::Image::null();
        if (calls.create_image)(device, &info, null(), &mut image) != vk::Result::SUCCESS {
            return None;
        }
        let mut needs = vk::MemoryRequirements::default();
        (calls.get_image_memory_requirements)(device, image, &mut needs);
        // Any memory type in the allowed bits is legal, so take the first one.
        let ask = vk::MemoryAllocateInfo::default()
            .allocation_size(needs.size)
            .memory_type_index(needs.memory_type_bits.trailing_zeros());
        let mut memory = vk::DeviceMemory::null();
        if (calls.allocate_memory)(device, &ask, null(), &mut memory) != vk::Result::SUCCESS {
            (calls.destroy_image)(device, image, null());
            return None;
        }
        if (calls.bind_image_memory)(device, image, memory, 0) != vk::Result::SUCCESS {
            (calls.destroy_image)(device, image, null());
            (calls.free_memory)(device, memory, null());
            return None;
        }
        Some((image, memory))
    }
}

// destroy_spares: frees this device's spares; calls load_calls, retain, destroy_image, free_memory.
pub unsafe fn destroy_spares(device: vk::Device) {
    let Some(calls) = (unsafe { load_calls(device) }) else {
        return;
    };
    if let Ok(mut spares) = SPARES.lock() {
        spares.retain(|key, (image, memory)| {
            let ours = key.0 == device.as_raw();
            if ours {
                unsafe {
                    (calls.destroy_image)(device, *image, null());
                    (calls.free_memory)(device, *memory, null());
                }
            }
            !ours
        });
    }
}
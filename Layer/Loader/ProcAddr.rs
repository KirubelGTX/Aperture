// ProcAddr.rs - answers "where is this function?"
// with ours, or asks the next one in the chain.

use crate::apply_shrink;
use crate::device::{create_device, destroy_device};
use crate::draw_area;
use crate::draw_count;
use crate::draw_start;
use crate::frame_order;
use crate::glide_scale;
use crate::gpu_timer;
use crate::hold_fps;
use crate::frame_team::create_framebuffer;
use crate::image_info::create_image;
use crate::instance::{create_instance, destroy_instance};
use crate::next_table::{DEVICES, INSTANCES, dispatch_key};
use crate::pick_scale;
use crate::scene_color;
use crate::scene_pass;
use crate::stretch_scene;
use crate::swapchain_size::create_swapchain;
use crate::view_info::create_image_view;
use ash::vk;
use std::ffi::{CStr, c_char};
use std::mem::transmute;

// get_instance_proc_addr: finds instance functions; calls dispatch_key, next vkGetInstanceProcAddr.
pub unsafe extern "system" fn get_instance_proc_addr(
    instance: vk::Instance,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    unsafe {
        let ours: Option<*const ()> = match CStr::from_ptr(name).to_bytes() {
            b"vkGetInstanceProcAddr" => Some(get_instance_proc_addr as *const ()),
            b"vkCreateInstance" => Some(create_instance as *const ()),
            b"vkDestroyInstance" => Some(destroy_instance as *const ()),
            b"vkCreateDevice" => Some(create_device as *const ()),
            b"vkGetDeviceProcAddr" => Some(get_device_proc_addr as *const ()),
            b"vkDestroyDevice" => Some(destroy_device as *const ()),
            _ => None,
        };
        if let Some(function) = ours {
            return transmute::<*const (), vk::PFN_vkVoidFunction>(function);
        }
        if instance == vk::Instance::null() {
            return None;
        }
        let key = dispatch_key(instance);
        let entry = INSTANCES.lock().ok().and_then(|table| table.get(&key).copied());
        entry.and_then(|next| (next.get_proc_addr)(instance, name))
    }
}

// get_device_proc_addr: finds device functions; calls dispatch_key, next vkGetDeviceProcAddr.
pub unsafe extern "system" fn get_device_proc_addr(
    device: vk::Device,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    unsafe {
        let ours: Option<*const ()> = match CStr::from_ptr(name).to_bytes() {
            b"vkGetDeviceProcAddr" => Some(get_device_proc_addr as *const ()),
            b"vkDestroyDevice" => Some(destroy_device as *const ()),
            _ => None,
        };
        if let Some(function) = ours {
            return transmute::<*const (), vk::PFN_vkVoidFunction>(function);
        }
        if device == vk::Device::null() {
            return None;
        }
        let key = dispatch_key(device);
        let entry = DEVICES.lock().ok().and_then(|table| table.get(&key).copied());
        let found = entry.and_then(|next| next(device, name));
        let spy: Option<*const ()> = match CStr::from_ptr(name).to_bytes() {
            b"vkCreateSwapchainKHR" => Some(create_swapchain as *const ()),
            b"vkCreateImage" => Some(create_image as *const ()),
            b"vkCreateImageView" => Some(create_image_view as *const ()),
            b"vkCreateFramebuffer" => Some(create_framebuffer as *const ()),
            _ => None,
        };
        match spy {
            Some(function) if found.is_some() => {
                transmute::<*const (), vk::PFN_vkVoidFunction>(function)
            }
            _ => {
                let bytes = CStr::from_ptr(name).to_bytes();
                let shrunk = apply_shrink::hook(device, bytes, found);
                let drawn = draw_start::hook(device, bytes, draw_area::hook(device, bytes, shrunk));
                let watched = scene_pass::hook(device, bytes, drawn);
                let counted = draw_count::hook(device, bytes, watched);
                let colored = scene_color::hook(device, bytes, counted);
                let ordered = frame_order::hook(device, bytes, colored);
                let stretched = stretch_scene::hook(device, bytes, ordered);
                let held = hold_fps::hook(device, bytes, stretched);
                let glided = glide_scale::hook(device, bytes, held);
                let picked = pick_scale::hook(device, bytes, glided);
                gpu_timer::hook(device, bytes, picked)
            }
        }
    }
}
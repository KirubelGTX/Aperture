// lib.rs - front door of the Aperture Vulkan layer:
// agrees on the interface version and hands over our functions.

#[path = "../Upscale/AllowCopy.rs"]
mod allow_copy;
#[path = "../Scale/ApplyShrink.rs"]
mod apply_shrink;
#[path = "../Loader/Device.rs"]
mod device;
#[path = "../Spy/DrawArea.rs"]
mod draw_area;
#[path = "../Spy/DrawCount.rs"]
mod draw_count;
#[path = "../Spy/DrawStart.rs"]
mod draw_start;
#[path = "../Spy/FrameOrder.rs"]
mod frame_order;
#[path = "../Spy/FrameTeam.rs"]
mod frame_team;
#[path = "../Auto/HoldFps.rs"]
mod hold_fps;
#[path = "../Spy/ImageInfo.rs"]
mod image_info;
#[path = "../Auto/GlideScale.rs"]
mod glide_scale;
#[path = "../Auto/GpuTimer.rs"]
mod gpu_timer;
#[path = "../Loader/Instance.rs"]
mod instance;
#[path = "../Loader/LinkTypes.rs"]
mod link_types;
#[path = "../Logging/Log.rs"]
mod log;
#[path = "../Loader/NextTable.rs"]
mod next_table;
#[path = "../Auto/PickScale.rs"]
mod pick_scale;
#[path = "../Loader/ProcAddr.rs"]
mod proc_addr;
#[path = "../Auto/ReadSettings.rs"]
mod read_settings;
#[path = "../Spy/SceneColor.rs"]
mod scene_color;
#[path = "../Spy/ScenePass.rs"]
mod scene_pass;
#[path = "../Scale/ShrinkArea.rs"]
mod shrink_area;
#[path = "../Upscale/SpareImage.rs"]
mod spare_image;
#[path = "../Upscale/StretchScene.rs"]
mod stretch_scene;
#[path = "../Spy/SwapchainSize.rs"]
mod swapchain_size;
#[path = "../Spy/ViewInfo.rs"]
mod view_info;

use ash::vk;
use link_types::NegotiateLayerInterface;
use proc_addr::{get_device_proc_addr, get_instance_proc_addr};

// vkNegotiateLoaderLayerInterfaceVersion: agrees on version 2; hands over get_*_proc_addr.
#[unsafe(no_mangle)]
#[allow(non_snake_case, clippy::missing_safety_doc)]
pub unsafe extern "system" fn vkNegotiateLoaderLayerInterfaceVersion(
    version_info: *mut NegotiateLayerInterface,
) -> vk::Result {
    match unsafe { version_info.as_mut() } {
        Some(info) if info.interface_version >= 2 => {
            info.interface_version = 2;
            info.get_instance_proc_addr = Some(get_instance_proc_addr);
            info.get_device_proc_addr = Some(get_device_proc_addr);
            info.get_physical_device_proc_addr = None;
            vk::Result::SUCCESS
        }
        _ => vk::Result::ERROR_INITIALIZATION_FAILED,
    }
}
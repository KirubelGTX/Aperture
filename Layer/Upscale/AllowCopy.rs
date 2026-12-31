// AllowCopy.rs - lets the layer copy from the scene
// color pictures by adding copy permissions at creation.

use ash::vk;

// allow_copy: adds copy permissions to HDR color targets; calls contains.
pub fn allow_copy(mut info: vk::ImageCreateInfo<'_>) -> vk::ImageCreateInfo<'_> {
    if info.format == vk::Format::R16G16B16A16_SFLOAT && info.usage.contains(vk::ImageUsageFlags::COLOR_ATTACHMENT) {
        info.usage |= vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST;
    }
    info
}
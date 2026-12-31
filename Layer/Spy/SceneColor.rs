// SceneColor.rs - remembers images and views, and
// finds the color picture of a scene framebuffer.

use ash::vk::{self, Handle};
use std::collections::BTreeMap;
use std::sync::Mutex;

type Facts = (vk::Format, vk::ImageUsageFlags, vk::Extent2D);

static IMAGES: Mutex<BTreeMap<u64, Facts>> = Mutex::new(BTreeMap::new());
static VIEWS: Mutex<BTreeMap<u64, u64>> = Mutex::new(BTreeMap::new());
static SCENES: Mutex<BTreeMap<u64, (usize, vk::ImageView)>> = Mutex::new(BTreeMap::new());

// remember_image: keeps format, uses and size of an image; calls as_raw, insert.
pub fn remember_image(image: vk::Image, format: vk::Format, usage: vk::ImageUsageFlags, size: vk::Extent2D) {
    if let Ok(mut images) = IMAGES.lock() {
        images.insert(image.as_raw(), (format, usage, size));
    }
}

// remember_view: keeps which image a view shows; calls as_raw, insert.
pub fn remember_view(view: vk::ImageView, image: vk::Image) {
    if let Ok(mut views) = VIEWS.lock() {
        views.insert(view.as_raw(), image.as_raw());
    }
}

// image_of: gives the image a view shows; calls as_raw, get.
fn image_of(view: vk::ImageView) -> Option<u64> {
    VIEWS.lock().ok().and_then(|views| views.get(&view.as_raw()).copied())
}

// scene_target: gives the color picture of a scene framebuffer; calls get, image_of, from_raw.
pub fn scene_target(
    framebuffer: vk::Framebuffer,
) -> Option<(usize, vk::Image, vk::Extent2D, vk::Format, vk::ImageUsageFlags)> {
    let (count, view) = SCENES.lock().ok()?.get(&framebuffer.as_raw()).copied()?;
    let image = image_of(view)?;
    let (format, usage, size) = IMAGES.lock().ok()?.get(&image).copied()?;
    Some((count, vk::Image::from_raw(image), size, format, usage))
}

// remember_team: keeps the first view of a scene framebuffer; calls as_raw, insert, remove.
pub fn remember_team(framebuffer: vk::Framebuffer, formats: &[Option<vk::Format>], views: &[vk::ImageView]) {
    let Ok(mut scenes) = SCENES.lock() else {
        return;
    };
    let scene = matches!(formats.len(), 2 | 5) && formats.last() == Some(&Some(vk::Format::D32_SFLOAT));
    match views.first() {
        Some(view) if scene => scenes.insert(framebuffer.as_raw(), (formats.len(), *view)),
        _ => scenes.remove(&framebuffer.as_raw()),
    };
}
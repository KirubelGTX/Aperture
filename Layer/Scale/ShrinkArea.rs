// ShrinkArea.rs - makes a full-window drawing area
// smaller by the current scale, leaves others alone.

use crate::pick_scale::scale;
use crate::swapchain_size::window_size;
use ash::vk;

// shrink: scales a viewport that matches the window size; calls window_size, scale, round.
pub fn shrink(area: vk::Viewport) -> vk::Viewport {
    let (width, height) = window_size();
    if area.width == width as f32 && area.height.abs() == height as f32 {
        let scale = scale();
        let (width, height) = ((area.width * scale).round(), (area.height * scale).round());
        return vk::Viewport { width, height, ..area };
    }
    area
}
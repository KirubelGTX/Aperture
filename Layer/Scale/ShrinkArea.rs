// ShrinkArea.rs - makes a full-window drawing area
// smaller by the current scale, leaves others alone.

use crate::glide_scale::shown;
use crate::read_settings::stretching;
use crate::swapchain_size::window_size;
use ash::vk;

// shrink: scales a viewport that matches the window size; calls window_size, scale, round.
pub fn shrink(area: vk::Viewport) -> vk::Viewport {
    let (width, height) = window_size();
    if area.width == width as f32 && area.height.abs() == height as f32 {
        let scale = shown();
        let (width, height) = ((area.width * scale).round(), (area.height * scale).round());
        if stretching() {
            // The stretch copies from the corner, so the picture must stay there.
            return vk::Viewport { width, height, ..area };
        }
        let x = area.x + ((area.width - width) / 2.0).round();
        let y = area.y + ((area.height - height) / 2.0).round();
        return vk::Viewport { x, y, width, height, ..area };
    }
    area
}
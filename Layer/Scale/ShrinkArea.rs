// ShrinkArea.rs - makes a full-window drawing area
// smaller (fixed 2/3 test) and leaves others alone.

use crate::swapchain_size::window_size;
use ash::vk;

const SCALE: f32 = 2.0 / 3.0;

// shrink: scales a viewport that matches the window size; calls window_size.
pub fn shrink(area: vk::Viewport) -> vk::Viewport {
    let (width, height) = window_size();
    if area.width == width as f32 && area.height.abs() == height as f32 {
        return vk::Viewport { width: area.width * SCALE, height: area.height * SCALE, ..area };
    }
    area
}
// ReadSettings.rs - reads the mode and the FPS goal
// that the user typed before starting the game.

use std::env::var;

const DEFAULT_FPS: f32 = 62.0;

// stretching: true unless APERTURE_MODE is "native"; calls var, eq_ignore_ascii_case.
pub fn stretching() -> bool {
    !var("APERTURE_MODE").is_ok_and(|mode| mode.trim().eq_ignore_ascii_case("native"))
}

// waiting: true only when APERTURE_WAIT is "on"; calls var, eq_ignore_ascii_case.
pub fn waiting() -> bool {
    var("APERTURE_WAIT").is_ok_and(|wait| wait.trim().eq_ignore_ascii_case("on"))
}

// gliding: true only when APERTURE_GLIDE is "on"; calls var, eq_ignore_ascii_case.
pub fn gliding() -> bool {
    var("APERTURE_GLIDE").is_ok_and(|glide| glide.trim().eq_ignore_ascii_case("on"))
}

// lowest_height: reads APERTURE_MIN_HEIGHT, or gives none (no limit); calls var, parse.
pub fn lowest_height() -> Option<f32> {
    var("APERTURE_MIN_HEIGHT")
        .ok()
        .and_then(|text| text.trim().parse::<f32>().ok())
        .filter(|height| *height > 0.0)
}

// target_fps: reads APERTURE_FPS, or gives 62; calls var, parse.
pub fn target_fps() -> f32 {
    var("APERTURE_FPS")
        .ok()
        .and_then(|text| text.trim().parse::<f32>().ok())
        .filter(|fps| *fps > 0.0)
        .unwrap_or(DEFAULT_FPS)
}
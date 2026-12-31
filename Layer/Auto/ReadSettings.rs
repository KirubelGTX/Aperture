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

// target_fps: reads APERTURE_FPS, or gives 62; calls var, parse.
pub fn target_fps() -> f32 {
    var("APERTURE_FPS")
        .ok()
        .and_then(|text| text.trim().parse::<f32>().ok())
        .filter(|fps| *fps > 0.0)
        .unwrap_or(DEFAULT_FPS)
}
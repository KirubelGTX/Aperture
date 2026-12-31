> README.md - Project Aperture overview:
> goal, stack, files, problems, progress.

# Project Aperture

**Dynamic resolution for Vulkan games on Windows.**

Project Aperture is a Vulkan layer that shrinks a game's 3D scene, stretches it
back to the window, and picks the size from an FPS goal.
It currently works with GravityMark only.

| Item | Detail |
|---|---|
| Status | Shrink, stretch and FPS-based auto size work in GravityMark |
| Platform | Windows |
| Graphics API | Vulkan (DirectX may be ported later) |
| UI | C# (.NET SDK 8.0.428), not started |
| Background | Rust 1.101.0 (`x86_64-pc-windows-msvc`) |
| Backup | C++, only if Rust can't call a Windows API |
| Build tools | Visual Studio Build Tools 2026 |
| Vulkan SDK | 1.4.370 |
| Test app | GravityMark (Vulkan, windowed and borderless) |
| Test GPU | Intel Iris Xe Graphics |

## Settings
- `APERTURE_MODE`: `stretch` (default) fills the window; `native` does not stretch.
- `APERTURE_FPS`: FPS goal, default 62.

## Benchmarks (1920x1080, 50,000 asteroids, borderless, one run each)

| Setup | Score | FPS |
|---|---|---|
| Layer off | 8,193 | 49.0 |
| Fixed 720p, stretched | 9,305 | 55.7 |
| Fixed 720p, no stretch | 10,188 | 61.0 |
| Auto, goal 62 | 10,413 and 10,392 | 62.3 and 62.2 |

## Files
- `README.md` - project overview and progress.
- `LICENSE` - Apache 2.0 license.
- `Layer\Cargo.toml` - layer settings, `ash` library, build modes.
- `Layer\src\lib.rs` - front door the Vulkan loader calls.
- `Layer\Loader\LinkTypes.rs` - loader structs `ash` does not have.
- `Layer\Loader\NextTable.rs` - remembers the next one in the chain.
- `Layer\Loader\Instance.rs` - passes instance create and destroy, logs load.
- `Layer\Loader\Device.rs` - passes device create and destroy, frees our objects.
- `Layer\Loader\ProcAddr.rs` - answers function lookups.
- `Layer\Auto\ReadSettings.rs` - reads the mode and FPS goal.
- `Layer\Auto\PickScale.rs` - picks the drawing scale from FPS.
- `Layer\Auto\GpuTimer.rs` - logs GPU busy time per frame (measure only).
- `Layer\Scale\ShrinkArea.rs` - shrinks a full-window viewport by the current scale.
- `Layer\Scale\ApplyShrink.rs` - applies the shrink inside scene passes.
- `Layer\Upscale\AllowCopy.rs` - adds copy permission to scene color images.
- `Layer\Upscale\SpareImage.rs` - makes and frees the spare images.
- `Layer\Upscale\StretchScene.rs` - stretches the scene after its last pass.
- `Layer\Spy\DrawArea.rs` - logs viewport sizes.
- `Layer\Spy\DrawCount.rs` - logs how much each render pass draws.
- `Layer\Spy\DrawStart.rs` - logs which render pass call the game uses.
- `Layer\Spy\FrameOrder.rs` - logs the step order of two frames.
- `Layer\Spy\FrameTeam.rs` - logs framebuffers and shares them with other files.
- `Layer\Spy\ImageInfo.rs` - logs and remembers images.
- `Layer\Spy\SceneColor.rs` - logs and finds the scene color image.
- `Layer\Spy\ScenePass.rs` - tracks when drawing is inside a scene pass.
- `Layer\Spy\SwapchainSize.rs` - remembers the window size.
- `Layer\Spy\ViewInfo.rs` - remembers each image view.
- `Layer\Logging\Log.rs` - writes messages to the log file.
- `Layer\Manifest\Aperture.json` - layer ID card, points to the debug DLL.
- `Layer\Build\Debug.bat` - fast build without debug info.
- `Layer\Build\Release.bat` - Clippy check, then optimized build.

## Observed problems
- No minimum size yet: the scale can fall to 1% and the picture turns blocky.
- Above the goal at 100% scale, nothing holds FPS down.
- FPS still drifts when the scene changes quickly.
- The stretched picture is a bit blurrier.
- Scene detection and the stretch point are written for GravityMark only.
- In the benchmark, GPU busy time almost equals frame time (GPU is the limit).
- Solved: `Aperture.JSON` was ignored; the name must end in lowercase `.json`.
- Note: admin terminals ignore the layer environment variables.

## Working paths
- Project: `D:\Projects\Aperture`
- Log: `D:\Projects\Aperture\Logs\Aperture.log`
- Rustup: `D:\Rust\Rustup`
- Cargo: `D:\Rust\Cargo`
- Vulkan SDK: `D:\VulkanSDK`
- GravityMark: `C:\Program Files\GravityMark`

Run the benchmark with Aperture (normal PowerShell):

```powershell
$env:VK_ADD_LAYER_PATH="D:\Projects\Aperture\Layer\Manifest"
$env:VK_INSTANCE_LAYERS="VK_LAYER_APERTURE"
$env:APERTURE_MODE="stretch"; $env:APERTURE_FPS="62"
Set-Location "C:\Program Files\GravityMark"
.\run_windowed_vk.bat -asteroids 50000 -width 1920 -height 1080 -fulldesktop 1 -vsync 0
```

## Built
- Pass-through Vulkan layer with load log
- Spies that find GravityMark's scene passes and images
- Scene-only shrink, menus and text stay full size
- Stretch back to the window
- Auto size from an FPS goal, stretch and native modes
- GPU busy time measurement

## Left
- Improve FPS locking (use GPU time, hold FPS at the goal)
- Test native mode
- Add limits (for example, a lowest resolution and a lowest FPS)
- Remove spy logging that is no longer needed
- Test exclusive fullscreen
- Support other games
- Shadow quality setting (idea)
- C# UI
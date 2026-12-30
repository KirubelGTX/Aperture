> README.md - Project Aperture overview:
> goal, stack, files, problems, progress.

# Project Aperture

**Dynamic resolution for Vulkan games on Windows.**

Project Aperture is planned software that attaches to a game's Vulkan
rendering pipeline through a Vulkan layer and applies dynamic resolution.
The layer spies on GravityMark and runs a fixed 75% viewport test.
It does not stretch the picture back or change resolution automatically yet.

| Item | Detail |
|---|---|
| Status | Fixed 75% shrink test works |
| Platform | Windows |
| Graphics API | Vulkan (DirectX may be ported later) |
| UI | C# (.NET SDK 8.0.428) |
| Background | Rust 1.101.0 (`x86_64-pc-windows-msvc`) |
| Backup | C++, only if Rust can't call a Windows API |
| Build tools | Visual Studio Build Tools 2026 |
| Vulkan SDK | 1.4.370 |
| Test app | GravityMark (Vulkan, windowed) |
| Test GPU | Intel Iris Xe Graphics |
| Benchmark | 200,000 asteroids, 1600x900: 4,019 (24.1 FPS) off, 4,200 (25.1 FPS) on |

## Files
- `README.md` - project overview and progress.
- `LICENSE` - Apache 2.0 license.
- `Layer\Cargo.toml` - layer settings, `ash` library, build modes.
- `Layer\src\lib.rs` - front door the Vulkan loader calls.
- `Layer\Loader\LinkTypes.rs` - loader structs `ash` does not have.
- `Layer\Loader\NextTable.rs` - remembers the next one in the chain.
- `Layer\Loader\Instance.rs` - passes instance create and destroy, logs load.
- `Layer\Loader\Device.rs` - passes device create and destroy.
- `Layer\Loader\ProcAddr.rs` - answers function lookups.
- `Layer\Spy\DrawArea.rs` - logs viewport sizes and applies the shrink.
- `Layer\Spy\DrawStart.rs` - logs which render pass call the game uses.
- `Layer\Spy\ViewInfo.rs` - remembers each image view format.
- `Layer\Spy\FrameTeam.rs` - logs each different framebuffer once.
- `Layer\Scale\ShrinkArea.rs` - shrinks full-window viewports to 75%.
- `Layer\Logging\Log.rs` - writes messages to the log file.
- `Layer\Spy\ImageInfo.rs` - logs images the game can draw into.
- `Layer\Spy\SwapchainSize.rs` - logs the window (swapchain) size.
- `Layer\Manifest\Aperture.json` - layer ID card, points to the debug DLL.
- `Layer\Build\Debug.bat` - fast build without debug info.
- `Layer\Build\Release.bat` - Clippy check, then optimized build.

## Observed problems
- Solved: `Aperture.JSON` was ignored; the name must end in lowercase `.json`.
- Note: admin terminals ignore the layer environment variables.
- Note: GravityMark Demo allows dragging; `run_windowed_vk.bat` runs Benchmark.

- Problem: the 75% test also shrinks the final screen, leaving black space.
- Note: benchmark gain is small (one run each); the cause is not proven.
- Note: GravityMark uses `vkCmdBeginRenderPass` and sets the viewport live.
- Note: scene pass is likely 4 colors + `D32_SFLOAT` at 1600x900 (not proven).

## Working paths
- Project: `D:\Projects\Aperture`
- Log: `D:\Projects\Aperture\Logs\Aperture.log`
- Rustup: `D:\Rust\Rustup`
- Cargo: `D:\Rust\Cargo`
- Vulkan SDK: `D:\VulkanSDK`
- GravityMark menu: `C:\Program Files\GravityMark\run_browser.bat`

Run with Aperture (normal PowerShell):

```powershell
$env:VK_ADD_LAYER_PATH="D:\Projects\Aperture\Layer\Manifest"
$env:VK_INSTANCE_LAYERS="VK_LAYER_APERTURE"
Set-Location "C:\Program Files\GravityMark"
.\run_browser.bat
```

## Built
- Project folder, Rust toolchain on D:, Vulkan SDK
- GravityMark baseline
- Debug and release build scripts
- Pass-through Vulkan layer with load log
- GravityMark Demo test with the layer: passed
- Swapchain size spy: GravityMark test passed (1600x900)
- Image, view, framebuffer, render pass and viewport spies: tested
- Fixed 75% viewport shrink: tested, no crash or visible glitches
- Benchmark comparison with the layer off and on

## Left
- Retest the benchmark with 50,000 asteroids
- Shrink only the scene pass (match the scissor if needed)
- Stretch the scene back to the window
- Automatic resolution based on FPS
- Borderless and fullscreen tests
- C# UI
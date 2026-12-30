> README.md - Project Aperture overview:
> goal, stack, files, problems, progress.

# Project Aperture

**Dynamic resolution for Vulkan games on Windows.**

Project Aperture is planned software that attaches to a game's Vulkan
rendering pipeline through a Vulkan layer and applies dynamic resolution.
The layer now loads in GravityMark and passes calls through.
It does not change resolution yet.

| Item | Detail |
|---|---|
| Status | Pass-through layer works |
| Platform | Windows |
| Graphics API | Vulkan (DirectX may be ported later) |
| UI | C# (.NET SDK 8.0.428) |
| Background | Rust 1.101.0 (`x86_64-pc-windows-msvc`) |
| Backup | C++, only if Rust can't call a Windows API |
| Build tools | Visual Studio Build Tools 2026 |
| Vulkan SDK | 1.4.370 |
| Test app | GravityMark (Vulkan, windowed) |
| Test GPU | Intel Iris Xe Graphics |
| Baseline | 14-39 FPS (asteroid count not recorded) |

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
- `Layer\Logging\Log.rs` - writes messages to the log file.
- `Layer\Manifest\Aperture.json` - layer ID card, points to the debug DLL.
- `Layer\Build\Debug.bat` - fast build without debug info.
- `Layer\Build\Release.bat` - Clippy check, then optimized build.

## Observed problems
- Solved: `Aperture.JSON` was ignored; the name must end in lowercase `.json`.
- Note: admin terminals ignore the layer environment variables.
- Note: GravityMark Demo allows dragging; `run_windowed_vk.bat` runs Benchmark.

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
& "C:\Program Files\GravityMark\run_browser.bat"
```

## Built
- Project folder, Rust toolchain on D:, Vulkan SDK
- GravityMark baseline
- Debug and release build scripts
- Pass-through Vulkan layer with load log
- GravityMark Demo test with the layer: passed

## Left
- Dynamic resolution
- UI
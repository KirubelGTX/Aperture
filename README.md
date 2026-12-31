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
| UI | C# WinUI 3 (.NET SDK 10.0.405, Windows App SDK 2.7.2), window with a game list |
| Background | Rust 1.101.0 (`x86_64-pc-windows-msvc`) |
| Backup | C++, only if Rust can't call a Windows API |
| Build tools | Visual Studio Build Tools 2026 |
| Vulkan SDK | 1.4.370 |
| Test app | GravityMark (Vulkan, windowed and borderless) |
| Test GPU | Intel Iris Xe Graphics |

## Settings
- `APERTURE_MODE`: `stretch` (default) fills the window; `native` does not stretch.
- `APERTURE_FPS`: FPS goal, default 62.
- `APERTURE_WAIT`: `on` delays fast frames to hold the goal; default off.
- `APERTURE_GLIDE`: `on` slides between sizes (native mode only); default off.
- `APERTURE_MIN_HEIGHT`: lowest drawing height, for example `540`; default no limit.

## Benchmarks (1920x1080, 50,000 asteroids, borderless, one run each)

| Setup | Score | FPS |
|---|---|---|
| Layer off | 8,193 | 49.0 |
| Fixed 720p, stretched | 9,305 | 55.7 |
| Fixed 720p, no stretch | 10,188 | 61.0 |
| Auto, goal 62 | 10,413 and 10,392 | 62.3 and 62.2 |
| Auto with GPU time | 10,361 | 62.0 |
| Auto with GPU time, wait mode | 10,063 | 60.2 |
| Native mode, wait mode | 10,174 | 60.9 |

## Files
- `README.md` - project overview and progress.
- `Debug.bat` - debug build of the layer and the window app.
- `Release.bat` - checked release build of the layer and the window app.
- `LICENSE` - Apache 2.0 license.
- `Layer\Cargo.toml` - layer settings, `ash` library, build modes.
- `Layer\src\lib.rs` - front door the Vulkan loader calls.
- `Layer\Loader\LinkTypes.rs` - loader structs `ash` does not have.
- `Layer\Loader\NextTable.rs` - remembers the next one in the chain.
- `Layer\Loader\Instance.rs` - passes instance create and destroy, logs load.
- `Layer\Loader\Device.rs` - passes device create and destroy, frees our objects.
- `Layer\Loader\ProcAddr.rs` - answers function lookups.
- `Layer\Auto\GlideScale.rs` - glide mode: slides the drawing size to each new scale.
- `Layer\Auto\ReadSettings.rs` - reads the mode, FPS goal, wait, glide and height limit.
- `Layer\Auto\PickScale.rs` - picks the drawing scale from GPU time, or FPS if there is none.
- `Layer\Auto\GpuTimer.rs` - measures and logs GPU busy time per frame.
- `Layer\Auto\HoldFps.rs` - wait mode: holds fast frames to the FPS goal.
- `Layer\Scale\ShrinkArea.rs` - shrinks a full-window viewport; centers it in native mode.
- `Layer\Scale\ApplyShrink.rs` - applies the shrink inside scene passes.
- `Layer\Upscale\AllowCopy.rs` - adds copy permission to scene color images.
- `Layer\Upscale\SpareImage.rs` - makes and frees the spare images.
- `Layer\Upscale\StretchScene.rs` - stretches the scene after its last pass.
- `Layer\Spy\FrameTeam.rs` - shares framebuffers with the scene trackers.
- `Layer\Spy\ImageInfo.rs` - adds copy rights and remembers images.
- `Layer\Spy\SceneColor.rs` - remembers images and views, finds the scene color.
- `Layer\Spy\ScenePass.rs` - tracks when drawing is inside a scene pass.
- `Layer\Spy\SwapchainSize.rs` - remembers the window size.
- `Layer\Spy\ViewInfo.rs` - remembers each image view.
- `Layer\Logging\Log.rs` - writes messages to the log file.
- `Layer\Manifest\Debug\Aperture.json` - layer ID card for the debug DLL.
- `Layer\Manifest\Release\Aperture.json` - layer ID card for the release DLL.
- `Layer\Build\Debug.bat` - fast build without debug info.
- `Layer\Build\Release.bat` - Clippy check, then optimized build.
- `UI\Aperture.csproj` - build settings of the window app.
- `UI\app.manifest` - runs the app as admin.
- `UI\Start\App.xaml` - app-wide styles.
- `UI\Start\App.xaml.cs` - starts the app.
- `UI\Window\MainWindow.xaml` - main window layout.
- `UI\Window\MainWindow.xaml.cs` - main window code.
- `UI\Window\SettingsDialog.xaml` - per-game settings popup layout.
- `UI\Window\SettingsDialog.xaml.cs` - fills the popup and reads the choices back.
- `UI\Setup\RegisterLayer.cs` - registers the debug or release layer on app start.
- `UI\Games\AddGame.cs` - picks a game `.exe` or `.bat`.
- `UI\Games\PlayGame.cs` - starts a game with Aperture on.
- `UI\Games\GameStore.cs` - saves and loads the game list.
- `UI\Games\Game.cs` - one game and its settings.
- `UI\Build\Debug.bat` - debug build of the window app.
- `UI\Build\Release.bat` - strict release build of the window app.

## Observed problems
- Without `APERTURE_MIN_HEIGHT`, the scale can fall to 1% and turn blocky.
- With a height limit, FPS can drop under the goal in heavy scenes.
- With wait mode off, FPS can run above the goal at 100% scale.
- At very low scale the GPU can stay over 16.1 ms, so shrinking does not help there.
- FPS still drifts when the scene changes quickly.
- The stretched picture is a bit blurrier.
- Scene detection and the stretch point are written for GravityMark only.
- In the benchmark, GPU busy time almost equals frame time (GPU is the limit).
- Solved: `Aperture.JSON` was ignored; the name must end in lowercase `.json`.
- C: drive is almost full; .NET 10 and NuGet packages are on D:.
- Note: admin apps ignore layer path variables, so the layer is registered in the registry; `VK_INSTANCE_LAYERS` still works as admin.

## Working paths
- Project: `D:\Projects\Aperture`
- Log: `D:\Projects\Aperture\Logs\Aperture.log`
- .NET 10: `D:\DotNet`
- NuGet packages: `D:\NuGet\Packages`
- Game list: `%AppData%\Aperture\Games.json`
- Rustup: `D:\Rust\Rustup`
- Cargo: `D:\Rust\Cargo`
- Vulkan SDK: `D:\VulkanSDK`
- GravityMark: `C:\Program Files\GravityMark`

Run the benchmark with Aperture (normal PowerShell):

```powershell
$env:VK_ADD_LAYER_PATH="D:\Projects\Aperture\Layer\Manifest\Debug"
$env:VK_INSTANCE_LAYERS="VK_LAYER_APERTURE"
$env:APERTURE_MODE="stretch"; $env:APERTURE_FPS="62"
$env:APERTURE_WAIT="on"   # or "off"
$env:APERTURE_GLIDE="on"  # native mode only
$env:APERTURE_MIN_HEIGHT="540"
Set-Location "C:\Program Files\GravityMark"
.\run_windowed_vk.bat -asteroids 50000 -width 1920 -height 1080 -fulldesktop 1 -vsync 0
```

## Built
- Pass-through Vulkan layer with load log
- Spies that find GravityMark's scene passes and images
- Scene-only shrink, menus and text stay full size
- Stretch back to the window
- Auto size from an FPS goal, stretch and native modes
- GPU busy time measurement, used to pick the size
- Wait mode that holds FPS at the goal
- Native mode picture pinned to the center
- Optional glide between sizes (native mode)
- Optional lowest-resolution limit
- App registers the layer with Vulkan on start
- App window (runs as admin) that adds games and remembers them
- Play button on each game that starts it with Aperture (tested with a GravityMark `.bat`)
- Erase icon on each game that asks first, then removes it from the list
- Per-game options (mode, FPS goal, wait, glide, height limit), editable any time
- Removed spy logging that is no longer needed
- Light Windows 11 style UI with game cards
- Debug and release build scripts; each app build uses its matching layer

## Left
- Improve FPS locking in slow scenes
- Test exclusive fullscreen
- Support other games
- Shadow quality setting (idea)
- Final: make the setup file
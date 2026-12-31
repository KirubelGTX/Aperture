:: Release.bat - runs Clippy checks first, then builds
:: the optimized Aperture layer only if checks pass.
cargo clippy --release --manifest-path "%~dp0..\Cargo.toml"
if errorlevel 1 goto End
cargo build --release --manifest-path "%~dp0..\Cargo.toml"
:End
set "Result=%errorlevel%"
pause
exit /b %Result%

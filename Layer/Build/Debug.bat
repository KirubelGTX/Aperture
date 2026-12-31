:: Debug.bat - fast everyday build of the Aperture layer,
:: with no debug info.
cargo build --manifest-path "%~dp0..\Cargo.toml"
set "Result=%errorlevel%"
pause
exit /b %Result%

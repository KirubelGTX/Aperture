@echo off
REM Debug.bat - debug build of the layer, then the window app.
call "%~dp0Layer\Build\Debug.bat"
if errorlevel 1 exit /b 1
call "%~dp0UI\Build\Debug.bat"

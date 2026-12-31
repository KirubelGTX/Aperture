@echo off
REM Release.bat - release build of the layer, then the window app.
call "%~dp0Layer\Build\Release.bat"
if errorlevel 1 exit /b 1
call "%~dp0UI\Build\Release.bat"

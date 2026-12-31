@echo off
REM Debug.bat - builds the Aperture window app (debug).
dotnet build "%~dp0..\Aperture.csproj" -c Debug -p:Platform=x64
set "Result=%errorlevel%"
pause
exit /b %Result%

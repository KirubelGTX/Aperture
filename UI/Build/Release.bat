@echo off
REM Release.bat - builds the window app (release) with strict
REM code checks; any warning stops the build.
dotnet build "%~dp0..\Aperture.csproj" -c Release -p:Platform=x64 --no-incremental -p:AnalysisLevel=latest-recommended -p:TreatWarningsAsErrors=true
set "Result=%errorlevel%"
pause
exit /b %Result%

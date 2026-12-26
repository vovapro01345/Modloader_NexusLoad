@echo off
setlocal EnableExtensions DisableDelayedExpansion

if "%~1"=="" goto usage

for %%I in ("%~1") do set "GAME=%%~fI"
set "ROOT=%~dp0"

if not exist "%GAME%\\mre-run.exe" goto missing_runner
if not exist "%GAME%\\versions" goto missing_versions

cd /d "%ROOT%"
if errorlevel 1 goto bad_root

where cargo >nul 2>nul
if errorlevel 1 goto no_cargo

echo [NexusLoad] Building loader and example plugin...
cargo build --release --workspace
if errorlevel 1 goto build_failed

if not exist "target\\release\\nexusload.dll" goto missing_loader
if not exist "target\\release\\example_mod.dll" goto missing_example

set "V="
for /d %%D in ("%GAME%\\versions\\*") do call :check_version "%%~fD"
if not defined V goto no_version

set "NEXUS=nexus-%V%"
echo [NexusLoad] Installing for MRE %V%...

if not exist "%GAME%\\libraries" mkdir "%GAME%\\libraries"
if errorlevel 1 goto install_failed
if not exist "%GAME%\\mods" mkdir "%GAME%\\mods"
if errorlevel 1 goto install_failed
if not exist "%GAME%\\versions\\%NEXUS%" mkdir "%GAME%\\versions\\%NEXUS%"
if errorlevel 1 goto install_failed

copy /y "target\\release\\nexusload.dll" "%GAME%\\libraries\\nexusload.dll" >nul
if errorlevel 1 goto install_failed
copy /y "target\\release\\example_mod.dll" "%GAME%\\mods\\example_mod.dll" >nul
if errorlevel 1 goto install_failed

> "%GAME%\\versions\\%NEXUS%\\%NEXUS%.json" echo {
>>"%GAME%\\versions\\%NEXUS%\\%NEXUS%.json" echo   "id": "%NEXUS%",
>>"%GAME%\\versions\\%NEXUS%\\%NEXUS%.json" echo   "inheritsFrom": "%V%",
>>"%GAME%\\versions\\%NEXUS%\\%NEXUS%.json" echo   "loader": "libraries/nexusload.dll"
>>"%GAME%\\versions\\%NEXUS%\\%NEXUS%.json" echo }

> "%GAME%\\start-nexus.bat" echo @echo off
>>"%GAME%\\start-nexus.bat" echo cd /d "%%~dp0"
>>"%GAME%\\start-nexus.bat" echo "%%~dp0mre-run.exe" "%NEXUS%"

echo.
echo [NexusLoad] Installation complete.
echo Launch: "%GAME%\\start-nexus.bat"
echo The main menu should show the MODS button.
exit /b 0

:check_version
for %%V in ("%~1") do if exist "%~1\\%%~nxV.mcr" set "V=%%~nxV"
exit /b 0

:usage
echo Usage: install.bat "C:\path\to\dist\MinecraftRust"
exit /b 1

:missing_runner
echo [NexusLoad] ERROR: mre-run.exe was not found in the target directory.
exit /b 1

:missing_versions
echo [NexusLoad] ERROR: versions directory was not found.
exit /b 1

:bad_root
echo [NexusLoad] ERROR: could not enter the NexusLoad directory.
exit /b 1

:no_cargo
echo [NexusLoad] ERROR: Cargo was not found. Install Rust from https://rustup.rs/
exit /b 1

:build_failed
echo [NexusLoad] ERROR: Cargo build failed.
exit /b 1

:missing_loader
echo [NexusLoad] ERROR: target\release\nexusload.dll was not produced.
exit /b 1

:missing_example
echo [NexusLoad] ERROR: target\release\example_mod.dll was not produced.
exit /b 1

:no_version
echo [NexusLoad] ERROR: no version folder with a matching .mcr package was found.
exit /b 1

:install_failed
echo [NexusLoad] ERROR: failed to copy or create installation files.
exit /b 1

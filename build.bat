@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0" || exit /b 1
cargo build --release --workspace
if errorlevel 1 exit /b 1
echo [NexusLoad] DLL созданы:
echo   target\release\nexusload.dll
echo   target\release\example_mod.dll

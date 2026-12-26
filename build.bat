@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0" || exit /b 1
echo [NexusLoad] Сборка workspace...
cargo build --release --workspace
if errorlevel 1 exit /b 1
echo.
echo [NexusLoad] Сборка завершена:
echo   target\release\nexusload.dll
echo   target\release\example_mod.dll

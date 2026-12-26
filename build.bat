@echo off
chcp 65001 >nul
cd /d "%~dp0"
cargo build --release || exit /b 1
set "GAME=..\dist\MinecraftRust"
if not exist "%GAME%" (echo Сначала запустите build.bat игры & exit /b 1)
copy /y target\release\nexusload.dll "%GAME%\libraries\" || exit /b 1
copy /y target\release\example_mod.dll "%GAME%\mods\" || exit /b 1

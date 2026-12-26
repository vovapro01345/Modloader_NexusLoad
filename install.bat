@echo off
setlocal
chcp 65001 >nul

if "%~1"=="" (
    echo Usage:
    echo   install.bat "C:\path\to\dist\MinecraftRust"
    exit /b 1
)

set "GAME=%~f1"
set "ROOT=%~dp0"

if not exist "%GAME%\mre-run.exe" (
    echo [NexusLoad] mre-run.exe not found: "%GAME%"
    echo Build or install Minecraft Rust Edition 0.13 first.
    exit /b 1
)
if not exist "%GAME%\versions\" (
    echo [NexusLoad] versions directory not found: "%GAME%"
    exit /b 1
)

cd /d "%ROOT%" || exit /b 1
echo [NexusLoad] Building loader and example plugin...
cargo build --release --workspace
if errorlevel 1 exit /b 1

if not exist "target\release\nexusload.dll" (
    echo [NexusLoad] target\release\nexusload.dll not found.
    exit /b 1
)
if not exist "target\release\example_mod.dll" (
    echo [NexusLoad] target\release\example_mod.dll not found.
    exit /b 1
)

set "V="
for /d %%i in ("%GAME%\versions\*") do (
    if exist "%%i\%%~nxi.mcr" set "V=%%~nxi"
)
if "%V%"=="" (
    echo [NexusLoad] No version folder containing an equally named .mcr package.
    exit /b 1
)

echo [NexusLoad] Installing for MRE %V%...
if not exist "%GAME%\libraries" mkdir "%GAME%\libraries"
if not exist "%GAME%\mods" mkdir "%GAME%\mods"
if not exist "%GAME%\versions\nexus-%V%" mkdir "%GAME%\versions\nexus-%V%"

copy /y "target\release\nexusload.dll" "%GAME%\libraries\nexusload.dll" >nul
if errorlevel 1 exit /b 1
copy /y "target\release\example_mod.dll" "%GAME%\mods\example_mod.dll" >nul
if errorlevel 1 exit /b 1

> "%GAME%\versions\nexus-%V%\nexus-%V%.json" echo {
>>"%GAME%\versions\nexus-%V%\nexus-%V%.json" echo   "id": "nexus-%V%",
>>"%GAME%\versions\nexus-%V%\nexus-%V%.json" echo   "inheritsFrom": "%V%",
>>"%GAME%\versions\nexus-%V%\nexus-%V%.json" echo   "loader": "libraries/nexusload.dll"
>>"%GAME%\versions\nexus-%V%\nexus-%V%.json" echo }

> "%GAME%\start-nexus.bat" echo @echo off
>>"%GAME%\start-nexus.bat" echo cd /d "%%~dp0"
>>"%GAME%\start-nexus.bat" echo "%%~dp0mre-run.exe" "nexus-%V%"

echo.
echo [NexusLoad] Installation complete.
echo Launch: "%GAME%\start-nexus.bat"
echo The main menu should show the MODS button.
exit /b 0

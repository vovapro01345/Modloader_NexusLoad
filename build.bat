@echo off
setlocal EnableExtensions

cd /d "%~dp0"
if errorlevel 1 (
    echo [NexusLoad] ERROR: cannot enter the project directory.
    exit /b 1
)

where cargo >nul 2>nul
if errorlevel 1 (
    echo [NexusLoad] ERROR: Cargo was not found. Install Rust from https://rustup.rs/
    exit /b 1
)

echo [NexusLoad] Building the workspace in release mode...
cargo build --release --workspace
if errorlevel 1 (
    echo.
    echo [NexusLoad] BUILD FAILED. See the Cargo error above.
    exit /b 1
)

if not exist "target\release\nexusload.dll" (
    echo [NexusLoad] ERROR: target\release\nexusload.dll was not produced.
    exit /b 1
)

if not exist "target\release\example_mod.dll" (
    echo [NexusLoad] ERROR: target\release\example_mod.dll was not produced.
    exit /b 1
)

echo.
echo [NexusLoad] BUILD SUCCEEDED.
echo Loader: target\release\nexusload.dll
echo Example: target\release\example_mod.dll
exit /b 0

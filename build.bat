@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
  echo Rust Cargo not found. Install Rust using rustup and MSVC Build Tools.
  pause
  exit /b 1
)
cargo test
if errorlevel 1 goto failed
cargo build --release
if errorlevel 1 goto failed
if not exist dist mkdir dist
copy /Y "target\release\virtual-desktop-top.exe" "dist\VirtualDesktopTOP.exe" >nul
if errorlevel 1 goto failed
echo.
echo Build completed: dist\VirtualDesktopTOP.exe
pause
exit /b 0
:failed
echo.
echo Build or tests failed. Please copy the full error output.
pause
exit /b 1

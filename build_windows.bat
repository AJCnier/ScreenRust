@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 (
  echo ERROR: Please install Rust from https://rustup.rs/
  pause
  exit /b 1
)
echo === ScreenRust017: Windows MSVC build ===
cargo fmt --all
if errorlevel 1 (
  echo Rust formatting failed
  pause
  exit /b 1
)
cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 (
  echo BUILD FAILED - See errors above
  pause
  exit /b 1
)
echo BUILD SUCCEEDED
echo EXE: %CD%\target\x86_64-pc-windows-msvc\release\screenrust.exe
pause

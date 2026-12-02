@echo off
setlocal
cd /d "%~dp0"
set "PROGRAM=target\x86_64-pc-windows-msvc\release\screenrust.exe"
if not exist "%PROGRAM%" (
  echo ERROR: Please run build_windows.bat first.
  pause
  exit /b 1
)
start "" "%PROGRAM%"

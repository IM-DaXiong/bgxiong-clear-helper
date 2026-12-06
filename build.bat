@echo off
setlocal EnableExtensions

title bgxiong-clear-helper build

cd /d "%~dp0"

echo ========================================
echo   bgxiong-clear-helper - Release Build
echo ========================================
echo.

where cargo >nul 2>&1
if errorlevel 1 (
    echo [ERROR] cargo not found. Install Rust from https://rustup.rs/
    echo.
    pause
    exit /b 1
)

echo [1/3] Building release...
echo.
cargo build --release
if errorlevel 1 (
    echo.
    echo [ERROR] Build failed. See errors above.
    echo.
    pause
    exit /b 1
)

set "SRC=target\release\bgxiong-clear-helper.exe"
if not exist "%SRC%" (
    echo [ERROR] Output not found: %SRC%
    pause
    exit /b 1
)

echo.
echo [2/3] Copying to dist...

if not exist "dist" mkdir "dist"

set "DST=dist\bgxiong-clear-helper.exe"
copy /Y "%SRC%" "%DST%" >nul
if errorlevel 1 (
    echo [ERROR] Copy failed. Close the running app and try again.
    pause
    exit /b 1
)

echo.
echo [3/3] Done!
echo.
echo   Output: %CD%\%DST%
for %%A in ("%DST%") do echo   Size:   %%~zA bytes
echo.
echo   Run: dist\bgxiong-clear-helper.exe
echo.

set /p OPEN="Open dist folder? (Y/N): "
if /i "%OPEN%"=="Y" explorer "%CD%\dist"

pause
exit /b 0

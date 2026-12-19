@echo off
rem ============================================================
rem Guilin Normal University campus network auto-login tool
rem Build script using the built-in csc.exe (.NET Framework 4.x)
rem Usage: build.bat        release build -^> dist\GuishiNetLogin.exe
rem        build.bat test   test build    -^> dist\GuishiNetLogin-test.exe
rem ============================================================
setlocal
cd /d "%~dp0"

set CSC=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe
if not exist "%CSC%" set CSC=%WINDIR%\Microsoft.NET\Framework\v4.0.30319\csc.exe
if not exist "%CSC%" (
    echo [x] csc.exe not found, .NET Framework 4.x is required
    exit /b 1
)

if not exist "..\guishi.ico" (
    echo [x] missing icon file ..\guishi.ico
    exit /b 1
)

if not exist "..\dist" mkdir "..\dist"

set COMMON=/nologo /target:exe /optimize+ /platform:anycpu /warn:4 /codepage:65001 ^
 /win32icon:..\guishi.ico /win32manifest:app.manifest ^
 /r:System.dll /r:System.Core.dll /r:System.Web.Extensions.dll ^
 /r:System.Drawing.dll /r:System.Windows.Forms.dll

if /i "%~1"=="test" (
    echo [..] building test version ...
    "%CSC%" %COMMON% /define:TESTBUILD /out:"..\dist\GuishiNetLogin-test.exe" Program.cs
    if errorlevel 1 ( echo [x] build failed & exit /b 1 )
    echo [v] created ..\dist\GuishiNetLogin-test.exe
    exit /b 0
)

echo [..] building release version ...
"%CSC%" %COMMON% /out:"..\dist\GuishiNetLogin.exe" Program.cs
if errorlevel 1 ( echo [x] build failed & exit /b 1 )

echo [v] created ..\dist\GuishiNetLogin.exe

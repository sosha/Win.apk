@echo off
rem WinAndroid F-Droid Launcher Standalone Uninstaller Batch Script
rem Terminates active background processes and purges runtime, cache, and installed binaries.

echo === WinAndroid F-Droid Launcher Uninstaller ===
echo Terminating running application and ADB background processes...

taskkill /F /IM win-android-fdroid.exe 2>nul
taskkill /F /IM adb.exe 2>nul
taskkill /F /IM scrcpy.exe 2>nul

set INSTALL_DIR=%LOCALAPPDATA%\WinAndroidFDroid

if exist "%INSTALL_DIR%" (
    echo Removing application binaries, runtime dependencies, and cached data from:
    echo %INSTALL_DIR%
    rmdir /S /Q "%INSTALL_DIR%"
)

if exist "%USERPROFILE%\Desktop\Windows Android F-Droid Launcher.lnk" (
    del "%USERPROFILE%\Desktop\Windows Android F-Droid Launcher.lnk"
)

if exist "%APPDATA%\Microsoft\Windows\Start Menu\Programs\Windows Android F-Droid Launcher" (
    rmdir /S /Q "%APPDATA%\Microsoft\Windows\Start Menu\Programs\Windows Android F-Droid Launcher"
)

echo.
echo Uninstallation completed successfully! All application data has been purged.

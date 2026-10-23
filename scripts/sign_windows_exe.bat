@echo off
rem Windows Authenticode Code Signing Script Helper
rem Usage: sign_windows_exe.bat <path_to_exe> <pfx_certificate_path> <pfx_password>

if "%~1"=="" (
    echo Usage: sign_windows_exe.bat ^<path_to_exe^> ^<pfx_certificate_path^> ^<pfx_password^>
    exit /b 1
)

set EXE_PATH=%~1
set PFX_PATH=%~2
set PFX_PASS=%~3

echo Signing %EXE_PATH% with Authenticode Code Signing Certificate...
signtool sign /f "%PFX_PATH%" /p "%PFX_PASS%" /tr http://timestamp.digicert.com /td sha256 /fd sha256 "%EXE_PATH%"

if %ERRORLEVEL% EQU 0 (
    echo Successfully signed %EXE_PATH%!
) else (
    echo Failed to sign %EXE_PATH%.
)

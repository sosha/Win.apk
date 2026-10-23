!define APP_NAME "Windows Android F-Droid Launcher"
!define COMP_NAME "WinAndroidFDroid Open Source"
!define VERSION "0.1.0"
!define EXE_NAME "win-android-fdroid.exe"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\WinAndroidFDroid"

Name "${APP_NAME}"
OutFile "WinAndroidFDroid-Setup-v${VERSION}.exe"
InstallDir "$LOCALAPPDATA\WinAndroidFDroid"
RequestExecutionLevel user

Page directory
Page instfiles

UninstPage uninstConfirm
UninstPage instfiles

Section "MainSection" SEC01
    SetOutPath "$INSTDIR"
    File "target\release\${EXE_NAME}"
    WriteUninstaller "$INSTDIR\uninstall.exe"

    ; Create Start Menu and Desktop shortcuts
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\uninstall.exe"
    CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}"

    ; Register in Windows Add/Remove Programs
    WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${COMP_NAME}"
SectionEnd

Section "Uninstall"
    ; Stop running background processes if active
    ExecWait 'cmd.exe /c taskkill /f /im ${EXE_NAME} /im adb.exe /im scrcpy.exe 2>NUL'

    ; Delete shortcuts
    Delete "$DESKTOP\${APP_NAME}.lnk"
    RMDir /r "$SMPROGRAMS\${APP_NAME}"

    ; Remove Add/Remove Programs registry entry
    DeleteRegKey HKCU "${UNINST_KEY}"

    ; Delete installed binaries, runtime data, cache and config
    RMDir /r "$INSTDIR\runtime"
    RMDir /r "$INSTDIR\cache"
    RMDir /r "$INSTDIR\downloads"
    Delete "$INSTDIR\${EXE_NAME}"
    Delete "$INSTDIR\uninstall.exe"
    Delete "$INSTDIR\config.json"
    RMDir "$INSTDIR"
SectionEnd

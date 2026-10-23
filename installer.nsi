!define APP_NAME "Windows Android F-Droid Launcher"
!define COMP_NAME "WinAndroidFDroid Open Source"
!define VERSION "0.1.0"
!define EXE_NAME "win-android-fdroid.exe"

Name "${APP_NAME}"
OutFile "WinAndroidFDroid-Setup-v${VERSION}.exe"
InstallDir "$LOCALAPPDATA\WinAndroidFDroid"
RequestExecutionLevel user

Page directory
Page instfiles

Section "MainSection" SEC01
    SetOutPath "$INSTDIR"
    File "target\release\${EXE_NAME}"
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}"
    CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}"
SectionEnd

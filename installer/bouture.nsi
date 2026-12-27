; Installateur de Bouture, sans droits d'administrateur.
Unicode true
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Bouture"

Name "Bouture"
OutFile "..\dist\Bouture-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Bouture"
InstallDirRegKey HKCU "Software\Bouture" "Dossier"
RequestExecutionLevel user
ManifestDPIAware true
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1036 "ProductName" "Bouture"
VIAddVersionKey /LANG=1036 "FileDescription" "Installation de Bouture"
VIAddVersionKey /LANG=1036 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1036 "LegalCopyright" "Licence MIT"

!define MUI_ICON "..\assets\bouture.ico"
!define MUI_UNICON "..\assets\bouture.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "panneau.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "panneau.bmp"
!define MUI_WELCOMEPAGE_TITLE "Bienvenue dans Bouture"
!define MUI_WELCOMEPAGE_TEXT "L'installation prend quelques secondes. Un raccourci sera ajouté sur votre bureau.$\r$\n$\r$\nCliquez sur Installer pour commencer."
!define MUI_FINISHPAGE_TITLE "Bouture est installé"
!define MUI_FINISHPAGE_TEXT "Le raccourci est sur votre bureau."
!define MUI_FINISHPAGE_RUN "$INSTDIR\Bouture.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Ouvrir Bouture"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"

Section
  SetOutPath "$INSTDIR"
  ClearErrors
  File "/oname=Bouture.exe" "..\target\x86_64-pc-windows-gnu\release\bouture.exe"
  IfErrors 0 +3
    MessageBox MB_ICONEXCLAMATION "Fermez Bouture, puis relancez l'installation." /SD IDOK
    Abort
  File "/oname=Licence.txt" "..\LICENSE"
  File "/oname=Licences des polices.txt" "..\assets\fonts\LICENCES.txt"
  WriteUninstaller "$INSTDIR\Désinstaller.exe"
  CreateShortcut "$DESKTOP\Bouture.lnk" "$INSTDIR\Bouture.exe"
  CreateShortcut "$SMPROGRAMS\Bouture.lnk" "$INSTDIR\Bouture.exe"
  WriteRegStr HKCU "Software\Bouture" "Dossier" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "Bouture"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\Bouture.exe"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Désinstaller.exe"'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Bouture.exe"
  Delete "$INSTDIR\Licence.txt"
  Delete "$INSTDIR\Licences des polices.txt"
  Delete "$INSTDIR\Désinstaller.exe"
  RMDir "$INSTDIR"
  Delete "$DESKTOP\Bouture.lnk"
  Delete "$SMPROGRAMS\Bouture.lnk"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegKey HKCU "Software\Bouture"
SectionEnd

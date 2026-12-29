; RivoOffice Modern UI 2 NSIS Installer Script (Windows x64 / ARM64)
; Created by Praneeth Reddy — https://github.com/praneethilluru/RivoOffice

!include "MUI2.nsh"

!ifndef ARCH
  !define ARCH "x64"
!endif
!ifndef TARGET
  !define TARGET "x86_64-pc-windows-msvc"
!endif
!ifndef VERSION
  !define VERSION "0.8.18"
!endif

!define APPNAME "RivoOffice"
!define COMPANY "Praneeth Reddy"
!define EXE "rivooffice.exe"
!define MCP_EXE "rivooffice-mcp.exe"
!define URL_INFO "https://github.com/praneethilluru/RivoOffice"

Name "${APPNAME} ${VERSION}"
OutFile "..\..\target\dist\RivoOffice-Setup-${ARCH}.exe"
InstallDir "$PROGRAMFILES64\${APPNAME}"
InstallDirRegKey HKLM "Software\${APPNAME}" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
Unicode True

; Modern UI 2 branding & icons
!define MUI_ICON "..\..\build\icon.ico"
!define MUI_UNICON "..\..\build\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Welcome to ${APPNAME} ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Setup will install ${APPNAME} (${ARCH}), a fast GPU-accelerated office suite with universal legacy-format compatibility and zero cloud uploads.$\r$\n$\r$\nClick Next to continue."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APPNAME}"

; Installer wizard pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "RivoOffice Core"
  SetOutPath "$INSTDIR"
  File "..\..\target\${TARGET}\release\${EXE}"
  File "..\..\target\${TARGET}\release\${MCP_EXE}"
  File "..\..\build\icon.ico"
  File "..\..\LICENSE"
  File "..\..\NOTICE"
  File "..\..\README.md"
  File "..\..\CODE_OF_CONDUCT.md"

  ; Remember install path for upgrades
  WriteRegStr HKLM "Software\${APPNAME}" "InstallDir" "$INSTDIR"

  ; Start Menu & Desktop shortcuts
  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\icon.ico"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\Uninstall ${APPNAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\icon.ico"
  CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\icon.ico"

  ; Register file associations (modern + legacy + ODF + CSV/TSV + RTF + VSDX + PDF)
  !macro AssocExt EXT PROGID DESC
    WriteRegStr HKCR "${EXT}" "" "${PROGID}"
    WriteRegStr HKCR "${PROGID}" "" "${DESC}"
    WriteRegStr HKCR "${PROGID}\DefaultIcon" "" "$INSTDIR\icon.ico,0"
    WriteRegStr HKCR "${PROGID}\shell\open\command" "" '"$INSTDIR\${EXE}" "%1"'
  !macroend

  !insertmacro AssocExt ".docx" "RivoOffice.Document" "RivoOffice Word Document"
  !insertmacro AssocExt ".doc"  "RivoOffice.LegacyDocument" "RivoOffice Legacy Word Document"
  !insertmacro AssocExt ".rtf"  "RivoOffice.RTF" "RivoOffice Rich Text Document"
  !insertmacro AssocExt ".odt"  "RivoOffice.ODT" "RivoOffice OpenDocument Text"
  !insertmacro AssocExt ".xlsx" "RivoOffice.Spreadsheet" "RivoOffice Excel Workbook"
  !insertmacro AssocExt ".xls"  "RivoOffice.LegacySpreadsheet" "RivoOffice Legacy Excel Workbook"
  !insertmacro AssocExt ".ods"  "RivoOffice.ODS" "RivoOffice OpenDocument Spreadsheet"
  !insertmacro AssocExt ".csv"  "RivoOffice.CSV" "RivoOffice CSV Spreadsheet"
  !insertmacro AssocExt ".tsv"  "RivoOffice.TSV" "RivoOffice TSV Spreadsheet"
  !insertmacro AssocExt ".pptx" "RivoOffice.Presentation" "RivoOffice PowerPoint Presentation"
  !insertmacro AssocExt ".ppt"  "RivoOffice.LegacyPresentation" "RivoOffice Legacy PowerPoint Presentation"
  !insertmacro AssocExt ".odp"  "RivoOffice.ODP" "RivoOffice OpenDocument Presentation"
  !insertmacro AssocExt ".vsdx" "RivoOffice.Diagram" "RivoOffice Diagram"
  !insertmacro AssocExt ".pdf"  "RivoOffice.PDF" "RivoOffice PDF Document"

  ; Add/Remove Programs metadata
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayName" "${APPNAME}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "Publisher" "${COMPANY}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "URLInfoAbout" "${URL_INFO}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\${MCP_EXE}"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\CODE_OF_CONDUCT.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk"
  Delete "$SMPROGRAMS\${APPNAME}\Uninstall ${APPNAME}.lnk"
  RMDir "$SMPROGRAMS\${APPNAME}"
  Delete "$DESKTOP\${APPNAME}.lnk"

  !macro UnassocProgId PROGID
    DeleteRegKey HKCR "${PROGID}"
  !macroend
  !insertmacro UnassocProgId "RivoOffice.Document"
  !insertmacro UnassocProgId "RivoOffice.LegacyDocument"
  !insertmacro UnassocProgId "RivoOffice.RTF"
  !insertmacro UnassocProgId "RivoOffice.ODT"
  !insertmacro UnassocProgId "RivoOffice.Spreadsheet"
  !insertmacro UnassocProgId "RivoOffice.LegacySpreadsheet"
  !insertmacro UnassocProgId "RivoOffice.ODS"
  !insertmacro UnassocProgId "RivoOffice.CSV"
  !insertmacro UnassocProgId "RivoOffice.TSV"
  !insertmacro UnassocProgId "RivoOffice.Presentation"
  !insertmacro UnassocProgId "RivoOffice.LegacyPresentation"
  !insertmacro UnassocProgId "RivoOffice.ODP"
  !insertmacro UnassocProgId "RivoOffice.Diagram"
  !insertmacro UnassocProgId "RivoOffice.PDF"

  DeleteRegKey HKLM "Software\${APPNAME}"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}"
SectionEnd

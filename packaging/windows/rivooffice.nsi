; RivoOffice NSIS Installer Script (Windows x64 / ARM64)
; Created by Praneeth Reddy — https://github.com/praneethilluru/RivoOffice

!ifndef ARCH
  !define ARCH "x64"
!endif
!ifndef TARGET
  !define TARGET "x86_64-pc-windows-msvc"
!endif

!define APPNAME "RivoOffice"
!define COMPANY "Praneeth Reddy"
!define VERSION "0.8.13"
!define EXE "rivooffice.exe"
!define MCP_EXE "rivooffice-mcp.exe"

Name "${APPNAME} ${VERSION}"
OutFile "..\..\target\dist\RivoOffice-Setup-${ARCH}.exe"
InstallDir "$PROGRAMFILES64\${APPNAME}"
RequestExecutionLevel admin
Icon "..\..\build\icon.ico"
UninstallIcon "..\..\build\icon.ico"

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "RivoOffice Core"
  SetOutPath "$INSTDIR"
  File "..\..\target\${TARGET}\release\${EXE}"
  File "..\..\target\${TARGET}\release\${MCP_EXE}"
  File "..\..\build\icon.ico"
  File "..\..\LICENSE"
  File "..\..\NOTICE"
  File "..\..\README.md"

  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\icon.ico"
  CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\icon.ico"

  ; Register file associations (modern + legacy + ODF + CSV/TSV + RTF + PDF)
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
  !insertmacro AssocExt ".pdf"  "RivoOffice.PDF" "RivoOffice PDF Document"

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayName" "${APPNAME}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "Publisher" "${COMPANY}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "UninstallString" "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\${MCP_EXE}"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk"
  RMDir "$SMPROGRAMS\${APPNAME}"
  Delete "$DESKTOP\${APPNAME}.lnk"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}"
SectionEnd

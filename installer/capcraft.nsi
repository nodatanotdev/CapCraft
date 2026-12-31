; Installer CapCraft per pengguna, tanpa hak administrator.
Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!ifndef VERSI
  !define VERSI "0.5.0"
!endif
!define KUNCI "Software\Microsoft\Windows\CurrentVersion\Uninstall\CapCraft"

Name "CapCraft"
OutFile "${HASIL}"
InstallDir "$LOCALAPPDATA\Programs\CapCraft"
InstallDirRegKey HKCU "Software\CapCraft" "Folder"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 64
ManifestDPIAware true
VIProductVersion "${VERSI}.0"
VIAddVersionKey "ProductName" "CapCraft"
VIAddVersionKey "FileDescription" "Installer CapCraft"
VIAddVersionKey "FileVersion" "${VERSI}"
VIAddVersionKey "LegalCopyright" "Lisensi komponen ada di folder program"

!define MUI_ICON "${AKAR}\assets\capcraft.ico"
!define MUI_UNICON "${AKAR}\assets\capcraft.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\capcraft.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Buka CapCraft"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Indonesian"

; Terisi saat dipasang oleh CapCraft sendiri sebagai pembaruan.
Var PERBARUI

!macro CekJalan
  ; Exe yang sedang berjalan tidak bisa dibuka untuk ditulis.
  ${If} ${FileExists} "$INSTDIR\capcraft.exe"
    ClearErrors
    FileOpen $0 "$INSTDIR\capcraft.exe" a
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONEXCLAMATION "CapCraft masih terbuka. Tutup dulu, lalu coba lagi." /SD IDOK
      SetErrorLevel 3
      Quit
    ${EndIf}
    FileClose $0
  ${EndIf}
!macroend

Section "CapCraft (wajib)" UTAMA
  SectionIn RO
  !insertmacro CekJalan
  SetOutPath "$INSTDIR"
  File "${EXE}"
  File "/oname=LISENSI.txt" "${AKAR}\LISENSI.md"
  File "${AKAR}\vendor\LISENSI-LENGKAP.txt"
  SetOutPath "$INSTDIR\ffmpeg"
  File "${AKAR}\vendor\ffmpeg\*.*"
  SetOutPath "$INSTDIR\whisper"
  File "${AKAR}\vendor\whisper\*.*"
  SetOutPath "$INSTDIR\models"
  File "${AKAR}\vendor\models\modnet.onnx"
  File "${AKAR}\vendor\models\yunet.onnx"
  File "${AKAR}\vendor\models\wajah.onnx"
  ; Versi 0.3 menyertakan aplikasi HP; sekarang HP memasang dan memperbarui dirinya sendiri.
  Delete "$INSTDIR\android\CapCraft-*.apk"
  Delete "$INSTDIR\android\pembaruan-android.json"
  RMDir "$INSTDIR\android"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\CapCraft.lnk" "$INSTDIR\capcraft.exe"
  WriteRegStr HKCU "Software\CapCraft" "Folder" "$INSTDIR"
  WriteRegStr HKCU "${KUNCI}" "DisplayName" "CapCraft"
  WriteRegStr HKCU "${KUNCI}" "DisplayVersion" "${VERSI}"
  WriteRegStr HKCU "${KUNCI}" "Publisher" "CapCraft"
  WriteRegStr HKCU "${KUNCI}" "DisplayIcon" "$INSTDIR\capcraft.exe"
  WriteRegStr HKCU "${KUNCI}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KUNCI}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${KUNCI}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${KUNCI}" "NoModify" 1
  WriteRegDWORD HKCU "${KUNCI}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KUNCI}" "EstimatedSize" $0
SectionEnd

Section "Ikon di desktop" DESKTOP
  CreateShortcut "$DESKTOP\CapCraft.lnk" "$INSTDIR\capcraft.exe"
SectionEnd

Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/PERBARUI" $1
  ${IfNot} ${Errors}
    StrCpy $PERBARUI "ya"
    ; Dipasang karena pengguna menutup CapCraft: jangan dibuka lagi.
    ${If} $1 == "=tutup"
      StrCpy $PERBARUI "tutup"
    ${EndIf}
    ; Ikon desktop yang sudah dihapus pengguna tidak dibuat lagi.
    ${IfNot} ${FileExists} "$DESKTOP\CapCraft.lnk"
      SectionSetFlags ${DESKTOP} 0
    ${EndIf}
    ; Tunggu CapCraft selesai menyimpan dan menutup, paling lama 60 detik.
    StrCpy $2 0
    ${DoWhile} $2 < 120
      ${IfNot} ${FileExists} "$INSTDIR\capcraft.exe"
        ${ExitDo}
      ${EndIf}
      ClearErrors
      FileOpen $0 "$INSTDIR\capcraft.exe" a
      ${IfNot} ${Errors}
        FileClose $0
        ${ExitDo}
      ${EndIf}
      Sleep 500
      IntOp $2 $2 + 1
    ${Loop}
  ${EndIf}
  ClearErrors
FunctionEnd

Function BukaLagi
  ${If} $PERBARUI == "ya"
  ${AndIf} ${FileExists} "$INSTDIR\capcraft.exe"
    SetOutPath "$INSTDIR"
    Exec '"$INSTDIR\capcraft.exe"'
  ${EndIf}
FunctionEnd
Function .onInstSuccess
  Call BukaLagi
FunctionEnd
Function .onInstFailed
  Call BukaLagi
FunctionEnd

Section "Uninstall"
  !insertmacro CekJalan
  ; Bawaan: proyek tetap disimpan.
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Hapus juga semua proyek, pengaturan, model suara, API key, dan login Google CapCraft?$\r$\n$\r$\nVideo, foto, dan musik asli tidak disentuh." /SD IDNO IDNO simpan
    nsExec::Exec '"$INSTDIR\capcraft.exe" hapus-kunci'
    Pop $0
    RMDir /r "$APPDATA\CapCraft"
  simpan:
  ; File pratinjau sementara selalu bisa dibuat ulang.
  RMDir /r "$LOCALAPPDATA\CapCraft\cache"
  RMDir "$LOCALAPPDATA\CapCraft"
  ; Hanya file milik CapCraft yang dihapus, satu per satu.
  Delete "$INSTDIR\capcraft.exe"
  Delete "$INSTDIR\LISENSI.txt"
  Delete "$INSTDIR\LISENSI-LENGKAP.txt"
  !include "${DAFTAR}"
  RMDir "$INSTDIR\ffmpeg"
  RMDir "$INSTDIR\whisper"
  RMDir "$INSTDIR\models"
  Delete "$INSTDIR\android\CapCraft-*.apk"
  Delete "$INSTDIR\android\pembaruan-android.json"
  RMDir "$INSTDIR\android"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\CapCraft.lnk"
  Delete "$DESKTOP\CapCraft.lnk"
  DeleteRegKey HKCU "${KUNCI}"
  DeleteRegKey HKCU "Software\CapCraft"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${UTAMA} "Program, FFmpeg, dan alat subtitle."
  !insertmacro MUI_DESCRIPTION_TEXT ${DESKTOP} "Pintasan CapCraft di desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

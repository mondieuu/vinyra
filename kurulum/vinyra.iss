; Vinyra kurulum dosyası (Inno Setup 6)
; Programı, yt-dlp'yi ve FFmpeg'i tek seferde kurar. Yönetici izni istemez:
; kullanıcının kendi klasörüne kurulur (yt-dlp kendini güncelleyebilsin diye).
; Eski adıyla "YT Robot" kuruluysa onun yerine geçer ve eskisini temizler.
; Derlemek için: kurulum\olustur.ps1  (bu dosya UTF-8 BOM'lu kalmalı)

#ifndef Kaynak
  #define Kaynak "..\dagitim"
#endif
#ifndef Surum
  #define Surum "1.0.0"
#endif
; Deneme derlemesi gercek kurulumdan ayri kalsin diye kimlik ve eski klasor degistirilebilir
#ifndef AppKimlik
  #define AppKimlik "{{6F3C2A4E-8B1D-4E7A-9C55-2D7E1B0A9F31}"
#endif
#ifndef EskiKok
  #define EskiKok "{localappdata}\Programs\YT Robot"
#endif

[Setup]
; Kimlik eski "YT Robot" ile aynı: yükseltme olarak görünür, iki ayrı kayıt oluşmaz
AppId={#AppKimlik}
AppName=Vinyra
AppVersion={#Surum}
AppVerName=Vinyra {#Surum}
AppPublisher=Vinyra
DefaultDirName={localappdata}\Programs\Vinyra
; Eski "YT Robot" klasörüne değil, yeni adlı klasöre kurulsun
UsePreviousAppDir=no
DefaultGroupName=Vinyra
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\cikti
OutputBaseFilename=Vinyra-Kurulum-{#Surum}
SetupIconFile=..\kaynaklar\vinyra.ico
UninstallDisplayIcon={app}\vinyra.exe
UninstallDisplayName=Vinyra
Compression=lzma2/ultra64
SolidCompression=yes
LZMAUseSeparateProcess=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "turkce"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "masaustu"; Description: "Masaüstüne kısayol oluştur"; GroupDescription: "Kısayollar:"

#ifndef Test
[InstallDelete]
; Eski adın kısayolları
Type: files; Name: "{autoprograms}\YT Robot.lnk"
Type: files; Name: "{autodesktop}\YT Robot.lnk"
Type: filesandordirs; Name: "{autoprograms}\YT Robot"
#endif

[Files]
Source: "{#Kaynak}\vinyra.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Kaynak}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Kaynak}\vinyra.ico"; DestDir: "{app}"; Flags: ignoreversion
; Gerekli araçlar: program bunları önce kendi klasöründe arar
Source: "{#Kaynak}\yt-dlp.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Kaynak}\ffmpeg.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Kaynak}\ffprobe.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Kaynak}\lisanslar\*"; DestDir: "{app}\lisanslar"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Vinyra"; Filename: "{app}\vinyra.exe"; IconFilename: "{app}\vinyra.ico"; Comment: "Şarkı listenizi müzik dosyalarına dönüştürür"
Name: "{autodesktop}\Vinyra"; Filename: "{app}\vinyra.exe"; IconFilename: "{app}\vinyra.ico"; Comment: "Şarkı listenizi müzik dosyalarına dönüştürür"; Tasks: masaustu

[Run]
Filename: "{app}\vinyra.exe"; Description: "Vinyra'yı şimdi aç"; Flags: nowait postinstall skipifsilent
; Uygulamanin kendi baslattigi sessiz guncellemeden sonra yeniden ac
Filename: "{app}\vinyra.exe"; Flags: nowait; Check: GuncellemeModu

[UninstallDelete]
; Programın ayarları ve pencere önbelleği (indirilen şarkılara dokunulmaz)
Type: filesandordirs; Name: "{localappdata}\Vinyra"
; yt-dlp kendini güncellerken bırakabileceği eski dosya
Type: files; Name: "{app}\yt-dlp.exe.old"

[Code]
function GuncellemeModu(): Boolean;
begin
  Result := ExpandConstant('{param:GUNCELLEME|0}') = '1';
end;

function WebView2Kurulu(): Boolean;
var
  Surum: String;
begin
  Result :=
    (RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Surum) and (Surum <> '') and (Surum <> '0.0.0.0')) or
    (RegQueryStringValue(HKLM, 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Surum) and (Surum <> '') and (Surum <> '0.0.0.0')) or
    (RegQueryStringValue(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Surum) and (Surum <> '') and (Surum <> '0.0.0.0'));
end;

function InitializeSetup(): Boolean;
var
  Kod: Integer;
begin
  Result := True;
  if not WebView2Kurulu() then
  begin
    if MsgBox('Vinyra, Windows''un "Microsoft Edge WebView2 Runtime" bileşenini kullanır ve bu bilgisayarda bulunamadı.' + #13#10#13#10 +
              'Kurulum yine de devam edebilir, ama program açılmadan önce bu bileşeni Microsoft''un sitesinden kurmanız gerekir.' + #13#10#13#10 +
              'İndirme sayfası şimdi açılsın mı?', mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', 'https://developer.microsoft.com/microsoft-edge/webview2/', '', '', SW_SHOWNORMAL, ewNoWait, Kod);
  end;
end;

{ Eski "YT Robot" açıksa dosyaları silinemez: önce kapatılsın }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Kod: Integer;
begin
  Result := '';
#ifndef Test
  if FileExists(ExpandConstant('{#EskiKok}\yt-robot.exe')) then
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /T /IM yt-robot.exe', '', SW_HIDE, ewWaitUntilTerminated, Kod);
#endif
end;

{ Kurulum bitince eski "YT Robot" klasörünü ve ayarlarını kaldır (indirilen şarkılar kalır) }
procedure CurStepChanged(CurStep: TSetupStep);
var
  Eski: String;
begin
  if CurStep = ssPostInstall then
  begin
    Eski := ExpandConstant('{#EskiKok}');
    if DirExists(Eski) and (CompareText(Eski, ExpandConstant('{app}')) <> 0) then
      DelTree(Eski, True, True, True);
#ifndef Test
    DelTree(ExpandConstant('{localappdata}\YT Robot'), True, True, True);
#endif
  end;
end;

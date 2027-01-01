; Rift x64 web setup. All downloaded files are pinned, including the
; Microsoft bootstrapper. Public updates need no GitHub credentials.
#include "Version.iss"
#define MediaHash "f0e46253c70dfe902bac915dfb4224f0cf1b7c6eeab9da2ccc9a5581f9a71b13"
#define CaptureHash "18a68c325adbda6f6082d5281021a8d1e35a6432842800618e8690b71925c107"
#define FFExe "589e50b766d251afdf181dd664d40bd94407e200b019989fd7468c7d118a28d0"
#define ProbeExe "02264dfa4f56baaa31e443ece8aa16d397f6b008200e7fd184d22b9009e75fd3"
#define VcHash "7aca0477c32519e54d888102ecf02495c8c05f83d61858a73bf75958ddc29835"
#define WvHash "63e5bf691a7ef836950a28ab98dca63a0572bdadabe15a69588e61cf7f1812a1"
#define Product "Rift.GameClips.x64"

[Setup]
AppId={#Product}
AppName=Rift
AppVerName=Rift {#AppVersion}
AppVersion={#AppVersion}
AppPublisher=Einfachzwo
AppPublisherURL=https://github.com/Einfachzwo/Rift
AppUpdatesURL=https://github.com/Einfachzwo/Rift/releases/latest
VersionInfoCompany=Einfachzwo
VersionInfoDescription=Rift Setup
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName=Rift
DefaultDirName={localappdata}\Programs\Rift
DefaultGroupName=Rift
UsePreviousAppDir=yes
PrivilegesRequired=lowest
SetupArchitecture=x64
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
MinVersion=10.0.22000
SetupMutex=Local\Rift.GameClips.Setup.x64
CloseApplications=no
RestartApplications=no
RestartIfNeededByRun=no
UninstallDisplayIcon={app}\Rift.exe
UninstallDisplayName=Rift
UninstallFilesDir={app}\uninstall
UninstallDisplaySize=519000000
OutputBaseFilename=Rift-{#AppVersion}-Setup
SetupIconFile=Rift.ico
WizardStyle=modern dark
WizardImageFile=Panel.png
WizardSmallImageFile=Mark.png
DisableWelcomePage=no
DisableDirPage=yes
DisableProgramGroupPage=yes
AllowNoIcons=yes
ShowLanguageDialog=auto
LanguageDetectionMethod=uilanguage
UsePreviousLanguage=yes
Compression=lzma2/ultra64
SolidCompression=yes
ArchiveExtraction=full
Encryption=no
DiskSpanning=no
DisableReadyMemo=no
ShowTasksTreeLines=no
ChangesAssociations=no
ChangesEnvironment=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"

[Messages]
de.WelcomeLabel1=Rift {#AppVersion} installieren
de.WelcomeLabel2=Dein Spiel öffnen, F8 drücken, Clip speichern.%n%nRift installiert die Video- und Spielaufnahme für dein Windows-Konto. Die Clips bleiben auf deinem PC.%n%nBeim ersten Einrichten lädt das Setup rund 405 MB aus öffentlichen Quellen. Fehlende Microsoft-Komponenten werden bei Bedarf ergänzt.%n%nDu brauchst weder ein GitHub-Konto noch eine eigene OBS-Installation.
en.WelcomeLabel1=Install Rift {#AppVersion}
en.WelcomeLabel2=Open a game, press F8, save a clip.%n%nRift installs video and game capture for your Windows account. Your clips stay on your PC.%n%nFirst-time setup downloads about 405 MB from public sources. Any missing Microsoft components are installed as needed.%n%nRecording and updates work without a GitHub account or a separate OBS installation.
de.FinishedLabel=Rift wurde für dein Windows-Konto installiert. Starte die App, richte deine Tonspuren ein und öffne ein Spiel. Mit F8 speicherst du einen Clip.
en.FinishedLabel=Rift is installed for your Windows account. Open the app, set up your audio tracks and start a game. Press F8 to save a clip.

[CustomMessages]
de.Shortcuts=Verknüpfungen
en.Shortcuts=Shortcuts
de.Guide=Rift – Kurzanleitung
en.Guide=Rift – Quick start
de.Start=Rift starten
en.Start=Launch Rift
de.Transfer=Komponenten herunterladen
en.Transfer=Downloading components
de.TransferDetail=Rift lädt die benötigten Dateien und prüft ihre SHA-256-Prüfsummen.
en.TransferDetail=Rift downloads the required files and verifies their SHA-256 checksums.
de.Unpack=Spielaufnahme und Video vorbereiten
en.Unpack=Preparing video and game capture
de.UnpackDetail=Die geprüften Pakete werden vorübergehend entpackt.
en.UnpackDetail=Extracting verified packages to a temporary folder.
de.Verify=Dateien überprüfen
en.Verify=Verifying files
de.Net=Download fehlgeschlagen. Prüfe deine Internetverbindung und versuche es erneut.
en.Net=Download failed. Check your internet connection and try again.
de.BadFile=Die Datei ist beschädigt oder nicht für diese Version geeignet.
en.BadFile=The file is damaged or incompatible with this version.
de.Locked=Beende Rift über das Symbol im Infobereich und versuche es erneut.
en.Locked=Quit Rift from the system tray and try again.
de.Missing=Komponente konnte nicht eingerichtet werden.
en.Missing=Could not install this component.
de.Reboot=Windows muss neu gestartet werden. Starte danach dieses Setup erneut.
en.Reboot=Please restart Windows, then run this setup again.
de.Newer=Eine neuere Version von Rift ist bereits installiert. Verwende ein aktuelles Setup.
en.Newer=A newer version of Rift is installed. Use a newer setup.
de.WrongDir=Der Zielordner enthält eine andere Installation. Wähle einen leeren Ordner.
en.WrongDir=The destination contains another installation. Choose an empty folder.
de.Space=Für die Installation werden mindestens 3 GB freier Speicher benötigt.
en.Space=Setup requires at least 3 GB of free disk space.
de.Aborted=Installation abgebrochen. Es wurden keine Rift-Dateien ersetzt.
en.Aborted=Setup was cancelled. No Rift files were replaced.
de.Location=Installation nur für dein Benutzerkonto
en.Location=Install for your account only
de.Fresh=Einmaliger Download der Video- und Aufnahmekomponenten
en.Fresh=One-time download for video and game capture
de.Preserve=Vorhandene Clips und Einstellungen bleiben erhalten.
en.Preserve=Existing clips and settings are preserved.
de.Microsoft=Bei fehlenden Microsoft-Laufzeiten kann Windows eine Bestätigung verlangen.
en.Microsoft=Windows may ask for permission to install missing Microsoft runtimes.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:Shortcuts}"; Flags: unchecked

[Files]
Source: "Rift.exe"; DestDir: "{app}"; Hash: "{#AppSha}"; Flags: ignoreversion
Source: "Anleitung.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "Guide.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "Lizenzen\*"; DestDir: "{app}\Lizenzen"; Flags: ignoreversion recursesubdirs
Source: "{tmp}\video\ffmpeg-9.0.2-full_build\bin\ffmpeg.exe"; DestDir: "{app}\bin"; Hash: "{#FFExe}"; ExternalSize: 227823104; Flags: external ignoreversion; Check: InstallMedia
Source: "{tmp}\video\ffmpeg-9.0.2-full_build\bin\ffprobe.exe"; DestDir: "{app}\bin"; Hash: "{#ProbeExe}"; ExternalSize: 227621376; Flags: external ignoreversion; Check: InstallMedia
#include "CaptureFiles.iss"
Source: "Rift.id"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Rift"; Filename: "{app}\Rift.exe"; WorkingDir: "{app}"
Name: "{group}\{cm:Guide}"; Filename: "{app}\Guide.txt"
Name: "{userdesktop}\Rift"; Filename: "{app}\Rift.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\Rift.exe"; Description: "{cm:Start}"; WorkingDir: "{app}"; Flags: postinstall nowait skipifsilent

[Code]
var
  Downloads: TDownloadWizardPage;
  Unpack: TExtractionWizardPage;
  StatusPage: TOutputProgressWizardPage;
  NeedMedia, NeedCapture, NeedVC, NeedWV: Boolean;

function MatchesFile(const Path, Expected: String): Boolean;
begin
  Result := FileExists(Path) and (CompareText(GetSHA256OfFile(Path), Expected) = 0);
end;

function CaptureComplete: Boolean;
begin
  Result := False;
  #include "CaptureCheck.iss"
  Result := True;
end;

function InstallMedia: Boolean;
begin
  Result := NeedMedia;
end;

function InstallCapture: Boolean;
begin
  Result := NeedCapture;
end;

function HaveWebViewAt(Root: Integer): Boolean;
var
  V: String;
  Parsed: Int64;
begin
  Result := RegQueryStringValue(Root,
    'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', V) and
    StrToVersion(V, Parsed) and (Parsed > 0);
end;

function HaveWebView: Boolean;
begin
  Result := HaveWebViewAt(HKLM32) or HaveWebViewAt(HKCU64) or HaveWebViewAt(HKCU32);
end;

function HaveVC: Boolean;
var
  Installed: Cardinal;
  V: Int64;
begin
  Result := (RegQueryDWordValue(HKLM32,'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64','Installed',Installed)
    or RegQueryDWordValue(HKLM64,'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64','Installed',Installed))
    and (Installed = 1) and FileExists(ExpandConstant('{sys}\msvcp140.dll'))
    and FileExists(ExpandConstant('{sys}\vcruntime140_1.dll'))
    and GetPackedVersion(ExpandConstant('{sys}\vcruntime140.dll'), V)
    and (ComparePackedVersion(V,PackVersionComponents(14,52,37025,0)) >= 0);
end;

function IsRiftDirectory: Boolean;
var
  Marker: AnsiString;
begin
  Result := LoadStringFromFile(ExpandConstant('{app}\Rift.id'),Marker) and
    (String(Marker) = '{#Product}');
end;

function AppBusy: Boolean;
var
  Stream: TFileStream;
begin
  Result := False;
  if not FileExists(ExpandConstant('{app}\Rift.exe')) then Exit;
  try
    Stream := TFileStream.Create(ExpandConstant('{app}\Rift.exe'),fmOpenReadWrite or fmShareExclusive);
    Stream.Free;
  except
    Result := True;
  end;
end;

function IsDirEmpty(const Dir: String): Boolean;
var
  Item: TFindRec;
begin
  Result := True;
  if FindFirst(AddBackslash(Dir) + '*',Item) then begin
    try
      repeat
        if (Item.Name <> '.') and (Item.Name <> '..') then begin
          Result := False;
          Exit;
        end;
      until not FindNext(Item);
    finally
      FindClose(Item);
    end;
  end;
end;

function CanInstall: String;
var
  Installed, Offered: Int64;
  FreeBytes, TotalBytes: Int64;
begin
  Result := '';
  if DirExists(ExpandConstant('{app}')) and (not IsRiftDirectory) and
    (not IsDirEmpty(ExpandConstant('{app}'))) then begin
    Result := CustomMessage('WrongDir');
    Exit;
  end;
  if AppBusy then begin
    Result := CustomMessage('Locked');
    Exit;
  end;
  if GetPackedVersion(ExpandConstant('{app}\Rift.exe'),Installed) and
     StrToVersion('{#AppVersion}.0',Offered) and (ComparePackedVersion(Installed,Offered)>0) then begin
    Result := CustomMessage('Newer');
    Exit;
  end;
  if GetSpaceOnDisk64(ExpandConstant('{tmp}'),FreeBytes,TotalBytes) and
     (FreeBytes < 3000000000) then Result := CustomMessage('Space');
end;

procedure InitializeWizard;
begin
  NeedMedia := True;
  NeedCapture := True;
  Downloads := CreateDownloadPage(CustomMessage('Transfer'),CustomMessage('TransferDetail'),nil);
  Downloads.ShowBaseNameInsteadOfUrl := True;
  Unpack := CreateExtractionPage(CustomMessage('Unpack'),CustomMessage('UnpackDetail'),nil);
  Unpack.ShowArchiveInsteadOfFile := True;
  StatusPage := CreateOutputProgressPage(CustomMessage('Verify'),'');
end;

function UpdateReadyMemo(Space, NewLine, UserInfo, Directory, InstallType, Components, Group, Tasks: String): String;
begin
  Result := CustomMessage('Location') + NewLine + Space + ExpandConstant('{app}') + NewLine + NewLine;
  if not IsRiftDirectory then
    Result := Result + CustomMessage('Fresh') + '  ·  405 MB' + NewLine;
  Result := Result + CustomMessage('Preserve') + NewLine;
  if not HaveVC or not HaveWebView then
    Result := Result + CustomMessage('Microsoft') + NewLine;
  if Tasks <> '' then Result := Result + NewLine + Tasks + NewLine;
end;

procedure Plan;
begin
  NeedMedia := not (MatchesFile(ExpandConstant('{app}\bin\ffmpeg.exe'),'{#FFExe}') and
    MatchesFile(ExpandConstant('{app}\bin\ffprobe.exe'),'{#ProbeExe}'));
  NeedCapture := not CaptureComplete;
  NeedVC := not HaveVC;
  NeedWV := not HaveWebView;
  Log(Format('Rift required packages: media=%d capture=%d vc=%d webview=%d', [Ord(NeedMedia),Ord(NeedCapture),Ord(NeedVC),Ord(NeedWV)]));
end;

procedure Fetch;
begin
  Downloads.Clear;
  if NeedMedia then Downloads.Add(
    'https://github.com/GyanD/codexffmpeg/releases/download/9.0.2/ffmpeg-9.0.2-full_build.7z',
    'FFmpeg-9.0.2.7z','{#MediaHash}');
  if NeedCapture then Downloads.Add(
    'https://github.com/obsproject/obs-studio/releases/download/33.0.3/OBS-Studio-33.0.3-Windows-x64.zip',
    'OBS-33.0.3.zip','{#CaptureHash}');
  if NeedVC then Downloads.Add(
    'https://download.visualstudio.microsoft.com/download/pr/c5d455ba-0384-409f-a5c4-c8faba4b0205/7ACA0477C32519E54D888102ECF02495C8C05F83D61858A73BF75958DDC29835/VC_redist.x64.exe',
    'VC_redist.x64.exe','{#VcHash}');
  if NeedWV then Downloads.Add(
    'https://msedge.sf.dl.delivery.mp.microsoft.com/filestreamingservice/files/63f5c9e2-3ccf-47c3-88cc-36a62477a1c5/MicrosoftEdgeWebview2Setup.exe',
    'MicrosoftEdgeWebview2Setup.exe','{#WvHash}');
  Downloads.Show;
  try
    Downloads.Download;
  finally
    Downloads.Hide;
  end;
end;

procedure UnpackFiles;
begin
  Unpack.Clear;
  if NeedMedia then Unpack.Add(ExpandConstant('{tmp}\FFmpeg-9.0.2.7z'),ExpandConstant('{tmp}\video'),True);
  if NeedCapture then Unpack.Add(ExpandConstant('{tmp}\OBS-33.0.3.zip'),ExpandConstant('{tmp}\obs'),True);
  Unpack.Show;
  try
    Unpack.Extract;
  finally
    Unpack.Hide;
  end;
end;

function RunRuntime(const FileName, Parameters, Hash, Name: String; var NeedsRestart: Boolean): String;
var
  Code: Integer;
  Path: String;
begin
  Path := ExpandConstant('{tmp}\') + FileName;
  Result := CustomMessage('BadFile') + ' ' + Name;
  if not MatchesFile(Path,Hash) then Exit;
  StatusPage.SetText(Name,CustomMessage('Microsoft'));
  if not ShellExec('open',Path,Parameters,ExpandConstant('{tmp}'),SW_SHOWNORMAL,ewWaitUntilTerminated,Code) then begin
    Result := CustomMessage('Missing') + ' ' + Name + ' (' + SysErrorMessage(Code) + ')';
    Exit;
  end;
  Log(Format('%s exit code %d',[Name,Code]));
  if (Code = 3010) or (Code = 1641) then begin
    NeedsRestart := True;
    Result := CustomMessage('Reboot');
    Exit;
  end;
  Result := '';
  if (Code <> 0) and (Code <> 1638) then
    Result := CustomMessage('Missing') + ' ' + Name + ' (' + IntToStr(Code) + ')';
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := CanInstall;
  if Result <> '' then Exit;
  try
    StatusPage.Show;
    try
      StatusPage.SetText(CustomMessage('Verify'),'Rift {#AppVersion}');
      Plan;
    finally
      StatusPage.Hide;
    end;
    if NeedMedia or NeedCapture or NeedVC or NeedWV then begin
      try
        Fetch;
      except
        if Downloads.AbortedByUser then Result := CustomMessage('Aborted')
        else Result := CustomMessage('Net') + #13#10 + Downloads.LastBaseNameOrUrl + #13#10 + GetExceptionMessage;
        Exit;
      end;
    end;
    if NeedMedia or NeedCapture then UnpackFiles;
    if NeedVC or NeedWV then begin
      StatusPage.Show;
      try
        if NeedVC then begin
          Result := RunRuntime('VC_redist.x64.exe','/install /passive /norestart','{#VcHash}','Microsoft Visual C++ x64',NeedsRestart);
          if Result <> '' then Exit;
        end;
        if NeedWV then begin
          Result := RunRuntime('MicrosoftEdgeWebview2Setup.exe','/silent /install','{#WvHash}','Microsoft Edge WebView2',NeedsRestart);
          if Result <> '' then Exit;
        end;
      finally
        StatusPage.Hide;
      end;
    end;
    if not HaveVC then Result := CustomMessage('Missing') + ' Microsoft Visual C++ x64'
    else if not HaveWebView then Result := CustomMessage('Missing') + ' Microsoft Edge WebView2'
    else if AppBusy then Result := CustomMessage('Locked');
  except
    if Unpack.AbortedByUser then Result := CustomMessage('Aborted')
    else Result := GetExceptionMessage;
  end;
end;

function InitializeUninstall: Boolean;
begin
  Result := not AppBusy;
  if not Result then SuppressibleMsgBox(CustomMessage('Locked'),mbError,MB_OK,IDOK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Key, Command: String;
begin
  if Step <> usUninstall then Exit;
  Key := 'Software\Microsoft\Windows\CurrentVersion\Run';
  if RegQueryStringValue(HKCU,Key,'RiftReplay',Command) and
     (CompareText(Command,'"' + ExpandConstant('{app}\Rift.exe') + '" --tray') = 0) then
    RegDeleteValue(HKCU,Key,'RiftReplay');
end;

; Screen Rest Rust per-user installer (Inno Setup 6.x)
#ifndef AppVersion
  #define AppVersion "0.2.0"
#endif

[Setup]
AppId={{A7D2C9E1-4B6F-4C3A-8E25-9F1B3D6A7C52}
AppName=Screen Rest Rust
AppVersion={#AppVersion}
AppVerName=Screen Rest Rust {#AppVersion}
AppPublisher=Screen Rest contributors
AppPublisherURL=https://github.com/galaxiaX/screen-rest-rust
AppSupportURL=https://github.com/galaxiaX/screen-rest-rust/issues
AppUpdatesURL=https://github.com/galaxiaX/screen-rest-rust/releases
AppCopyright=MIT License
VersionInfoVersion={#AppVersion}.0
VersionInfoProductVersion={#AppVersion}
VersionInfoDescription=Screen Rest Rust setup
DefaultDirName={localappdata}\Programs\ScreenRestRust
DefaultGroupName=Screen Rest Rust
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=ScreenRestRust-Setup-{#AppVersion}
SetupIconFile=..\assets\images\app.ico
UninstallDisplayIcon={app}\ScreenRestRust.exe
UninstallDisplayName=Screen Rest Rust
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
MinVersion=10.0
CloseApplications=no
RestartApplications=no
LicenseFile=..\LICENSE
DisableWelcomePage=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "Start Screen Rest Rust quietly when I sign in to Windows"; GroupDescription: "Startup:"; Flags: unchecked
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\release\ScreenRestRust.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.th.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\fonts\Inter-OFL.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\assets\fonts\Sarabun-OFL.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\scripts\install.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\scripts\uninstall.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\docs\preview-en.png"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "..\docs\preview-th.png"; DestDir: "{app}\docs"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Screen Rest Rust.lnk"; Filename: "{app}\ScreenRestRust.exe"; WorkingDir: "{app}"; Comment: "Screen Rest Rust - display and sleep timeout tray"
Name: "{userdesktop}\Screen Rest Rust.lnk"; Filename: "{app}\ScreenRestRust.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\ScreenRestRust.exe"; Parameters: "--enable-startup"; Flags: runhidden waituntilterminated; Tasks: autostart
Filename: "{app}\ScreenRestRust.exe"; Description: "Launch Screen Rest Rust"; Flags: nowait postinstall skipifsilent

[Code]
procedure StopScreenRest;
var
  ResultCode: Integer;
begin
  // Ask the installed copy to restore the lid action and remove its startup entry first.
  if FileExists(ExpandConstant('{app}\ScreenRestRust.exe')) then
  begin
    Exec(ExpandConstant('{app}\ScreenRestRust.exe'), '--prepare-uninstall', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  end;
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM ScreenRestRust.exe /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(250);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Rc: Integer;
begin
  // Stop a previously installed running copy before replacing its executable.
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM ScreenRestRust.exe /F', '', SW_HIDE, ewWaitUntilTerminated, Rc);
  Sleep(250);
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopScreenRest;
  Result := True;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    // Silent/unattended uninstall keeps data by default; the interactive uninstaller asks.
    if UninstallSilent then Exit;
    if MsgBox('Also delete your Screen Rest Rust settings and logs?' + #13#10 +
              'Choose No to keep them for a future install.', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      DelTree(ExpandConstant('{localappdata}\ScreenRestRust'), True, True, True);
  end;
end;

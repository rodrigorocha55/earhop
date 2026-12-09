; Instalador do EarHop para Windows (Inno Setup 6, gratuito).
; Instala só para o usuário atual: não pede administrador.
; O GitHub Actions compila com:  iscc /DAppVersion=x.y.z windows\installer\earhop.iss

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{6E7A1F42-3C1B-4E0B-9B7D-EA4B0F0C5A11}
AppName=EarHop
AppVersion={#AppVersion}
AppPublisher=EarHop
AppPublisherURL=https://github.com/rodrigorocha55/airswitch
DefaultDirName={localappdata}\Programs\EarHop
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\..\dist
OutputBaseFilename=EarHop-Setup
SetupIconFile=..\assets\airswitch.ico
UninstallDisplayIcon={app}\EarHop.exe
UninstallDisplayName=EarHop
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=no

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
pt.AutoStart=Iniciar o EarHop junto com o Windows
en.AutoStart=Start EarHop with Windows
pt.RunNow=Abrir o EarHop agora
en.RunNow=Open EarHop now

[Tasks]
Name: "autostart"; Description: "{cm:AutoStart}"

[Files]
Source: "..\target\release\airswitch-agent.exe"; DestDir: "{app}"; DestName: "EarHop.exe"; Flags: ignoreversion
Source: "..\target\release\airswitch.exe"; DestDir: "{app}"; DestName: "earhop-cli.exe"; Flags: ignoreversion
Source: "..\assets\airswitch.ico"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
; atalho antigo, de quando era instalado pelo install.ps1
Type: files; Name: "{userstartup}\AirSwitch.lnk"

[Icons]
Name: "{userprograms}\EarHop"; Filename: "{app}\EarHop.exe"; IconFilename: "{app}\airswitch.ico"
Name: "{userstartup}\EarHop"; Filename: "{app}\EarHop.exe"; IconFilename: "{app}\airswitch.ico"; Tasks: autostart

[Run]
Filename: "{app}\EarHop.exe"; Description: "{cm:RunNow}"; Flags: nowait postinstall skipifsilent

[Code]
procedure StopAgent();
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM EarHop.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM airswitch-agent.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Sleep(500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopAgent();
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopAgent();
  Result := True;
end;

; Aether Browser — Windows Installer Script (Inno Setup 6)
#define MyAppName "Aether Browser"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "Aether Browser"
#define MyAppURL "https://github.com/gbhanukarthikreddy-dev/Aether-Browser"
#define MyAppExeName "AetherBrowser.exe"

[Setup]
AppId={{8E5F2A4C-9D31-4B7A-A1C4-7F2B9E6D0A11}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={localappdata}\Programs\Aether Browser
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=output
OutputBaseFilename=AetherBrowserSetup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\aether.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "registerbrowser"; Description: "Register Aether Browser in Windows Default Apps"; GroupDescription: "System Integration:"

[Files]
Source: "..\target\release\aether-browser.exe"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
; Optional per-user Default Browser registration (cleaned up automatically on uninstall)
Root: HKCU; Subkey: "Software\Classes\AetherHTML"; ValueType: string; ValueName: ""; ValueData: "Aether Browser HTML Document"; Flags: uninsdeletekey; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Classes\AetherHTML\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Classes\AetherHTML\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerbrowser

Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser"; ValueType: string; ValueName: ""; ValueData: "Aether Browser"; Flags: uninsdeletekey; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Aether Browser"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A fast, clean OLED web browser built in Rust."; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "AetherHTML"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "AetherHTML"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "AetherHTML"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "AetherHTML"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerbrowser
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AetherBrowser\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerbrowser

Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "AetherBrowser"; ValueData: "Software\Clients\StartMenuInternet\AetherBrowser\Capabilities"; Flags: uninsdeletevalue; Tasks: registerbrowser

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

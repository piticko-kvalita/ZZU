#define Ver "0.9.0"
[Setup]
AppId=piticko-kvalita.ZZU
AppName=ŽZU
AppVersion={#Ver}
AppVerName=ŽZU {#Ver}
AppPublisher=piticko-kvalita
AppPublisherURL=https://github.com/piticko-kvalita/ZZU
DefaultDirName={localappdata}\Programs\ZZU
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=target\vydani
OutputBaseFilename=ZZU-{#Ver}-instalace-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\ŽZU.exe
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#Ver}.0
[Languages]
Name: "czech"; MessagesFile: "compiler:Languages\Czech.isl"
[Tasks]
Name: "plocha"; Description: "Vytvořit zástupce na ploše"; Flags: unchecked
[Files]
Source: "target\release\zzu.exe"; DestDir: "{app}"; DestName: "ŽZU.exe"; Flags: ignoreversion
Source: "zzu-edupage.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "licence\*"; DestDir: "{app}\licence"; Flags: recursesubdirs ignoreversion
Source: "bridge\edupage_bridge.py"; DestDir: "{app}\zdroje"; Flags: ignoreversion
Source: "target\edu-env\Lib\site-packages\edupage_api\*.py"; DestDir: "{app}\zdroje\edupage_api"; Flags: recursesubdirs ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "docs\*.png"; DestDir: "{app}\docs"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\ŽZU"; Filename: "{app}\ŽZU.exe"
Name: "{userdesktop}\ŽZU"; Filename: "{app}\ŽZU.exe"; Tasks: plocha
[Run]
Filename: "{app}\ŽZU.exe"; Description: "Spustit ŽZU"; Flags: nowait postinstall skipifsilent


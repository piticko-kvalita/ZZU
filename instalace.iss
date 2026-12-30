#define Ver "0.9.3"
[Setup]
AppId=piticko-kvalita.ZZU
AppName=ŽZU
SetupMutex=Local\ZZU_piticko_kvalita_setup
AppMutex=Local\ZZU_piticko_kvalita_running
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
CloseApplications=no
RestartApplications=no
VersionInfoVersion={#Ver}.0
[Languages]
Name: "czech"; MessagesFile: "compiler:Languages\Czech.isl"
[Tasks]
Name: "plocha"; Description: "Vytvořit zástupce na ploše"; Flags: unchecked
[Files]
Source: "zzu-instalace.txt"; DestDir: "{app}"; Flags: ignoreversion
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
[Messages]
FinishedLabel=Instalace ŽZU je dokončena. Po zavření průvodce otevřete ŽZU z nabídky Start. Další aktualizace bude aplikace vyhledávat automaticky.

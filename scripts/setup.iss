[Setup]
AppId={{7F7493CD-948A-49B0-BAE8-E38ABA73C08B}
AppName=Velltick
AppVersion=0.1.0
AppPublisher=Velltick contributors
DefaultDirName={localappdata}\Programs\Velltick
DefaultGroupName=Velltick
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\velltick.exe
SetupIconFile=..\assets\velltick.ico
OutputDir=..\dist
OutputBaseFilename=Velltick-0.1.0-x64-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=no

[Files]
Source: "..\target\release\velltick.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\pulse.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"
Source: "..\playground\*"; DestDir: "{app}\playground"
Source: "..\assets\mark.svg"; DestDir: "{app}\assets"

[Icons]
Name: "{group}\Velltick"; Filename: "{app}\velltick.exe"
Name: "{group}\Replay viewer"; Filename: "{app}\playground\index.html"

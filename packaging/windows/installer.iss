#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Bin
  #define Bin "luaprotect-windows-x64.exe"
#endif

[Setup]
AppId={{AE30F27D-B34F-4693-9108-DF4E7CA085EF}
AppName=LuaProtect
AppVersion={#Version}
AppPublisher=LuaProtect
AppPublisherURL=https://luaprotect.dev
DefaultDirName={localappdata}\Programs\LuaProtect
DefaultGroupName=LuaProtect
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\LuaProtect.exe
OutputDir=..\..\dist
OutputBaseFilename=LuaProtect-Setup-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\{#Bin}"; DestDir: "{app}"; DestName: "LuaProtect.exe"; Flags: ignoreversion

[Registry]
Root: HKCU; Subkey: "Software\Classes\luaprotect"; ValueType: string; ValueData: "URL:LuaProtect"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\luaprotect"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\luaprotect\shell\open\command"; ValueType: string; ValueData: """{app}\LuaProtect.exe"" ""%1"""

Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\LuaProtect"; ValueType: string; ValueName: ""; ValueData: "Protect with LuaProtect"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\LuaProtect"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\LuaProtect.exe"",0"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\LuaProtect"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Single"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\LuaProtect\command"; ValueType: string; ValueName: ""; ValueData: """{app}\LuaProtect.exe"" --protect ""%1"""
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.luau\shell\LuaProtect"; ValueType: string; ValueName: ""; ValueData: "Protect with LuaProtect"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.luau\shell\LuaProtect"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\LuaProtect.exe"",0"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.luau\shell\LuaProtect"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Single"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.luau\shell\LuaProtect\command"; ValueType: string; ValueName: ""; ValueData: """{app}\LuaProtect.exe"" --protect ""%1"""

[Icons]
Name: "{autoprograms}\LuaProtect"; AppUserModelID: "dev.luaprotect.desktop"; Filename: "{app}\LuaProtect.exe"
Name: "{autodesktop}\LuaProtect"; Filename: "{app}\LuaProtect.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\LuaProtect.exe"; Description: "Launch LuaProtect"; Flags: nowait postinstall skipifsilent

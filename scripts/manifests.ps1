param([Parameter(Mandatory)][uri]$ReleaseBase)
$ErrorActionPreference = 'Stop'
if ($ReleaseBase.Scheme -ne 'https') { throw 'Use the actual HTTPS release directory URL.' }
$base = $ReleaseBase.AbsoluteUri.TrimEnd('/')
$setup = 'Velltick-0.1.0-x64-Setup.exe'
$portable = 'Velltick-0.1.0-x64-portable.zip'
$installHash = (Get-FileHash "dist/$setup" -Algorithm SHA256).Hash
$zipHash = (Get-FileHash "dist/$portable" -Algorithm SHA256).Hash
@"
PackageIdentifier: ZaminNaqvi.Velltick
PackageVersion: 0.1.0
PackageLocale: en-US
Publisher: Velltick contributors
PackageName: Velltick
License: MIT
ShortDescription: Local Windows performance recorder and process monitor
InstallerType: inno
Installers:
  - Architecture: x64
    Scope: user
    InstallerUrl: $base/$setup
    InstallerSha256: $installHash
ManifestType: singleton
ManifestVersion: 1.6.0
"@ | Set-Content -Encoding utf8 'dist/ZaminNaqvi.Velltick.yaml'
@{
    version = '0.1.0'
    description = 'Local Windows performance recorder and process monitor'
    homepage = 'https://github.com/zamin-naqvi/velltick'
    license = 'MIT'
    architecture = @{'64bit' = @{url = "$base/$portable";hash = $zipHash.ToLowerInvariant()}}
    extract_dir = 'Velltick'
    bin = @('velltick.exe','pulse.exe')
    shortcuts = ,@('velltick.exe','Velltick')
} | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 'dist/velltick.json'

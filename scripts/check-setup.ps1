$ErrorActionPreference = 'Stop'
$id = '{7F7493CD-948A-49B0-BAE8-E38ABA73C08B}_is1'
foreach ($root in @('HKCU:\Software','HKLM:\Software','HKLM:\Software\WOW6432Node')) {
    if (Test-Path "$root\Microsoft\Windows\CurrentVersion\Uninstall\$id") { throw 'Existing Velltick registration, skipping clean-install test.' }
}
$dir = Join-Path $PWD ('target\setup-check-' + [guid]::NewGuid())
$setup = (Resolve-Path 'dist\Velltick-0.1.0-x64-Setup.exe').Path
$p = Start-Process -FilePath $setup -ArgumentList "/VERYSILENT /NORESTART /NOICONS /SUPPRESSMSGBOXES /DIR=""$dir""" -PassThru -Wait -WindowStyle Hidden
if ($p.ExitCode -ne 0) { throw "Setup error $($p.ExitCode)" }
$uninst = (Resolve-Path -LiteralPath (Join-Path $dir 'unins000.exe')).Path
if (![IO.Path]::GetFullPath($uninst).StartsWith([IO.Path]::GetFullPath((Join-Path $PWD 'target\setup-check-')))) { throw 'Unexpected uninstaller location' }
try {
    foreach ($exe in @('pulse.exe','velltick.exe')) {
        if ((Get-FileHash "$dir\$exe").Hash -ne (Get-FileHash "target\release\$exe").Hash) {throw 'Installed hash mismatch'}
    }
    if (!(Test-Path "$dir\playground\index.html")) {throw 'Missing replay viewer'}
    Write-Output 'Installed binaries match release build.'
} finally {
    $u = Start-Process -FilePath $uninst -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -WindowStyle Hidden -Wait -PassThru
    if ($u.ExitCode -ne 0 -or (Test-Path "$dir\velltick.exe")) {throw 'Uninstall check failed'}
    Write-Output 'Uninstall passed.'
}

param([string]$Compiler="$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe")
$ErrorActionPreference = 'Stop'
if (!(Test-Path $Compiler)) { $Compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
if (!(Test-Path $Compiler)) { throw 'Install Inno Setup 6 or supply -Compiler' }
$root = Join-Path $PWD 'dist'
$stage = Join-Path $root 'Velltick'
[void][IO.Directory]::CreateDirectory((Join-Path $stage 'assets'))
[void][IO.Directory]::CreateDirectory((Join-Path $stage 'playground'))
Copy-Item -LiteralPath 'target/release/velltick.exe','target/release/pulse.exe','LICENSE' -Destination $stage
Copy-Item -LiteralPath 'assets/mark.svg' -Destination "$stage/assets"
Copy-Item -Path 'playground/*' -Destination "$stage/playground"
& $Compiler /Q 'scripts/setup.iss'
if ($LASTEXITCODE -ne 0) {throw 'Setup build failed'}
Compress-Archive -LiteralPath $stage -DestinationPath "$root/Velltick-0.1.0-x64-portable.zip" -Force
Push-Location $root
try {
    $files = @('Velltick/velltick.exe','Velltick/pulse.exe','Velltick-0.1.0-x64-Setup.exe','Velltick-0.1.0-x64-portable.zip')
    foreach ($file in $files) {
        $h = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
        "$h  $file"
    }
    $files | ForEach-Object { "$((Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash.ToLowerInvariant())  $_" } | Set-Content -Encoding ascii 'SHA256SUMS.txt'
} finally { Pop-Location }

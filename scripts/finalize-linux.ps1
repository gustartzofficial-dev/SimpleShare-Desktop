param(
 [Parameter(Mandatory=$true)][string]$AssetsDirectory,
 [string]$ReleaseTag='v0.5.0',
 [switch]$LinuxOnly,
 [Parameter(Mandatory=$true)][string]$SigningKeyPath
)
$ErrorActionPreference='Stop'
$releaseProjectRoot=Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $releaseProjectRoot
# This repository can use its own portable toolchain; the owner's existing E: toolchain is also supported.
$existingEnv='E:\SimpleShare-Major Update\desktop-tauri\scripts\env.ps1'
if(Test-Path -LiteralPath $existingEnv){. $existingEnv}else{. (Join-Path $PSScriptRoot 'env.ps1')}
if($env:TEMP -match '^C:') {throw 'Configure the build environment on a non-C drive first.'}
$version=(Get-Content package.json -Raw | ConvertFrom-Json).version
$release=Join-Path $releaseProjectRoot "release/v$version"
New-Item -ItemType Directory -Force -Path $release | Out-Null
$images=@(Get-ChildItem -LiteralPath $AssetsDirectory -Filter '*.AppImage' -File)
$debs=@(Get-ChildItem -LiteralPath $AssetsDirectory -Filter '*.deb' -File)
if($images.Count -ne 1 -or $debs.Count -ne 1){throw 'Choose the extracted Linux build artifact folder with one AppImage and one .deb.'}
if($images[0].Name -notlike "*_${version}_*" -or $debs[0].Name -notlike "*_${version}_*"){throw 'Linux artifacts do not match this project version.'}
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD=''
& './node_modules/.bin/tauri.cmd' signer sign --private-key-path $SigningKeyPath --app-version $version $images[0].FullName
if($LASTEXITCODE){throw 'Linux updater signing failed'}
foreach($file in @($images[0].FullName,($images[0].FullName+'.sig'),$debs[0].FullName,(Join-Path $releaseProjectRoot 'Install-SimpleShare.sh'))){Copy-Item -LiteralPath $file -Destination $release -Force}
$manifestArgs=@('scripts/release-manifest.mjs','--assets',$release,'--tag',$ReleaseTag,'--require-linux')
if($LinuxOnly){$manifestArgs+='--linux-only'}
node @manifestArgs
if($LASTEXITCODE){throw 'Release manifest generation failed'}
if($LinuxOnly){Write-Host "Linux release ready: $release"}else{Write-Host "Combined Windows + Linux release ready: $release"}

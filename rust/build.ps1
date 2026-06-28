# Build the GDExtension DLL and copy it to the Godot addons folder.
$ErrorActionPreference = "Stop"

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$cargoManifest = "$PSScriptRoot\Cargo.toml"
$srcDll = "$PSScriptRoot\target\x86_64-pc-windows-gnu\debug\pixelsim.dll"
$dstDll = "$PSScriptRoot\..\addons\pixelsim\bin\libpixelsim.windows.x86_64.debug.dll"

Write-Host "Building pixelsim GDExtension..."
cargo build --manifest-path $cargoManifest -p pixelsim

New-Item -ItemType Directory -Force -Path (Split-Path $dstDll) | Out-Null
Copy-Item -Path $srcDll -Destination $dstDll -Force

Write-Host "Copied DLL to: $dstDll"

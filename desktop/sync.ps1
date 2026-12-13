# Sync the single-file game (repo-root index.html) into desktop/dist/,
# which is what Tauri bundles (build.frontendDist = ../dist).
# Usage:  powershell -ExecutionPolicy Bypass -File desktop\sync.ps1
$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$Src = Join-Path $ScriptDir "..\index.html"
$DestDir = Join-Path $ScriptDir "dist"
$Dest = Join-Path $DestDir "index.html"

if (-not (Test-Path $Src)) {
    Write-Error "game file not found: $Src"
    exit 1
}

New-Item -ItemType Directory -Force -Path $DestDir | Out-Null
Copy-Item -Force $Src $Dest
$Bytes = (Get-Item $Dest).Length
Write-Host "synced: $Src -> $Dest ($Bytes bytes)"

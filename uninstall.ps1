#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'tile'),
    [switch]$KeepData
)

$ErrorActionPreference = 'Stop'
$exe = Join-Path $InstallDir 'tile.exe'

# A clean stop puts window borders and opacity back; killing would leave them changed.
$running = @(Get-Process tile -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    if (Test-Path $exe) {
        & $exe --quit
        $running | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue
    }
    Get-Process tile -ErrorAction SilentlyContinue | Stop-Process -Force
}

Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'tile' -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Tile.lnk') -Force -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force $InstallDir -ErrorAction SilentlyContinue

if (-not $KeepData) {
    Remove-Item -Recurse -Force (Join-Path $env:USERPROFILE '.config\aea\.tile') -ErrorAction SilentlyContinue
}

Write-Host 'Tile removed.'

#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'tile'),
    [string]$Token = $env:GH_TOKEN,
    [switch]$FromSource
)

$ErrorActionPreference = 'Stop'
$repo = 'akiciemir/tile'
$exe = Join-Path $InstallDir 'tile.exe'

# A clean stop puts window borders and opacity back; killing would leave them changed.
function Stop-Tile {
    $running = @(Get-Process tile -ErrorAction SilentlyContinue)
    if ($running.Count -eq 0) { return }
    if (Test-Path $exe) {
        & $exe --quit
        $running | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue
    }
    Get-Process tile -ErrorAction SilentlyContinue | Stop-Process -Force
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Stop-Tile

if ($FromSource) {
    $root = $PSScriptRoot
    if (-not (Test-Path (Join-Path $root 'Cargo.toml'))) {
        throw 'Cargo.toml not found next to install.ps1.'
    }
    Push-Location $root
    # Cargo reports progress on stderr, which Windows PowerShell turns into errors when output is redirected.
    $ErrorActionPreference = 'Continue'
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed.' }
    } finally {
        $ErrorActionPreference = 'Stop'
        Pop-Location
    }
    Copy-Item (Join-Path $root 'target\release\tile.exe') $exe -Force
} else {
    $headers = @{}
    if ($Token) {
        $headers.Authorization = "Bearer $Token"
    }
    $url = "https://github.com/$repo/releases/latest/download/tile.exe"
    Invoke-WebRequest -Uri $url -OutFile $exe -UseBasicParsing -Headers $headers
}

$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (-not (Test-Path $runKey)) { New-Item -Path $runKey | Out-Null }
Set-ItemProperty -Path $runKey -Name 'tile' -Value ('"' + $exe + '"')

$programs = [Environment]::GetFolderPath('Programs')
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path $programs 'Tile.lnk'))
$link.TargetPath = $exe
$link.WorkingDirectory = $InstallDir
$link.Description = 'Tiling window manager'
$link.Save()

Start-Process $exe

Write-Host "Tile installed at $exe"
Write-Host "Settings: $env:USERPROFILE\.config\aea\.tile\config.json (changes apply on save)"

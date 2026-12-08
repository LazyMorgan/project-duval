param([string]$IconPath)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($IconPath)) { $IconPath = Join-Path $PSScriptRoot 'GTA_VI_256x256.ico' }
$IconPath = [System.IO.Path]::GetFullPath($IconPath)
$launcherPath = Join-Path $PSScriptRoot 'launch-duval.bat'
if (-not (Test-Path -LiteralPath $launcherPath -PathType Leaf)) { throw "Launcher missing: $launcherPath" }
if (-not (Test-Path -LiteralPath $IconPath -PathType Leaf)) { throw "Shortcut icon missing: $IconPath" }
$desktop = [Environment]::GetFolderPath([Environment+SpecialFolder]::DesktopDirectory)
if ([string]::IsNullOrWhiteSpace($desktop)) { $desktop = Join-Path $env:USERPROFILE 'Desktop' }
if (-not (Test-Path -LiteralPath $desktop -PathType Container)) { New-Item -ItemType Directory -Path $desktop -Force | Out-Null }
$linkPath = Join-Path $desktop 'Grand Theft Auto VI.lnk'
$iconLocation = "$IconPath,0"
$refreshNeeded = -not (Test-Path -LiteralPath $linkPath -PathType Leaf)
$shell = New-Object -ComObject WScript.Shell
if (-not $refreshNeeded) {
    $old = $shell.CreateShortcut($linkPath)
    $refreshNeeded = ($old.TargetPath -ne $launcherPath) -or ($old.WorkingDirectory -ne $PSScriptRoot) -or ($old.IconLocation -ne $iconLocation)
    if (Test-Path -LiteralPath $linkPath) { $refreshNeeded = $refreshNeeded -or ((Get-Item -LiteralPath $IconPath).LastWriteTimeUtc -gt (Get-Item -LiteralPath $linkPath).LastWriteTimeUtc) }
}
$link = $shell.CreateShortcut($linkPath)
$link.TargetPath = $launcherPath
$link.WorkingDirectory = $PSScriptRoot
$link.Description = 'Project Duval community launcher for Grand Theft Auto VI'
$link.IconLocation = $iconLocation
$link.Save()
if ($refreshNeeded) {
    $refresh = Join-Path $env:SystemRoot 'System32\ie4uinit.exe'
    if (Test-Path -LiteralPath $refresh -PathType Leaf) { Start-Process -FilePath $refresh -ArgumentList '-show' -WindowStyle Hidden -Wait }
}
Write-Output "Created or verified $linkPath using $IconPath"
$ErrorActionPreference = 'Stop'
$logoPath = Join-Path $PSScriptRoot 'Grand Theft LOGO.png'
$iconPath = Join-Path $PSScriptRoot 'Grand Theft LOGO.ico'
$launcherPath = Join-Path $PSScriptRoot 'launch-duval.bat'
if (-not (Test-Path -LiteralPath $launcherPath -PathType Leaf)) { throw "Launcher missing: $launcherPath" }
if (Test-Path -LiteralPath $logoPath -PathType Leaf) {
    Add-Type -AssemblyName System.Drawing
    $source = [System.Drawing.Bitmap]::FromFile($logoPath)
    $canvas = New-Object System.Drawing.Bitmap(256, 256, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $graphics = [System.Drawing.Graphics]::FromImage($canvas)
    try {
        $graphics.Clear([System.Drawing.Color]::Transparent)
        $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $scale = [Math]::Min(256.0 / $source.Width, 256.0 / $source.Height)
        $width = [int][Math]::Round($source.Width * $scale)
        $height = [int][Math]::Round($source.Height * $scale)
        $x = [int][Math]::Floor((256 - $width) / 2.0)
        $y = [int][Math]::Floor((256 - $height) / 2.0)
        $graphics.DrawImage($source, $x, $y, $width, $height)
        $pngStream = New-Object System.IO.MemoryStream
        try {
            $canvas.Save($pngStream, [System.Drawing.Imaging.ImageFormat]::Png)
            $png = $pngStream.ToArray()
        } finally { $pngStream.Dispose() }
    } finally {
        $graphics.Dispose()
        $canvas.Dispose()
        $source.Dispose()
    }
    $file = [System.IO.File]::Create($iconPath)
    $writer = New-Object System.IO.BinaryWriter($file)
    try {
        $writer.Write([UInt16]0); $writer.Write([UInt16]1); $writer.Write([UInt16]1)
        $writer.Write([Byte]0); $writer.Write([Byte]0); $writer.Write([Byte]0); $writer.Write([Byte]0)
        $writer.Write([UInt16]1); $writer.Write([UInt16]32)
        $writer.Write([UInt32]$png.Length); $writer.Write([UInt32]22); $writer.Write([Byte[]]$png)
    } finally { $writer.Dispose(); $file.Dispose() }
} else {
    Write-Warning "Logo not found; creating the shortcut with the default icon: $logoPath"
}
$desktop = [Environment]::GetFolderPath([Environment+SpecialFolder]::DesktopDirectory)
if ([string]::IsNullOrWhiteSpace($desktop)) { $desktop = Join-Path $env:USERPROFILE 'Desktop' }
if (-not (Test-Path -LiteralPath $desktop -PathType Container)) { New-Item -ItemType Directory -Path $desktop -Force | Out-Null }
$linkPath = Join-Path $desktop 'Grand Theft Auto VI.lnk'
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($linkPath)
$link.TargetPath = $launcherPath
$link.WorkingDirectory = $PSScriptRoot
$link.Description = 'Project Duval community launcher for Grand Theft Auto VI'
if (Test-Path -LiteralPath $iconPath -PathType Leaf) { $link.IconLocation = "$iconPath,0" }
$link.Save()
Write-Output "Created $linkPath"
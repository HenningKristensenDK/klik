# Builds Klik.msix from a finished `tauri build`: klik.exe and klik-mcp.exe from
# app/src-tauri/target/release, logos from app/src-tauri/icons, the manifest in
# this folder. Unsigned: the Microsoft Store signs it. For a sideload test, sign
# a copy (docs/store/msix.md).
#
#   pwsh app/msix/pack.ps1 -Out msix-out/Klik.msix
#
# Identity values come from Partner Center (Product identity page). Until they
# are set, placeholders are used and the package is only good for a sideload test.
param(
    [string]$Out = "msix-out/Klik.msix",
    [string]$IdentityName = "PLACEHOLDER.Klik",
    [string]$Publisher = "CN=PLACEHOLDER-PUBLISHER",
    [string]$PublisherDisplayName = "Real Time Project Management",
    [string]$DisplayName = "Klik",
    [string]$Version = ""
)
$ErrorActionPreference = "Stop"
$repo = Resolve-Path (Join-Path $PSScriptRoot "../..")
$tauri = Join-Path $repo "app/src-tauri"
$release = Join-Path $tauri "target/release"

# Version X.Y.Z from tauri.conf.json becomes X.Y.Z.0 (the Store keeps the fourth part at 0).
if (-not $Version) {
    $v = (Get-Content (Join-Path $tauri "tauri.conf.json") -Raw | ConvertFrom-Json).version
    if ($v -notmatch '^\d+\.\d+\.\d+$') { throw "tauri.conf.json version '$v' is not X.Y.Z" }
    $Version = "$v.0"
}

# The Windows SDK tools; the newest installed version wins.
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*" -Directory |
    Where-Object { Test-Path (Join-Path $_.FullName "x64\makeappx.exe") } |
    Sort-Object { [version]$_.Name } | Select-Object -Last 1
if (-not $sdk) { throw "Windows SDK with makeappx.exe not found" }
$makeappx = Join-Path $sdk.FullName "x64\makeappx.exe"
$makepri = Join-Path $sdk.FullName "x64\makepri.exe"
Write-Host "Windows SDK $($sdk.Name)"

# Layout: the files exactly as they land in the install folder.
$work = Join-Path ([System.IO.Path]::GetTempPath()) "klik-msix"
$layout = Join-Path $work "layout"
Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force (Join-Path $layout "Assets") | Out-Null
foreach ($exe in "klik.exe", "klik-mcp.exe") {
    $src = Join-Path $release $exe
    if (-not (Test-Path $src)) { throw "$src missing: run tauri build first" }
    Copy-Item $src $layout
}

# Logos. The plated ones are Tauri's; the taskbar, Alt+Tab and Start list use the
# target-size icons, drawn sharp from the 512 px icon instead of scaled from 44 px.
$icons = Join-Path $tauri "icons"
foreach ($logo in "StoreLogo", "Square44x44Logo", "Square71x71Logo", "Square150x150Logo") {
    Copy-Item (Join-Path $icons "$logo.png") (Join-Path $layout "Assets")
}
Add-Type -AssemblyName System.Drawing
$big = [System.Drawing.Image]::FromFile((Join-Path $icons "icon.png"))
try {
    foreach ($size in 16, 24, 32, 48, 256) {
        $bmp = New-Object System.Drawing.Bitmap $size, $size
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.Clear([System.Drawing.Color]::Transparent)
        $g.DrawImage($big, 0, 0, $size, $size)
        $g.Dispose()
        foreach ($suffix in "targetsize-$size", "targetsize-${size}_altform-unplated") {
            $bmp.Save((Join-Path $layout "Assets\Square44x44Logo.$suffix.png"), [System.Drawing.Imaging.ImageFormat]::Png)
        }
        $bmp.Dispose()
    }
} finally {
    $big.Dispose()
}

# The manifest with the identity filled in.
function Escape-Xml([string]$s) { [System.Security.SecurityElement]::Escape($s) }
$manifest = Get-Content (Join-Path $PSScriptRoot "AppxManifest.xml") -Raw
$values = @{
    "{{IDENTITY_NAME}}"          = $IdentityName
    "{{PUBLISHER}}"              = $Publisher
    "{{PUBLISHER_DISPLAY_NAME}}" = $PublisherDisplayName
    "{{DISPLAY_NAME}}"           = $DisplayName
    "{{VERSION}}"                = $Version
}
foreach ($k in $values.Keys) { $manifest = $manifest.Replace($k, (Escape-Xml $values[$k])) }
if ($manifest -match '\{\{[A-Z_]+\}\}') { throw "Unfilled value in the manifest: $($Matches[0])" }
Set-Content (Join-Path $layout "AppxManifest.xml") $manifest -Encoding utf8NoBOM

# resources.pri, so Windows finds the target-size icons.
# makepri writes UTF-16, which reads as noise in the CI log; it is shown only on failure.
$priconfig = Join-Path $work "priconfig.xml"
$log = & $makepri createconfig /cf $priconfig /dq en-US /pv 10.0 /o 2>&1
if ($LASTEXITCODE) { $log | Out-Host; throw "makepri createconfig failed ($LASTEXITCODE)" }
$log = & $makepri new /pr $layout /cf $priconfig /mn (Join-Path $layout "AppxManifest.xml") /of (Join-Path $layout "resources.pri") /o 2>&1
if ($LASTEXITCODE) { $log | Out-Host; throw "makepri new failed ($LASTEXITCODE)" }
Write-Host "resources.pri built"

# Pack. makeappx checks the manifest against the schema while packing.
$outPath = [System.IO.Path]::GetFullPath((Join-Path (Get-Location) $Out))
New-Item -ItemType Directory -Force (Split-Path $outPath) | Out-Null
& $makeappx pack /d $layout /p $outPath /o
if ($LASTEXITCODE) { throw "makeappx pack failed ($LASTEXITCODE)" }

if ($IdentityName -like "PLACEHOLDER*" -or $Publisher -like "*PLACEHOLDER*") {
    Write-Host "::warning::Klik.msix has placeholder identity values: good for a sideload test, not for Partner Center. Set the MSIX_* repository variables (docs/store/msix.md)."
}
Write-Host "Built $outPath ($Version, $IdentityName, $Publisher)"

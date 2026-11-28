# Checks a built Klik.msix in CI (Windows runner, admin):
# 1. makeappx unpacks it and the files are there;
# 2. a copy signed with a throwaway test certificate installs (Add-AppxPackage);
# 3. the klik-mcp.exe alias answers an MCP initialize over stdio;
# 4. the package uninstalls again.
# With -SideloadOut, the test-signed copy and the certificate's public part
# (Klik-test.cer, no private key) are kept there for a sideload test on a PC.
# The private key is thrown away with the runner, so nobody can sign anything
# else with that certificate.
#
#   pwsh app/msix/smoke-test.ps1 -Msix msix-out/Klik.msix -SideloadOut sideload-out
param([Parameter(Mandatory)][string]$Msix, [string]$SideloadOut = "")
$ErrorActionPreference = "Stop"
$Msix = (Resolve-Path $Msix).Path

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*" -Directory |
    Where-Object { Test-Path (Join-Path $_.FullName "x64\makeappx.exe") } |
    Sort-Object { [version]$_.Name } | Select-Object -Last 1
$makeappx = Join-Path $sdk.FullName "x64\makeappx.exe"
$signtool = Join-Path $sdk.FullName "x64\signtool.exe"
$work = Join-Path ([System.IO.Path]::GetTempPath()) "klik-msix-test"
Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $work | Out-Null

# 1. Unpack.
$unpacked = Join-Path $work "unpacked"
& $makeappx unpack /p $Msix /d $unpacked /o
if ($LASTEXITCODE) { throw "makeappx unpack failed ($LASTEXITCODE)" }
foreach ($f in "AppxManifest.xml", "klik.exe", "klik-mcp.exe", "resources.pri", "Assets\StoreLogo.png", "Assets\Square44x44Logo.targetsize-24_altform-unplated.png") {
    if (-not (Test-Path (Join-Path $unpacked $f))) { throw "$f missing in Klik.msix" }
}
[xml]$m = Get-Content (Join-Path $unpacked "AppxManifest.xml") -Raw
$id = $m.Package.Identity
Write-Host "Unpacked: $($id.Name) $($id.Version) $($id.ProcessorArchitecture), publisher $($id.Publisher)"
if ($id.Version -notmatch '^\d+\.\d+\.\d+\.0$') { throw "Version $($id.Version) must end in .0 for the Store" }

# 2. Sign a copy with a test certificate whose subject is the package publisher, trust it, install.
$cert = New-SelfSignedCertificate -Type Custom -Subject $id.Publisher -KeyUsage DigitalSignature `
    -FriendlyName "Klik CI test" -CertStoreLocation "Cert:\CurrentUser\My" `
    -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
$pfxPass = ConvertTo-SecureString -String ([guid]::NewGuid().ToString()) -Force -AsPlainText
$pfx = Join-Path $work "test.pfx"
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $pfxPass | Out-Null
$cer = Join-Path $work "test.cer"
Export-Certificate -Cert $cert -FilePath $cer | Out-Null
Import-Certificate -FilePath $cer -CertStoreLocation "Cert:\LocalMachine\TrustedPeople" | Out-Null
$signed = Join-Path $work "Klik-test.msix"
Copy-Item $Msix $signed
$plain = [System.Net.NetworkCredential]::new("", $pfxPass).Password
& $signtool sign /fd SHA256 /f $pfx /p $plain $signed
if ($LASTEXITCODE) { throw "signtool failed ($LASTEXITCODE)" }
if ($SideloadOut) {
    New-Item -ItemType Directory -Force $SideloadOut | Out-Null
    Copy-Item $signed (Join-Path $SideloadOut "Klik-test.msix")
    Copy-Item $cer (Join-Path $SideloadOut "Klik-test.cer")
}
Add-AppxPackage -Path $signed
$pkg = Get-AppxPackage -Name $id.Name
if (-not $pkg) { throw "Klik is not installed after Add-AppxPackage" }
Write-Host "Installed $($pkg.PackageFullName) in $($pkg.InstallLocation)"

try {
    # 3. The alias Claude Code uses, and an MCP initialize through it.
    $alias = Join-Path $env:LOCALAPPDATA "Microsoft\WindowsApps\klik-mcp.exe"
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-Path $alias) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
    if (-not (Test-Path $alias)) { throw "Alias $alias was not created" }
    $psi = New-Object System.Diagnostics.ProcessStartInfo $alias
    $psi.UseShellExecute = $false
    $psi.RedirectStandardInput = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $p = [System.Diagnostics.Process]::Start($psi)
    $init = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"klik-ci","version":"1"}}}'
    $p.StandardInput.WriteLine($init)
    $p.StandardInput.Flush()
    $read = $p.StandardOutput.ReadLineAsync()
    if (-not $read.Wait(15000)) { $p.Kill(); throw "klik-mcp did not answer initialize within 15 s" }
    $answer = $read.Result
    $p.StandardInput.Close()
    if (-not $p.WaitForExit(5000)) { $p.Kill() }
    Write-Host "klik-mcp answered: $answer"
    if ($answer -notmatch '"serverInfo"') { throw "klik-mcp's answer has no serverInfo" }
} finally {
    # 4. Clean up.
    Remove-AppxPackage -Package $pkg.PackageFullName
    Remove-Item "Cert:\LocalMachine\TrustedPeople\$($cert.Thumbprint)" -ErrorAction SilentlyContinue
    Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -ErrorAction SilentlyContinue
}
Write-Host "Klik.msix: unpack, install, klik-mcp alias and uninstall all passed"

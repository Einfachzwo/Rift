#requires -Version 7.2
<#
Make a new local directory for a tested release. Provide a trusted build,
its setup and the application installed by that exact setup in a test profile.
The script does not use GitHub or create a release or tag.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$InstalledApp,
    [Parameter(Mandatory)][string]$OutDir
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
if (-not $IsWindows -or -not [Environment]::Is64BitProcess) {throw 'Use Windows x64 PowerShell.'}
$project=Split-Path -Parent $PSScriptRoot
function Get-ReleaseHash([string]$Path) {
    $item=Get-Item -LiteralPath $Path -Force
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {throw 'Unexpected file.'}
    (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Invoke-RiftCheck([string[]]$Arguments) {
    $p=Start-Process -FilePath $InstalledApp -ArgumentList $Arguments -WindowStyle Hidden -PassThru
    if (-not $p.WaitForExit(60000)) {throw "Timeout: $($Arguments[0])"}
    if ($p.ExitCode -ne 0) {throw "Failed: $($Arguments[0])"}
}
$Binary=(Get-Item -LiteralPath $Binary).FullName
$Installer=(Get-Item -LiteralPath $Installer).FullName
$InstalledApp=(Get-Item -LiteralPath $InstalledApp).FullName
$folder=Split-Path -Parent $InstalledApp
$version=(Get-Item -LiteralPath $Binary).VersionInfo.FileVersion
if ($version -cnotmatch '^\d+\.\d+\.\d+$' -or
    (Get-Item -LiteralPath $Installer).VersionInfo.FileVersion.Trim() -cne "$version.0" -or
    (Get-Item -LiteralPath $Installer).VersionInfo.ProductName.Trim() -cne 'Rift') {throw 'Unexpected product or version.'}
$setupName="Rift-$version-Setup.exe"
$updateName="Rift-$version-windows-x64"
if ((Split-Path -Leaf $Installer) -cne $setupName -or
    [IO.File]::ReadAllText("$Installer.sha256").TrimEnd() -cne ((Get-ReleaseHash $Installer)+'  '+$setupName)) {throw 'Wrong setup or checksum.'}
$hash=Get-ReleaseHash $Binary
if ($Binary -eq $InstalledApp -or (Split-Path -Leaf $InstalledApp) -ine 'Rift.exe' -or
    (Get-ReleaseHash $InstalledApp) -cne $hash -or
    [IO.File]::ReadAllText((Join-Path $folder 'Rift.id')) -cne 'Rift.GameClips.x64') {throw 'Use a separate verified test install.'}
$notes=Join-Path $PSScriptRoot "v$version.md"
$markdown=[IO.File]::ReadAllText($notes).Replace([string][char]13,'')
$title,$body=$markdown -split "\n",2
$url="https://github.com/Einfachzwo/Rift/releases/download/v$version/$setupName"
if (-not $title.StartsWith("# Rift $version · ") -or $markdown.Contains('{{') -or
    -not $body.TrimStart().StartsWith("### [Download Rift for Windows 11 x64]($url)") -or
    -not $body.Contains('## Contributors') -or -not $body.Contains('## Downloads and verification')) {throw 'Review the English release notes and download link.'}

# Verify the installed tools against the exact installer source before signing.
$iss=[IO.File]::ReadAllText((Join-Path $project 'installer/Rift.iss'))
foreach ($tool in @(@('FFExe','ffmpeg.exe'),@('ProbeExe','ffprobe.exe'))) {
    $expected=[regex]::Match($iss,'(?m)^#define '+$tool[0]+' "([0-9a-f]{64})"').Groups[1].Value
    if ((Get-ReleaseHash (Join-Path $folder ('bin/'+$tool[1]))) -cne $expected) {throw 'Unexpected video tools.'}
}
Invoke-RiftCheck @('--check-runtime')
$OutDir=[IO.Path]::GetFullPath($OutDir)
if (Test-Path -LiteralPath $OutDir) {throw 'Use a new local output directory.'}
[void][IO.Directory]::CreateDirectory($OutDir)
$setupFile=Join-Path $OutDir $setupName
[IO.File]::Copy($Installer,$setupFile,$false)
if ((Get-ReleaseHash $setupFile) -cne (Get-ReleaseHash $Installer)) {throw 'Setup copy changed.'}
$update=& "$project/New-RiftUpdate.ps1" -Exe $Binary -OutDir $OutDir
if ($update.SHA256 -cne $hash) {throw 'Signed update differs from installed build.'}
Invoke-RiftCheck @('--verify-update',('"'+$OutDir+'"'))

# Only checks performed here appear in this public report. Never include a
# machine name, local path, captured frame, external log or test profile.
$report=[ordered]@{
    version=$version
    platform='windows-x64'
    checks=[ordered]@{
        installed_app_matches_build=$true
        setup_sha256=$true
        ffmpeg_sha256=$true
        ffprobe_sha256=$true
        capture_runtime=$true
        update_signature=$true
    }
}
$utf8=[Text.UTF8Encoding]::new($false)
[IO.File]::WriteAllText((Join-Path $OutDir 'smoke-test.json'),(($report|ConvertTo-Json -Depth 4)+[char]10),$utf8)
$assets=[ordered]@{
    $setupName='Windows 11 x64 installer (recommended)'
    "$updateName.exe"='App update for Rift (Windows x64)'
    "$updateName.json"='Signed update manifest (Windows x64)'
    'smoke-test.json'='Release test results (smoke-test.json)'
}
$lines=foreach ($name in $assets.Keys) { (Get-ReleaseHash (Join-Path $OutDir $name))+'  '+$name }
$bytes=[Text.Encoding]::ASCII.GetBytes(($lines -join [char]10)+[char]10)
[IO.File]::WriteAllBytes((Join-Path $OutDir 'SHA256SUMS'),$bytes)
$key=[Security.Cryptography.CngKey]::Open('Rift.Update.Einfachzwo.v1',[Security.Cryptography.CngProvider]::MicrosoftSoftwareKeyStorageProvider)
try {
    $public=$key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    if ($key.ExportPolicy -ne 0 -or $key.IsMachineKey -or
        $key.KeyUsage -ne [Security.Cryptography.CngKeyUsages]::Signing -or
        [Convert]::ToHexString($public) -ne [IO.File]::ReadAllText((Join-Path $project 'update-public.hex')).Trim()) {
        throw 'Unexpected signing key.'
    }
    $signer=[Security.Cryptography.ECDsaCng]::new($key)
    try {
        $signature=$signer.SignData($bytes,[Security.Cryptography.HashAlgorithmName]::SHA256,
            [Security.Cryptography.DSASignatureFormat]::IeeeP1363FixedFieldConcatenation)
        [IO.File]::WriteAllBytes((Join-Path $OutDir 'SHA256SUMS.sig'),$signature)
    } finally { $signer.Dispose() }
} finally { $key.Dispose() }
$assets['SHA256SUMS']='SHA256SUMS'
$assets['SHA256SUMS.sig']='SHA256SUMS.sig'
& "$PSScriptRoot/Test-Release.ps1" -Directory $OutDir -Version $version | Out-Host
[pscustomobject]@{Tag="v$version";Title=$title.Substring(2).Trim();Body=$body.Trim();Directory=$OutDir;Assets=$assets}

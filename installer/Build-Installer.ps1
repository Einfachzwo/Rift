#requires -Version 7.2
<#
Build the per-user Windows installer. Compile only the application and an
allowlist of documentation into it. No token, signing key, workspace profile,
local clips, or locally installed third-party programs are packaged.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Compiler,
    [string]$Binary,
    [string]$Icon,
    [string]$OutDir,
    [string]$WorkDir
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows -or -not [Environment]::Is64BitProcess) {throw 'Use PowerShell 7 x64 on Windows.'}
$project=Split-Path -Parent $PSScriptRoot
$target=if ($env:CARGO_TARGET_DIR) {[IO.Path]::GetFullPath($env:CARGO_TARGET_DIR)} else {Join-Path $project 'target'}
if (-not $Binary) {$Binary=Join-Path $target 'release/rift.exe'}
if (-not $OutDir) {$OutDir=Join-Path $target 'installer'}
if (-not $WorkDir) {$WorkDir=Join-Path $target 'setup-build'}
if (-not $Icon) {
    $candidate=Get-ChildItem -LiteralPath (Join-Path $target 'release/build') -Filter 'rift.ico' -File -Recurse |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $candidate) {throw 'Missing Rift icon. Build Rift in release mode first.'}
    $Icon=$candidate.FullName
}
$Compiler=(Resolve-Path -LiteralPath $Compiler).Path
$Binary=(Resolve-Path -LiteralPath $Binary).Path
if ((Get-FileHash -LiteralPath $Compiler).Hash -ne 'E0F9F1DC32032650C6629F6DEE41EB6D20BA140E4E3C07C25D8A24F9BA781644') {throw 'Use the official Inno Setup 7.1.1 x64 compiler (ISCC.exe).'}
$info=(Get-Item -LiteralPath $Binary).VersionInfo
$version=$info.FileVersion
if ($info.ProductName -cne 'Rift' -or $version -notmatch '^\d+\.\d+\.\d+$' -or
    (Get-Content -LiteralPath "$project/Cargo.toml" -Raw) -notmatch ('(?m)^version = "'+[regex]::Escape($version)+'"\r?$')) {throw 'Build version mismatch'}
$OutDir=[IO.Directory]::CreateDirectory($OutDir).FullName
$WorkDir=[IO.Directory]::CreateDirectory($WorkDir).FullName
$destination=Join-Path $OutDir "Rift-$version-Setup.exe"
if ((Test-Path -LiteralPath $destination) -or (Test-Path -LiteralPath ($destination+'.sha256'))) {throw 'Select a new output directory to avoid overwriting a setup.'}
$stage=[IO.Directory]::CreateDirectory((Join-Path $WorkDir ([guid]::NewGuid().ToString('N')))).FullName
function Copy-BuildInput([string]$From,[string]$To) {
    $item=Get-Item -LiteralPath $From -Force
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {throw "Unexpected input $From"}
    $path=Join-Path $stage $To
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $path))
    [IO.File]::Copy($item.FullName,$path,$false)
}
Copy-BuildInput $Binary 'Rift.exe'
Copy-BuildInput $Icon 'Rift.ico'
Copy-BuildInput "$PSScriptRoot/Rift.iss" 'Rift.iss'
Copy-BuildInput "$project/Anleitung.md" 'Anleitung.md'
Copy-BuildInput "$PSScriptRoot/Guide.txt" 'Guide.txt'
'Rift.GameClips.x64' | Set-Content -LiteralPath "$stage/Rift.id" -Encoding ascii -NoNewline
& "$PSScriptRoot/New-WizardArt.ps1" -Stage $stage
& "$PSScriptRoot/Collect-Notices.ps1" -Stage $stage -Cache $WorkDir

# The paths below are local to the compiler's isolated staging directory.
# Inno verifies each external source again as it streams into the install.
$lines=[Collections.Generic.List[string]]::new()
$checks=[Collections.Generic.List[string]]::new()
$seen=@{}
function Add-CaptureFile([string]$Name,[string]$Hash) {
    if ($Name -notmatch '^[a-z0-9][a-z0-9._/-]*$' -or $Name.Contains('..') -or $Name.Contains('//') -or $seen.ContainsKey($Name)) {throw "Unexpected capture path: $Name"}
    $seen[$Name]=$true
    $relative=$Name.Replace('/','\')
    $dir=[IO.Path]::GetDirectoryName($relative)
    $lines.Add(('Source: "{{tmp}}\obs\{0}"; DestDir: "{{app}}\capture\{1}"; Hash: "{2}"; Flags: external ignoreversion; Check: InstallCapture' -f $relative,$dir,$Hash))
    $checks.Add("  if not MatchesFile(ExpandConstant('{app}\capture\$relative'), '$Hash') then Exit;")
}
foreach ($record in Get-Content -LiteralPath "$project/capture.sha256") {
    if ($record -cnotmatch '^([0-9a-f]{64})  (.+)$') {throw 'Malformed capture manifest'}
    Add-CaptureFile $Matches[2] $Matches[1]
}
if ($seen.Count -ne 44) {throw 'Review the pinned OBS version before changing the capture file list.'}
$lines | Set-Content -LiteralPath "$stage/CaptureFiles.iss" -Encoding utf8BOM
$checks | Set-Content -LiteralPath "$stage/CaptureCheck.iss" -Encoding utf8BOM
$settings=@(
    ('#define AppVersion "'+$version+'"'),
    ('#define AppSha "'+(Get-FileHash -LiteralPath "$stage/Rift.exe").Hash.ToLowerInvariant()+'"')
)
$settings | Set-Content -LiteralPath "$stage/Version.iss" -Encoding utf8BOM
& $Compiler --quiet --no-ide-signtools "--output-dir=$stage" "$stage/Rift.iss"
if ($LASTEXITCODE -ne 0) {throw "Inno Setup compile failed in $stage"}
$setup=Join-Path $stage "Rift-$version-Setup.exe"
$sha=(Get-FileHash -LiteralPath $setup).Hash.ToLowerInvariant()
[IO.File]::Copy($setup,$destination,$false)
if ((Get-FileHash -LiteralPath $destination).Hash -ne $sha){throw 'Setup file mismatch'}
[IO.File]::WriteAllText(($destination+'.sha256'),($sha+'  '+[IO.Path]::GetFileName($destination)+[char]10),[Text.Encoding]::ASCII)
[pscustomobject]@{Version=$version;Path=$destination;Bytes=(Get-Item -LiteralPath $destination).Length;SHA256=$sha;Stage=$stage}

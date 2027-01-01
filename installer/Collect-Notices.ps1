#requires -Version 7.2
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Stage,[Parameter(Mandatory)][string]$Cache)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$project=Split-Path -Parent $PSScriptRoot
$license=Join-Path $project 'Lizenzen'
$destination=Join-Path $Stage 'Lizenzen'
# Only pinned documentation in this source checkout is eligible. A stray file
# in the developer's output folder must never enter a friend's installer.
$all=Get-ChildItem -LiteralPath $license -Force -Recurse
if ($all | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }) {throw 'Links in notices are not allowed.'}
foreach ($item in $all | Where-Object {-not $_.PSIsContainer}) {
    $relative=[IO.Path]::GetRelativePath($license,$item.FullName)
    if ($relative -notmatch '^(OBS|FFmpeg|FFmpeg-CLI|curl|zlib|obs-deps)\\|^(HINWEISE\.md|OBS-COPYING\.txt)$') {throw "Unexpected file $relative"}
    if ($item.Length -gt 2MB -or [IO.File]::ReadAllBytes($item.FullName).Contains([byte]0)) {throw "Unexpected binary notice $relative"}
    $output=Join-Path $destination $relative
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $output))
    [IO.File]::Copy($item.FullName,$output,$false)
}
if (@($all | Where-Object {-not $_.PSIsContainer}).Count -ne 75) {throw 'Review license file list.'}
$mit=Join-Path $Cache 'webview2-rs-edc2caf-LICENSE'
if (-not (Test-Path -LiteralPath $mit)) {
    Invoke-WebRequest -Uri 'https://raw.githubusercontent.com/wravery/webview2-rs/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE' -OutFile $mit -TimeoutSec 30
}
if ((Get-FileHash -LiteralPath $mit).Hash -ne '0DCF41516E608BBCB6CDC5229FEB7B86FE4A643B85E7DF251133C93408FDAC73') {throw 'WebView2 Rust license mismatch'}
Push-Location -LiteralPath $project
try {
    $metadata=cargo metadata --locked --offline --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) {throw 'Local Cargo package metadata missing.'}
    $list=cargo tree --locked --offline --prefix none --target x86_64-pc-windows-msvc --edges normal --format '{p}'
    if ($LASTEXITCODE) {throw 'Cannot determine Windows runtime dependencies.'}
} finally {Pop-Location}
$dependencies=@($list | ForEach-Object { $_ -replace ' \(\*\)$','' -replace ' \(proc-macro\)$','' } | Where-Object {$_ -notlike 'rift v*'} | Sort-Object -Unique)
$notices=[Text.StringBuilder]::new()
[void]$notices.AppendLine('Rift · Rust dependencies for Windows x64')
[void]$notices.AppendLine('This setup uses Inno Setup by Jordan Russell and Martijn Laan (https://jrsoftware.org/).')
foreach ($id in $dependencies) {
    $pkg=@($metadata.packages | Where-Object {"$($_.name) v$($_.version)" -ceq $id})
    if ($pkg.Count -ne 1 -or $pkg[0].source -notlike 'registry+*') {throw "Unexpected package $id"}
    $p=$pkg[0]
    $dir=Split-Path -Parent $p.manifest_path
    $files=@(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(COPYING|LICENSE|UNLICENSE|NOTICE|LICENCE)' | Sort-Object Name)
    if (($p.name -in @('webview2-com','webview2-com-sys') -and $p.version -eq '0.39.1') -or
        ($p.name -eq 'webview2-com-macros' -and $p.version -eq '0.8.1')) { $files=@(Get-Item -LiteralPath $mit) }
    if ($files.Count -eq 0) {throw "No license found for $id"}
    [void]$notices.AppendLine().AppendLine(('='*68)).AppendLine($id+' · '+$p.license)
    [void]$notices.AppendLine("https://crates.io/crates/$($p.name)/$($p.version)")
    foreach ($file in $files) {
        $body=[IO.File]::ReadAllText($file.FullName)
        if ($body.Contains([char]0)) {throw "Invalid notice for $id"}
        [void]$notices.AppendLine().AppendLine($file.Name).AppendLine($body)
    }
}
[IO.File]::WriteAllText((Join-Path $destination 'Rust.txt'),$notices.ToString(),[Text.UTF8Encoding]::new($true))
Write-Host "Included upstream notices for $($dependencies.Count) Rust packages."

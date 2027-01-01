#requires -Version 7.2
<#
Build the public Windows binary without embedding the builder's profile path.
Run cargo fetch --locked first. This command never signs or uploads files.
#>
[CmdletBinding()]
param([string]$TargetDir, [switch]$Test)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
if (-not $IsWindows -or -not [Environment]::Is64BitProcess) {throw 'Use Windows x64 PowerShell.'}
$project=Split-Path -Parent $PSScriptRoot
if (-not $TargetDir) { $TargetDir=Join-Path $project 'target/public' }
$TargetDir=[IO.Path]::GetFullPath($TargetDir)
$oldTarget=$env:CARGO_TARGET_DIR
$oldFlags=$env:CARGO_ENCODED_RUSTFLAGS
if ($oldFlags -or $env:RUSTFLAGS) {throw 'Use a shell without custom Rust flags for release builds.'}
$homeDir=[Environment]::GetFolderPath('UserProfile')
$cargoHome=if ($env:CARGO_HOME) {[IO.Path]::GetFullPath($env:CARGO_HOME)} else {Join-Path $homeDir '.cargo'}
$prefixes=[ordered]@{}
$prefixes[$homeDir]='/build'
$prefixes[$cargoHome]='/cargo'
$prefixes[$project]='/rift'
$prefixes[$TargetDir]='/target'
$flags=foreach ($path in $prefixes.Keys) {
    "--remap-path-prefix=$path=$($prefixes[$path])"
    "--remap-path-prefix=$($path.Replace('\','/'))=$($prefixes[$path])"
}
Push-Location -LiteralPath $project
try {
    $env:CARGO_TARGET_DIR=$TargetDir
    $env:CARGO_ENCODED_RUSTFLAGS=$flags -join [char]31
    & cargo build --locked --offline --release
    if ($LASTEXITCODE) {throw 'Build failed.'}
    $exe=Join-Path $TargetDir 'release/rift.exe'
    $bytes=[IO.File]::ReadAllBytes($exe)
    foreach ($text in @([Text.Encoding]::ASCII.GetString($bytes),[Text.Encoding]::Unicode.GetString($bytes),
        [Text.Encoding]::Unicode.GetString($bytes,1,$bytes.Length-1),[Text.Encoding]::UTF8.GetString($bytes))) {
        if ($text -match '[a-z]:[\\/]users[\\/]') {throw 'A Windows user path remains in the binary.'}
        foreach ($path in $prefixes.Keys) {
            if ($text.Replace('/','\').Contains($path,[StringComparison]::OrdinalIgnoreCase)) {throw 'Local build path in executable.'}
        }
    }
    if ($Test) {
        & cargo test --locked --offline --release
        if ($LASTEXITCODE) {throw 'Test suite failed.'}
    }
    [pscustomobject]@{Binary=$exe;Version=(Get-Item -LiteralPath $exe).VersionInfo.FileVersion;SHA256=(Get-FileHash -LiteralPath $exe).Hash}
} finally {
    $env:CARGO_TARGET_DIR=$oldTarget
    $env:CARGO_ENCODED_RUSTFLAGS=$oldFlags
    Pop-Location
}

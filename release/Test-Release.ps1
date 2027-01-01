#requires -Version 7.2
<#
Check a detached Rift release signature and all four listed files.
-SetupOnly requires just the installer and both checksum files. No downloads,
private key, installation or execution of downloaded files are involved.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Directory,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [switch]$SetupOnly
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
if (-not $IsWindows) {throw 'Use PowerShell on Windows.'}
$directoryPath=(Get-Item -LiteralPath $Directory).FullName
$project=Split-Path -Parent $PSScriptRoot
$blob=[Convert]::FromHexString([IO.File]::ReadAllText((Join-Path $project 'update-public.hex')).Trim())
if ($blob.Length -ne 72 -or [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($blob)) -ne
    '301db250cb38e0a08ef741cf4e5e328258f4f9d1a71ec780511acd761e55230b') {throw 'Unexpected verification key.'}
function Get-ReleaseInput([string]$Leaf,[long]$Limit) {
    $file=Get-Item -LiteralPath (Join-Path $directoryPath $Leaf) -Force
    if ($file.PSIsContainer -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $file.Length -lt 1 -or $file.Length -gt $Limit) {throw "Unexpected file: $Leaf"}
    $file.FullName
}
$list=[IO.File]::ReadAllBytes((Get-ReleaseInput 'SHA256SUMS' 4096))
$sig=[IO.File]::ReadAllBytes((Get-ReleaseInput 'SHA256SUMS.sig' 64))
$publicKey=[Security.Cryptography.CngKey]::Import($blob,[Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
try {
    $verifier=[Security.Cryptography.ECDsaCng]::new($publicKey)
    try {
        $ok=$verifier.VerifyData($list,$sig,[Security.Cryptography.HashAlgorithmName]::SHA256,
            [Security.Cryptography.DSASignatureFormat]::IeeeP1363FixedFieldConcatenation)
        if (-not $ok) {throw 'Invalid SHA256SUMS signature.'}
    } finally { $verifier.Dispose() }
} finally { $publicKey.Dispose() }

$setup="Rift-$Version-Setup.exe"
$names=@($setup,"Rift-$Version-windows-x64.exe","Rift-$Version-windows-x64.json",'smoke-test.json')
$records=[Text.Encoding]::ASCII.GetString($list).Split([char]10)
if ($records.Count -ne ($names.Count+1) -or $records[-1] -cne '') {throw 'Invalid checksum list.'}
for ($i=0; $i -lt $names.Count; $i++) {
    $name=$names[$i]
    if ($records[$i] -cnotmatch '^([0-9a-f]{64})  ([a-zA-Z0-9.-]+)$' -or $Matches[2] -cne $name) {
        throw 'Unexpected version or entry in checksum list.'
    }
    $expected=$Matches[1]
    if ($SetupOnly -and $name -cne $setup) {continue}
    $file=Get-ReleaseInput $name 128MB
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $expected) {throw "Checksum mismatch: $name"}
    Write-Output "Verified $name"
}

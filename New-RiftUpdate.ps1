#requires -Version 7.2
<#
Create the publisher's per-user CNG key once, or sign a local, tested Windows
build for a future release. Never export private material or publish anything.
#>
[CmdletBinding(DefaultParameterSetName='Sign')]
param(
    [Parameter(Mandatory,ParameterSetName='Init')][switch]$InitializeKey,
    [Parameter(Mandatory,ParameterSetName='Sign')][string]$Exe,
    [Parameter(Mandatory,ParameterSetName='Sign')][string]$OutDir
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
if (-not $IsWindows -or -not [Environment]::Is64BitProcess) { throw 'Use x64 PowerShell on Windows' }

$keyName='Rift.Update.Einfachzwo.v1'
$provider=[Security.Cryptography.CngProvider]::MicrosoftSoftwareKeyStorageProvider
$publicPath=Join-Path $PSScriptRoot 'update-public.hex'
$exists=[Security.Cryptography.CngKey]::Exists($keyName,$provider)
if ($InitializeKey -and (Test-Path -LiteralPath $publicPath)) {throw 'Public key already pinned. Refusing to replace it.'}
if (-not $exists) {
    if (-not $InitializeKey) { throw 'Publisher key not found for this Windows user' }
    $options=[Security.Cryptography.CngKeyCreationParameters]::new()
    $options.Provider=$provider
    $options.ExportPolicy=[Security.Cryptography.CngExportPolicies]::None
    $options.KeyUsage=[Security.Cryptography.CngKeyUsages]::Signing
    $key=[Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256,$keyName,$options)
} else {
    $key=[Security.Cryptography.CngKey]::Open($keyName,$provider)
}
function Get-LowerHex([byte[]]$Bytes) { [Convert]::ToHexString($Bytes).ToLowerInvariant() }
function Get-HashHex([byte[]]$Bytes) { Get-LowerHex ([Security.Cryptography.SHA256]::HashData($Bytes)) }
function Write-NewFile([string]$Path,[byte[]]$Bytes) {
    $file=[IO.File]::Open($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try { $file.Write($Bytes,0,$Bytes.Length); $file.Flush($true) } finally { $file.Dispose() }
}
try {
    if ($key.IsMachineKey -or $key.ExportPolicy -ne 0 -or $key.KeyUsage -ne [Security.Cryptography.CngKeyUsages]::Signing -or $key.Algorithm.Algorithm -ne 'ECDSA_P256') {throw 'Unexpected signing key policy'}
    $blob=$key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    $public=Get-LowerHex $blob
    if ($blob.Length -ne 72 -or -not $public.StartsWith('4543533120000000')) {throw 'Invalid P-256 public key'}
    if ($InitializeKey) {
        Write-NewFile $publicPath ([Text.Encoding]::ASCII.GetBytes($public+[char]10))
        [pscustomobject]@{PublicKeyFile=$publicPath; PublicFingerprint=(Get-HashHex $blob); ExportPolicy=$key.ExportPolicy; MachineKey=$key.IsMachineKey}
        return
    }
    if ([IO.File]::ReadAllText($publicPath).Trim() -cne $public) {throw 'Local private key does not match the repository public key'}
    $source=Get-Item -LiteralPath $Exe
    if ($source.Length -gt 32MB -or $source.Length -lt 4096 -or ($source.Attributes -band [IO.FileAttributes]::ReparsePoint)) {throw 'Invalid binary'}
    $out=(Get-Item -LiteralPath $OutDir).FullName
    $info=$source.VersionInfo
    $version=$info.FileVersion
    if ($info.ProductName -cne 'Rift' -or $version -cnotmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') {throw 'Expected versioned Rift executable'}
    $config=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'Cargo.toml') -Raw
    if ($config -cnotmatch '(?m)^version = "([0-9.]+)"\r?$' -or $Matches[1] -cne $version) {throw 'Source and binary versions differ'}
    $base="Rift-$version-windows-x64"
    $target=Join-Path $out "$base.exe"
    $manifest=Join-Path $out "$base.json"
    if ((Test-Path -LiteralPath $target) -or (Test-Path -LiteralPath $manifest)) {throw 'Output already exists'}
    $bytes=[IO.File]::ReadAllBytes($source.FullName)
    $pe=[BitConverter]::ToInt32($bytes,60)
    if ($pe -lt 64 -or $pe -gt $bytes.Length-26 -or [BitConverter]::ToUInt32($bytes,$pe) -ne 17744 -or [BitConverter]::ToUInt16($bytes,$pe+4) -ne 0x8664) {throw 'Expected Windows x64'}
    $hash=Get-HashHex $bytes
    $runtime=Get-HashHex ([IO.File]::ReadAllBytes((Join-Path $PSScriptRoot 'capture.sha256')))
    $size=$bytes.Length
    $message=(@('Rift update v1','Einfachzwo/Rift','windows-x64',$version,$size,$hash,$runtime,'') -join [char]10)
    $payload=[Text.Encoding]::ASCII.GetBytes($message)
    $algorithm=[Security.Cryptography.HashAlgorithmName]::SHA256
    $format=[Security.Cryptography.DSASignatureFormat]::IeeeP1363FixedFieldConcatenation
    $signer=[Security.Cryptography.ECDsaCng]::new($key)
    try {
        $raw=$signer.SignData($payload,$algorithm,$format)
        if ($raw.Length -ne 64 -or -not $signer.VerifyData($payload,$raw,$algorithm,$format)) {throw 'Signature check failed'}
    } finally { $signer.Dispose() }
    $metadata=[ordered]@{format=1;version=$version;size=$size;sha256=$hash;capture=$runtime;signature=(Get-LowerHex $raw)}
    Write-NewFile $target $bytes
    Write-NewFile $manifest ([Text.Encoding]::UTF8.GetBytes((ConvertTo-Json $metadata -Compress)+[char]10))
    if ((Get-FileHash -LiteralPath $target).Hash -ne $hash) {throw 'File verification failed'}
    [pscustomobject]@{Version=$version;Binary=$target;Manifest=$manifest;SHA256=$hash}
} finally { $key.Dispose() }

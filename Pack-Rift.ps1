#requires -Version 7.0
<#
Build private test archives from a staged Rift release. Inputs are explicitly
selected. Never add a running user's Clips, settings, test profiles or logs.
#>
[CmdletBinding()]
param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot),
    [string]$OutDir = $Root,
    [ValidateSet('Compact','Portable','Both')][string]$Variant='Both'
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$Root=(Resolve-Path -LiteralPath $Root).Path
$OutDir=(Resolve-Path -LiteralPath $OutDir).Path
$version=(Get-Item -LiteralPath (Join-Path $Root 'Rift.exe')).VersionInfo.FileVersion
if ($version -notmatch '^\d+\.\d+\.\d+$') {throw 'Expected versioned release'}
$common = [Collections.Generic.List[string]]::new()
foreach ($item in @('Rift.exe','Anleitung.md','Fortschritt.md','Quellcode/README.md','Quellcode/TESTS.md',
    'Quellcode/Prepare-CaptureRuntime.ps1','Quellcode/Pack-Rift.ps1','Quellcode/build.rs',
    'Quellcode/Cargo.lock','Quellcode/Cargo.toml','Quellcode/capture.sha256',
    'Quellcode/update-public.hex','Quellcode/New-RiftUpdate.ps1')) {
    $common.Add($item)
}
foreach($file in Get-ChildItem -LiteralPath (Join-Path $Root 'Quellcode/src') -File | Sort-Object Name) {
    if($file.Extension -in '.rs','.html','.js','.css') { $common.Add('Quellcode/src/'+$file.Name) }
}
foreach($line in Get-Content -LiteralPath (Join-Path $Root 'Quellcode/capture.sha256')){
    if ($line -notmatch '^([a-f0-9]{64})  ([a-z0-9/_\-.]+)$') {throw 'Invalid capture entry'}
    $expected=$Matches[1]
    $key='capture/'+$Matches[2]
    if ($key.Contains('..') -or (Get-FileHash -LiteralPath (Join-Path $Root $key)).Hash -ne $expected) {
        throw "Unexpected runtime component $key"
    }
    $common.Add($key)
}
$cli = [ordered]@{
    'bin/ffmpeg.exe'='589E50B766D251AFDF181DD664D40BD94407E200B019989FD7468C7D118A28D0'
    'bin/ffprobe.exe'='02264DFA4F56BAAA31E443ECE8AA16D397F6B008200E7FD184D22B9009E75FD3'
}
$notices=@(Get-ChildItem -LiteralPath (Join-Path $Root 'Lizenzen') -File -Recurse | Sort-Object FullName | ForEach-Object {
    [IO.Path]::GetRelativePath($Root,$_.FullName).Replace('\','/')
})
if('Lizenzen/OBS/COPYING' -notin $notices -or 'Lizenzen/HINWEISE.md' -notin $notices) {throw 'Missing notices'}
foreach ($name in @('Compact','Portable')){
    if ($Variant -ne 'Both' -and $name -ne $Variant){continue}
    $list=[Collections.Generic.List[string]]::new()
    $list.AddRange($common)
    foreach($notice in $notices) {
        if($name -eq 'Portable' -or $notice -notlike 'Lizenzen/FFmpeg-CLI/*'){ $list.Add($notice) }
    }
    if ($name -eq 'Portable') {
        if ('Lizenzen/FFmpeg-CLI/LICENSE' -notin $notices){throw 'Missing FFmpeg notices'}
        foreach($key in $cli.Keys){
            if((Get-FileHash -LiteralPath (Join-Path $Root $key)).Hash -ne $cli[$key]){throw "Unexpected CLI build $key"}
            $list.Add($key)
        }
    }
    $target=Join-Path $OutDir "Rift-$version-$name.zip"
    if (Test-Path -LiteralPath $target){throw "Archive already exists: $target"}
    $temp=Join-Path $OutDir ('.rift-'+[Guid]::NewGuid().ToString('N')+'.tmp')
    $hashes=@{}
    $zip=[IO.Compression.ZipFile]::Open($temp,[IO.Compression.ZipArchiveMode]::Create)
    try{
        foreach ($file in $list){
            if ($hashes.ContainsKey($file) -or $file.Contains('..') -or $file.StartsWith('/') -or $file.Contains(':')){throw 'Invalid file'}
            $path=Join-Path $Root $file
            if ((Get-Item -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Unexpected link $file"}
            $hashes[$file]=(Get-FileHash -LiteralPath $path).Hash
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$path,$file,[IO.Compression.CompressionLevel]::Optimal)
        }
    }finally{$zip.Dispose()}
    $zip=[IO.Compression.ZipFile]::OpenRead($temp)
    try{
        if ($zip.Entries.Count -ne $list.Count){throw 'Entry count mismatch'}
        foreach ($entry in $zip.Entries){
            $stream=$entry.Open()
            try { $actual=(Get-FileHash -InputStream $stream).Hash } finally { $stream.Dispose() }
            if ($hashes[$entry.FullName] -ne $actual){throw "Bad entry $($entry.FullName)"}
            $hashes.Remove($entry.FullName)
        }
        if ($hashes.Count){throw 'Missing content'}
    }finally{$zip.Dispose()}
    [IO.File]::Move($temp,$target)
    [pscustomobject]@{Package=$name;Entries=$list.Count;Bytes=(Get-Item -LiteralPath $target).Length;SHA256=(Get-FileHash -LiteralPath $target).Hash}
}

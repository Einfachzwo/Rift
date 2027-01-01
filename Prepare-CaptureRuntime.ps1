#requires -Version 7.0
<#
.SYNOPSIS
Prepare the Windows x64 OBS 33.0.3 game capture components for Rift.
.DESCRIPTION
Source points at an existing unmodified installation. Destination must be
a new directory with an existing parent. This script never runs OBS, registers
components, changes profiles, copies system DLLs or removes existing files.
The digest allowlist locks the component set to the audited 33.0.3 x64 build.
A different upstream build requires a new dependency and provenance review.
#>
[CmdletBinding()]
param(
    [string]$Source = 'C:\Program Files\obs-studio',
    [string]$Destination = (Join-Path $PSScriptRoot 'runtime25')
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or ![Environment]::Is64BitProcess) { throw 'Use 64-bit PowerShell 7 on Windows.' }

function Resolve-LocalDirectoryName([string]$Path) {
    if ([string]::IsNullOrWhiteSpace($Path)) { throw 'An explicit path is required.' }
    $full=[IO.Path]::GetFullPath($Path, $PWD.ProviderPath)
    if ($full -notmatch '^[a-zA-Z]:\\[^:]+$') { throw "Expected a local directory: $Path" }
    return $full.TrimEnd('\')
}

function Assert-PlainPath([string]$Path) {
    $current=$Path
    do {
        $attributes=[IO.File]::GetAttributes($current)
        if (($attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "Refusing reparse point: $current" }
        $current=[IO.Path]::GetDirectoryName($current)
    } while ($current)
}

function Get-ImageImports([string]$Path) {
    # PE32+ import table and RVA-based delay-load table. Never load the DLL.
    $b=[IO.File]::ReadAllBytes($Path)
    function Get-U16([int]$At) { [BitConverter]::ToUInt16($b,$At) }
    function Get-U32([int]$At) { [BitConverter]::ToUInt32($b,$At) }
    $pe=Get-U32 60
    $opt=$pe+24
    if ((Get-U16 0) -ne 0x5a4d -or (Get-U32 $pe) -ne 0x4550 -or (Get-U16 ($pe+4)) -ne 0x8664 -or (Get-U16 $opt) -ne 0x20b) { throw "Expected x64 PE file: $Path" }
    $sectionTable=$opt+(Get-U16 ($pe+20))
    $sectionCount=Get-U16 ($pe+6)
    function Get-ImageOffset([long]$Rva) {
        for ($i=0; $i -lt $sectionCount; $i++) {
            $s=$sectionTable+40*$i
            $delta=$Rva-(Get-U32 ($s+12))
            if ($delta -ge 0 -and $delta -lt (Get-U32 ($s+16))) {
                return [int]((Get-U32 ($s+20))+$delta)
            }
        }
        throw "Unmapped RVA: $Path"
    }
    foreach ($table in 1,13) {
        if ((Get-U32 ($opt+108)) -le $table) { continue }
        $rva=Get-U32 ($opt+112+8*$table)
        if ($rva -eq 0) { continue }
        $size=Get-U32 ($opt+116+8*$table)
        $first=Get-ImageOffset $rva
        $stride=if ($table -eq 1) { 20 } else { 32 }
        $nameOffset=if ($table -eq 1) { 12 } else { 4 }
        for ($entry=$first; $entry -lt $first+$size; $entry+=$stride) {
            $nameRva=Get-U32 ($entry+$nameOffset)
            if (!$nameRva) { break }
            if ($table -eq 13 -and ((Get-U32 $entry) -band 1) -eq 0) { throw "Non-RVA delay-load import: $Path" }
            $start=Get-ImageOffset $nameRva
            $end=[Array]::IndexOf($b,[byte]0,$start)
            if ($end -le $start -or $end-$start -gt 260) { throw "Invalid import name: $Path" }
            $name=[Text.Encoding]::ASCII.GetString($b,$start,$end-$start)
            if ($name -notmatch '^[a-zA-Z0-9._-]+\.dll$') { throw "Invalid DLL import: $name" }
            $name.ToLowerInvariant()
        }
    }
}

# The three primary DLLs are loaded explicitly. libobs-winrt is referenced
# dynamically by the installed OBS binaries. The remaining vendor DLLs are
# reached via regular or delayed imports. Only x64 module data is included.
$manifest=@'
4AA1EFD403D8C61A54C2E72D04C9B94DAD9D53F0D96CD5D6E61B2FC218B67F0F  bin\64bit\obs.dll
7A7BC8E5B34FA025C39FB371C3F14B2A10EA40D146BB40D220AFECE685421AFF  bin\64bit\libobs-d3d11.dll
11D66A6D7C45069C8F0A148FB9EFF0DDFEF3E766F82496CCB62AA83DF22AB63D  bin\64bit\libobs-winrt.dll
60D290D15C071E06E34525905EBD83A85F666C8DFAB5DCBB78D54CA06A611FE2  bin\64bit\libcurl.dll
F33398FCCFC88C3CE6C1432282C696CE3DC53DD37AB67D94664E36D90881A959  bin\64bit\avcodec-62.dll
7F4880D095C17676E31BEBBC741C66291799C011E2E417B98078E05359E792EE  bin\64bit\avformat-62.dll
5FE631BD6B7D1031B58C10CDA3453EFAC2C19BF2D504D7296011AF9B3161897B  bin\64bit\avutil-60.dll
80A4E580B67FD2C4367458691049DEA21B684BB45BB7475D9D7F6A0FBF79447E  bin\64bit\swscale-9.dll
8C08FEB5FBA01D9F2EE3A105DF5ED771811C72629AD68A6CFF0301ED3AA186AA  bin\64bit\swresample-6.dll
394B5996DC19E78FD10FA1B47D131C5791FAD3E455DA2CDE8A2A3360A17AE71C  bin\64bit\zlib.dll
02D181FDE6BEDAF9E740F10CD6D89EE9E5758844E7F3AF19E6C203112E92A3F2  bin\64bit\w32-pthreads.dll
2ECE01D406A7349A73B14F14F8107893A4BF146856C7A715DD365B6360970D45  bin\64bit\libx264-164.dll
A5687046579D3246145E4A13248B7C98FC1D407E7ACD2ABB20FD40998BEB6097  bin\64bit\srt.dll
577B49C650D6D81242C444AC0BA39073D23AA74EB3BEA9BE18DB3D37E6856F8B  bin\64bit\librist.dll
CE219A2E991E4273563F20E3E3061F84C9692D65689FD71E4B8DF1A5D5C2A49D  core\win-capture\win-capture.dll
67EA59EE82B8F8BBCEEB5B06EAF247DC8E36BB74123407B53AA44A10247C34C6  core\win-capture\data\compatibility.json
46AA1BD9B246D5165A27B597B791B3B6D5E8BF6A1B4008F510BC9995CCCEBDAC  core\win-capture\data\get-graphics-offsets64.exe
1261CF476829354A3831E97BC77B9AF6A1340832E3ED4E079DC2B98B79857D2A  core\win-capture\data\graphics-hook64.dll
4ECC338F9232817F19A3F0228BD3DE4FB8BDDABFFA65A94B9227C02A1545BB0D  core\win-capture\data\inject-helper64.exe
AEA3DAAAAFD45271EC4AC12BA20E7416ED6120B47807662CF6AF32FA67F37D78  core\win-capture\data\package.json
1926AA49F72B7C99BD69C0FF67A8F15A20384156591554357E2D58B7F645F368  core\win-capture\data\locale\en-US.ini
96AD2925C75BE1D114D0DEDCFACC005A936DEDF1AD8B5E91946D21B58C018DF4  core\win-capture\data\schema\compatibility-schema-v1.json
524437ADDBDA00D3A64413B639847211054905A959786A4A5609FCBBB1F101F5  core\win-capture\data\schema\package-schema.json
3BF632F2AB2056CCAF74C1F56A34CADD5B29812CDB7CF967BF3E53757540CAA8  data\libobs\area.effect
A962B315CD03C3149DEDBFD128F5563CB6DF669DDE198A7632DE76C86E93C055  data\libobs\bicubic_scale.effect
EEBFD026DE29E8ECF62D90AE9646ECDD55FF2731CBCC366B47B5353C85965FA0  data\libobs\bilinear_lowres_scale.effect
5FE89AF99F707429BAE0985B65B93473547513EDC5F83C43738CA09CE3D0EEBE  data\libobs\color.effect
45325B60C89C13FAEFD0533F34EEA048AD7EFB07C68EC5104F6B1F2EA44B615B  data\libobs\default_rect.effect
707EF4C3B382BF55A250BCDF5B3A3A6E02979BD6E39B7F6DB9DD85FD06CB0CAF  data\libobs\default.effect
9C1735216BC3268791F711F821C935A8DE3FDEA0559D4031658050F6EE38221F  data\libobs\deinterlace_base.effect
A3D8C06245411E3E7A9F1BF0E185848DE8A542A16E42B7EECBF6CCDC4986445A  data\libobs\deinterlace_blend_2x.effect
7CDD736089D0034B62FACFE17EC71DF6C347AEDD729E75C80F3842D50FACAB9C  data\libobs\deinterlace_blend.effect
A67FA144B413473506C05EA923ADF62216D0CA9BCF2457861ED6987A58DE8283  data\libobs\deinterlace_discard_2x.effect
E3F8E4F257CB18815F4E25493D3E385C2A7CB3D940556DD9C5D662561F7D08E9  data\libobs\deinterlace_discard.effect
3F8565706207A1BB0CA672444DC47525C6B7ADC55C5A90A0BCB4044322D56A10  data\libobs\deinterlace_linear_2x.effect
555E40CB29F9DC7CAB478D55A1717468835DFDEA7236D297F829C50AD366BD8D  data\libobs\deinterlace_linear.effect
AB376F38A814ED99C92133AABF430D9D7B52675BC5439813007A7C2AEAC960AC  data\libobs\deinterlace_yadif_2x.effect
E627A3007DA2A896EFDC38D6FA7BE98A49446CC6B109D6AE0BB0F8F8A55E280D  data\libobs\deinterlace_yadif.effect
A11DD9A6D6924BFFE8EAAF52B31354F5714418332A046C8A1A922BC6BA5D5A07  data\libobs\format_conversion.effect
1219F404147DE1E0D97E489F7E05477B9CE08E0705B53DBBC3DEF036FACE9EC9  data\libobs\lanczos_scale.effect
CA56AFB3EF6D174DF1D5C7286EB5CEB98063D792B377285B6BE0D9421C312BF8  data\libobs\opaque.effect
3E299B84421F31B1E088E1BDC2325A69917A85BF3EB3D8D0D8EC7FAE93EC5600  data\libobs\premultiplied_alpha.effect
CF0A3D164891BC27DD525C3D1530721697892CADD8773D7067DFCC40B1F53194  data\libobs\repeat.effect
8785767DDD87A2BE6F7F29FB7C3C2FD71816B0CD120CE2535CEB0C3E575A49AB  data\libobs\solid.effect
'@

$src=Resolve-LocalDirectoryName $Source
$dest=Resolve-LocalDirectoryName $Destination
$parent=[IO.Path]::GetDirectoryName($dest)
if (![IO.Directory]::Exists($src) -or ![IO.Directory]::Exists($parent)) { throw 'Missing source or destination parent.' }
Assert-PlainPath $src
Assert-PlainPath $parent
if ($dest.Equals($src,[StringComparison]::OrdinalIgnoreCase) -or $dest.StartsWith(($src+'\'),[StringComparison]::OrdinalIgnoreCase)) { throw 'Do not write inside the source installation.' }
if (Test-Path -LiteralPath $dest) { throw "Destination already exists: $dest" }

$pins=[ordered]@{}
$bins=@{}
foreach ($line in ($manifest -split '\r?\n')) {
    if ($line -notmatch '^([A-F0-9]{64})  ([a-z0-9_.\\-]+)$') { throw 'Invalid digest line.' }
    $rel=$Matches[2]
    $digest=$Matches[1]
    if ($rel.Contains('..') -or [IO.Path]::IsPathRooted($rel) -or $pins.Contains($rel)) { throw "Invalid manifest path: $rel" }
    $pins.Add($rel,$digest)
    $from=[IO.Path]::Combine($src,$rel)
    if (![IO.File]::Exists($from)) { throw "Required OBS file missing: $rel" }
    Assert-PlainPath $from
    if ((Get-FileHash -LiteralPath $from -Algorithm SHA256).Hash -cne $digest) { throw "Unexpected OBS file: $rel" }
    if ($rel -like 'bin\64bit\*.dll') { $bins.Add([IO.Path]::GetFileName($rel),$rel) }
}
if ([Diagnostics.FileVersionInfo]::GetVersionInfo([IO.Path]::Combine($src,'bin\64bit\obs.dll')).FileVersion -ne '33.0.3') { throw 'OBS 33.0.3 required.' }

$system=@('advapi32.dll','avrt.dll','bcrypt.dll','coremessaging.dll','crypt32.dll','d3d9.dll','d3d11.dll','d3dcompiler_47.dll','dwmapi.dll','dxgi.dll','gdi32.dll','kernel32.dll','msvcp140.dll','ncrypt.dll','ole32.dll','oleaut32.dll','rpcrt4.dll','secur32.dll','shell32.dll','user32.dll','vcruntime140.dll','vcruntime140_1.dll','winmm.dll','wldap32.dll','ws2_32.dll')
$pending=[Collections.Generic.Queue[string]]::new()
foreach ($item in $pins.Keys) {
    if (($item -in @('bin\64bit\obs.dll','bin\64bit\libobs-d3d11.dll','bin\64bit\libobs-winrt.dll')) -or ($item -match '^core\\win-capture\\.*\.(exe|dll)$')) {
        $pending.Enqueue($item)
    }
}
$visited=@{}
while ($pending.Count -gt 0) {
    $rel=$pending.Dequeue()
    if ($visited.ContainsKey($rel)) { continue }
    $visited[$rel]=$true
    $imports=@(Get-ImageImports ([IO.Path]::Combine($src,$rel)))
    foreach ($dll in $imports) {
        if ($bins.ContainsKey($dll)) { $pending.Enqueue($bins[$dll]); continue }
        if ($dll -in $system -or $dll -like 'api-ms-win-*.dll' -or $dll -like 'ext-ms-win-*.dll') { continue }
        throw "Unaccounted dependency in $rel -> $dll"
    }
    Write-Verbose ("{0} -> {1}" -f $rel,($imports -join ', '))
}
foreach ($rel in $bins.Values) {
    if (!$visited.ContainsKey($rel)) { throw "Unreferenced binary: $rel" }
}

# Build beside the final path. Publishing by a same-parent rename prevents
# partial runtime trees from being mistaken for a usable installation.
$stage=[IO.Path]::Combine($parent,('.rift-capture-stage-'+[guid]::NewGuid().ToString('N')))
if ((Test-Path -LiteralPath $stage) -or [IO.Path]::GetDirectoryName($stage) -ne $parent) { throw 'Staging path conflict.' }
[void][IO.Directory]::CreateDirectory($stage)
$size=[long]0
foreach ($rel in $pins.Keys) {
    $from=[IO.Path]::Combine($src,$rel)
    $to=[IO.Path]::Combine($stage,$rel)
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($to))
    Assert-PlainPath ([IO.Path]::GetDirectoryName($to))
    [IO.File]::Copy($from,$to,$false)
    if ((Get-FileHash -LiteralPath $to -Algorithm SHA256).Hash -cne $pins[$rel]) { throw "Staged file verification failed: $rel" }
    $size+=([IO.FileInfo]::new($to)).Length
}
$resolvedStage=(Resolve-Path -LiteralPath $stage).ProviderPath
Assert-PlainPath $resolvedStage
if ($resolvedStage -ne $stage -or [IO.Path]::GetDirectoryName($resolvedStage) -ne $parent -or [IO.Path]::GetDirectoryName($dest) -ne $parent -or (Test-Path -LiteralPath $dest)) { throw 'Destination or staging path changed.' }
if (@(Get-ChildItem -LiteralPath $stage -Force -File -Recurse).Count -ne $pins.Count) { throw 'Unexpected staging file.' }
[IO.Directory]::Move($resolvedStage,$dest)
[pscustomobject]@{Version='33.0.3';Destination=$dest;Files=$pins.Count;PEFiles=$visited.Count;Bytes=$size}

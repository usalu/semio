param([switch]$Run, [switch]$Audit)

$ErrorActionPreference = 'Stop'
$sourceRoot = (Resolve-Path -LiteralPath 'G:/t/fwn/build').Path.TrimEnd('\')
$responseSource = 'G:/t/fwn/tmp/cargo-argfile.vIGopr'
$scratch = 'G:/t/fwn-flat'
$deps = Join-Path $scratch 'deps'
$out = Join-Path $scratch 'out'
$response = Join-Path $scratch 'arguments.txt'
$report = Join-Path $PSScriptRoot '🗑️generated/native-wgpu-flat-preparation.json'
$log = Join-Path $PSScriptRoot '🗑️generated/native-wgpu-flat-link.log'
$compiler = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'

if ($Audit) {
    $original = @(Get-Content -LiteralPath $responseSource)
    $flat = @(Get-Content -LiteralPath $response)
    if ($original[0] -ne '--crate-name' -or $original[1] -ne 'semio_wgpu_native') { throw 'Unexpected Cargo response owner' }
    $expected = [Collections.Generic.List[string]]::new()
    $directories = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    for ($i = 0; $i -lt $original.Length; $i++) {
        if ($original[$i] -eq '--out-dir') {
            $expected.Add($original[$i]); $expected.Add($out); $i++
        } elseif ($original[$i] -eq '-L' -and $i + 1 -lt $original.Length -and $original[$i + 1].StartsWith('dependency=')) {
            $directory = [IO.Path]::GetFullPath($original[++$i].Substring(11)).TrimEnd('\')
            if (!$directory.StartsWith("$sourceRoot\", [StringComparison]::OrdinalIgnoreCase) -or !(Test-Path -LiteralPath $directory -PathType Container)) { throw "Unexpected dependency directory: $directory" }
            [void]$directories.Add((Resolve-Path -LiteralPath $directory).Path)
        } else { $expected.Add($original[$i]) }
    }
    $expected.Add('-L'); $expected.Add("dependency=$deps")
    if ($expected.Count -ne $flat.Length) { throw 'Flat response length mismatch' }
    for ($i = 0; $i -lt $flat.Length; $i++) { if ($expected[$i] -cne $flat[$i]) { throw "Flat response differs at argument $i" } }
    $files = @(Get-ChildItem -LiteralPath $deps -File)
    if (!$files.Count -or (Get-ChildItem -LiteralPath $out -Force | Select-Object -First 1)) { throw 'Flat dependency or output state refused' }
    $semanticHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes(($original -join "`n"))))
    [pscustomobject]@{ originalResponse = $responseSource; originalSemanticSha256 = $semanticHash; flattenedSha256 = (Get-FileHash -LiteralPath $response -Algorithm SHA256).Hash; directories = $directories.Count; linkedFiles = $files.Count; originalArguments = $original.Length; flattenedArguments = $flat.Length; output = $out; recoveredAfterExclusiveOriginalHash = $true } | ConvertTo-Json | Set-Content -LiteralPath $report -Encoding utf8
    Get-Content -LiteralPath $report
    exit 0
}

if (!$Run) {
    if (Test-Path -LiteralPath $scratch) { throw 'Flat scratch already exists' }
    $argsIn = @(Get-Content -LiteralPath $responseSource)
    $semanticHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes(($argsIn -join "`n"))))
    if ($argsIn[0] -ne '--crate-name' -or $argsIn[1] -ne 'semio_wgpu_native') { throw 'Unexpected Cargo response owner' }
    $outputIndex = [Array]::IndexOf($argsIn, '--out-dir')
    if ($outputIndex -lt 0 -or !$argsIn[$outputIndex + 1].Replace('/', '\').StartsWith("$sourceRoot\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected Cargo output directory' }
    [IO.Directory]::CreateDirectory($deps) | Out-Null
    [IO.Directory]::CreateDirectory($out) | Out-Null
    $argsIn[$outputIndex + 1] = $out
    $argsOut = [Collections.Generic.List[string]]::new()
    $directories = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    for ($i = 0; $i -lt $argsIn.Length; $i++) {
        if ($argsIn[$i] -eq '-L' -and $i + 1 -lt $argsIn.Length -and $argsIn[$i + 1].StartsWith('dependency=')) {
            $directory = [IO.Path]::GetFullPath($argsIn[++$i].Substring(11)).TrimEnd('\')
            if (!$directory.StartsWith("$sourceRoot\", [StringComparison]::OrdinalIgnoreCase) -or !(Test-Path -LiteralPath $directory -PathType Container)) { throw "Unexpected dependency directory: $directory" }
            [void]$directories.Add((Resolve-Path -LiteralPath $directory).Path)
        } else {
            $argsOut.Add($argsIn[$i])
        }
    }
    if ($directories.Count -lt 1) { throw 'No dependency directories found' }
    $count = 0
    $duplicates = 0
    foreach ($directory in $directories) {
        foreach ($file in (Get-ChildItem -LiteralPath $directory -File | Where-Object Extension -in '.rlib', '.rmeta', '.dll', '.lib', '.a', '.so', '.dylib')) {
            if ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected reparse-point dependency' }
            $target = Join-Path $deps $file.Name
            if ($target.Length -gt 256) { throw 'Flat dependency path is too long' }
            if (Test-Path -LiteralPath $target) {
                if ((Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash) { throw "Duplicate dependency differs: $($file.Name)" }
                $duplicates++
            } else {
                New-Item -ItemType HardLink -Path $target -Target $file.FullName | Out-Null
                $count++
            }
        }
    }
    $argsOut.Add('-L')
    $argsOut.Add("dependency=$deps")
    [IO.File]::WriteAllLines($response, $argsOut, [Text.UTF8Encoding]::new($false))
    [pscustomobject]@{ originalResponse = $responseSource; originalSemanticSha256 = $semanticHash; flattenedSha256 = (Get-FileHash -LiteralPath $response -Algorithm SHA256).Hash; directories = $directories.Count; linkedFiles = $count; equalDuplicates = $duplicates; originalArguments = $argsIn.Length; flattenedArguments = $argsOut.Count; output = $out } | ConvertTo-Json | Set-Content -LiteralPath $report -Encoding utf8
    Get-Content -LiteralPath $report
    exit 0
}

if (!(Test-Path -LiteralPath $response) -or !(Test-Path -LiteralPath $report) -or (Get-ChildItem -LiteralPath $out -Force | Select-Object -First 1)) { throw 'Flat preparation is incomplete or output is not empty' }
$proof = Get-Content -LiteralPath $report -Raw | ConvertFrom-Json
if ((Get-FileHash -LiteralPath $response -Algorithm SHA256).Hash -ne $proof.flattenedSha256) { throw 'Flat response changed' }
$env:CARGO_MANIFEST_DIR = Join-Path $PSScriptRoot '🗑️generated/native-wgpu-detached'
$env:CARGO_PKG_NAME = 'semio-wgpu-native-detached'
$env:CARGO_PKG_VERSION = '0.1.0'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:RUST_MIN_STACK = '134217728'
$env:CARGO_MAKEFLAGS = $null
$env:MAKEFLAGS = $null
$env:MFLAGS = $null
repo tools exec --light rustup -- run nightly-2026-07-20-x86_64-pc-windows-msvc rustc "@$response" *> $log
exit $LASTEXITCODE

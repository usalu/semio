param(
    [switch]$Native,
    [switch]$Coalesce,
    [switch]$FastStorage,
    [switch]$Frozen,
    [switch]$Retirement,
    [switch]$PrepareOnly,
    [ValidatePattern('^fem-wgpu-[a-z0-9-]+-args\.txt$')][string]$ArgumentFile = 'fem-wgpu-final-rustc-args.txt',
    [ValidatePattern('^[a-z0-9-]{1,42}$')][string]$OutputLabel
)

$ErrorActionPreference = 'Stop'
$generated = Join-Path $PSScriptRoot '🗑️generated'
$capturedArgs = Join-Path $generated $ArgumentFile
$lane = if ($OutputLabel) { $OutputLabel } elseif ($Coalesce) { 'wgpu-final-link-coalesced' } elseif ($Native) { 'wgpu-final-link-native' } else { 'wgpu-final-link' }
$destination = Join-Path $generated $lane
$arguments = [IO.File]::ReadAllLines($capturedArgs)
$outputIndex = [Array]::IndexOf($arguments, '--out-dir')
if ($arguments[0] -ne '--crate-name' -or
    $arguments[1] -ne 'semio_renderer_wgpu_component' -or
    $arguments[[Array]::IndexOf($arguments, '--target') + 1] -ne 'wasm32-unknown-unknown' -or
    $outputIndex -lt 0 -or ((Test-Path -LiteralPath $destination) -and (Get-ChildItem -LiteralPath $destination -Force | Select-Object -First 1))) {
    throw 'The captured renderer compiler command or destination is unexpected'
}
if ($FastStorage -and !$Coalesce) {
    throw 'Fast storage requires coalescing'
}

$build = 'J:\t\codex-fem-camera\build'
if ($Retirement) { $Frozen = $true }
if ($Frozen) {
    $snapshotLabel = if ($Retirement) { 'retirement' } else { 'authority' }
    $receipt = Get-Content -LiteralPath (Join-Path $generated "fem-wgpu-checkout-$snapshotLabel.json") -Raw | ConvertFrom-Json
    $metadata = Get-Content -LiteralPath (Join-Path $generated "fem-wgpu-frozen-$snapshotLabel-metadata.json") -Raw | ConvertFrom-Json
    $root = (Resolve-Path -LiteralPath $receipt.root).Path
    $build = [IO.Path]::GetFullPath($metadata.build_directory)
    $expectedBuild = if ($Retirement) { 'C:\semio\.cache\fw2\b' } else { Join-Path $root '.cache/b/r/m/u/l/d/b' }
    if ($build -ne $expectedBuild -or
        $receipt.id -notmatch '^[a-f0-9]{12}$' -or
        $root -ne (Join-Path $receipt.state ('s/' + $receipt.id))) {
        throw 'Unexpected frozen dependency state'
    }
}
if (!([IO.Path]::GetFullPath($arguments[$outputIndex + 1]).StartsWith("$build\", [StringComparison]::OrdinalIgnoreCase))) {
    throw 'The renderer response was captured from a different compiler lane'
}

[IO.Directory]::CreateDirectory($destination) | Out-Null
$arguments[$outputIndex + 1] = $destination
if ($Coalesce) {
    $dependencies = if ($FastStorage -or $Frozen) { Join-Path $destination 'dependencies' } else { 'J:\t\codex-fem-camera\tmp\wgpu-final-deps' }
    if ((Resolve-Path -LiteralPath $build).Path -ne $build -or
        ((Test-Path -LiteralPath $dependencies) -and (Get-ChildItem -LiteralPath $dependencies -Force | Select-Object -First 1))) {
        throw 'Unexpected renderer dependency directory'
    }
    [IO.Directory]::CreateDirectory($dependencies) | Out-Null
    $adjusted = [Collections.Generic.List[string]]::new()
    $directories = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $missing = 0
    foreach ($index in 0..($arguments.Length - 1)) {
        $argument = $arguments[$index]
        if ($argument.StartsWith('dependency=')) {
            $source = [IO.Path]::GetFullPath($argument.Substring(11))
            if (!$source.StartsWith("$build\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Dependency path is outside the live compiler lane' }
            if (Test-Path -LiteralPath $source -PathType Container) {
                [void]$directories.Add((Resolve-Path -LiteralPath $source).Path)
            } else {
                $missing++
            }
        } elseif ($argument.StartsWith('incremental=')) {
            continue
        } elseif ($index + 1 -eq $arguments.Length -or
            !(($argument -eq '-L' -and $arguments[$index + 1].StartsWith('dependency=')) -or
              ($argument -eq '-C' -and $arguments[$index + 1].StartsWith('incremental=')))) {
            $adjusted.Add($argument)
        }
    }
    $files = 0
    foreach ($directory in $directories) {
        if (!$directory.StartsWith("$build\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Dependency path is outside the live compiler lane' }
        foreach ($file in (Get-ChildItem -LiteralPath $directory -File | Where-Object Extension -in '.rlib', '.rmeta', '.dll')) {
            $target = Join-Path $dependencies $file.Name
            if ($file.FullName.Length -gt 256 -or $target.Length -gt 256 -or $file.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                throw 'Unexpected dependency file'
            }
            if (Test-Path -LiteralPath $target) {
                if ((Get-FileHash -LiteralPath $target).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) { throw "Duplicate artifact differs: $($file.Name)" }
            } elseif ($FastStorage) {
                [IO.File]::Copy($file.FullName, $target)
                $files++
            } else {
                New-Item -ItemType HardLink -Path $target -Target $file.FullName | Out-Null
                $files++
            }
        }
    }
    $adjusted.Add('-L')
    $adjusted.Add("dependency=$dependencies")
    $arguments = $adjusted.ToArray()
    if ($FastStorage) {
        for ($index = 1; $index -lt $arguments.Length; $index++) {
            if ($arguments[$index - 1] -ne '--extern') { continue }
            $parts = $arguments[$index].Split('=', 2)
            if ($parts.Length -ne 2) { continue }
            $source = [IO.Path]::GetFullPath($parts[1])
            if (!$source.StartsWith("$build\", [StringComparison]::OrdinalIgnoreCase)) { continue }
            $target = Join-Path $dependencies ([IO.Path]::GetFileName($source))
            if (!(Test-Path -LiteralPath $target -PathType Leaf) -or
                (Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $target).Hash) {
                throw 'An explicit external compiler artifact was not copied exactly'
            }
            $arguments[$index] = "$($parts[0])=$target"
        }
        $env:TEMP = $destination
        $env:TMP = $destination
        $env:TMPDIR = $destination
    }
    [pscustomobject]@{ DependencyDirectories = $directories.Count; MissingDirectories = $missing; StagedArtifacts = $files; FastStorage = [bool]$FastStorage } | ConvertTo-Json -Compress
}
$response = Join-Path $destination 'compile-arguments.txt'
[IO.File]::WriteAllLines($response, $arguments, [Text.UTF8Encoding]::new($false))
if ($PrepareOnly) { return }
$env:CARGO_MAKEFLAGS = $null
$env:MAKEFLAGS = $null
$env:MFLAGS = $null
$env:CARGO_MANIFEST_DIR = Join-Path $generated $(if ($Retirement) { 'fz3' } elseif ($Frozen) { 'fz2' } else { 'wgpu-manifest-probe' })
if ($Frozen) {
    $env:SEMIO_WORKSPACE_ROOT = $root
    $env:SEMIO_OFFLOAD_INPUT_ROOT = $root
    $env:SEMIO_MACHINE_STATE_DIRECTORY = $receipt.state
    $env:SEMIO_SOURCE_SNAPSHOT_DIGEST = $receipt.digest
    $env:SEMIO_SOURCE_SNAPSHOT_ORIGIN = $receipt.origin
}
$env:CARGO_PKG_NAME = 'semio-renderer-wgpu-component'
$env:CARGO_PKG_VERSION = '0.1.0'
$env:SEMIO_BUILD_MODE = 'prototype'
$log = Join-Path $generated "$lane.log"
if ($Native) {
    $compiler = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
    & $compiler "@$response" '-Zthreads=1' '-Ztime-passes' *> $log
} else {
    repo tools exec --light rustc -- "@$response" '-Zthreads=1' '-Ztime-passes' *> $log
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$wasm = @(Get-ChildItem -LiteralPath $destination -File -Filter '*.wasm')
if ($wasm.Count -ne 1 -or $wasm[0].Length -lt 1MB) { throw 'The direct link emitted no complete renderer artifact' }
Get-FileHash -LiteralPath $wasm[0].FullName | Format-List Path,Hash

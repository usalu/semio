$ErrorActionPreference = 'Stop'
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = 'G:/t/actor-wire/build'
$env:CARGO_TARGET_DIR = 'G:/t/actor-wire/target'
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$output = Join-Path $PSScriptRoot '🗑️generated'
$env:SEMIO_TEST_ARTIFACT_DIR = $output
$env:TEMP = $output
$env:TMP = $output
$log = Join-Path $output 'native-studio-runner-warm-g.log'

repo tools exec --light cargo -- --config 'build.rustc-wrapper=""' build --offline --locked --jobs 1 --manifest-path 'C:/semio/Cargo.toml' -p semio-os-run --bin semio-os-run --message-format=json-render-diagnostics *> $log
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$paths = Get-Content -LiteralPath $log | Where-Object { $_ -match '^\{' } | ForEach-Object {
    $message = $_ | ConvertFrom-Json
    if ($message.reason -eq 'compiler-artifact' -and $message.target.name -eq 'semio-os-run' -and $message.target.kind -contains 'bin' -and $message.executable) {
        $message.executable
    }
} | Sort-Object -Unique
if (@($paths).Count -ne 1) { throw 'Cargo did not identify one Studio runner executable' }
$binary = Get-Item -LiteralPath $paths
$expected = [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR)
if (!$binary.FullName.StartsWith($expected + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase) -or $binary.Extension -ne '.exe') {
    throw 'Cargo identified a Studio runner outside its warm target'
}
$evidence = [ordered]@{
    path = $binary.FullName
    bytes = $binary.Length
    sha256 = (Get-FileHash -LiteralPath $binary.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
}
$evidence | ConvertTo-Json -Compress | Set-Content -LiteralPath (Join-Path $output 'native-studio-runner-executable.json')
$evidence | ConvertTo-Json -Compress

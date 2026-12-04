param([ValidateSet('frame-retirement','world-replacement','settle-resample','early-deferred','refresh-trace','refresh-successor','ui-batch','prep-share','copy-trace','input-submission','copy-unit','closure-retry','closure-final')][string]$Label='frame-retirement')

$ErrorActionPreference = 'Stop'
$work = Join-Path $PSScriptRoot '🗑️generated'
$manifest = Join-Path $work 'wgpu-manifest-probe/Cargo.toml'
$lock = Join-Path $work 'wgpu-manifest-probe/Cargo.lock'
$canonical = 'C:/semio/Cargo.lock'
$lane = 'J:/t/codex-fem-camera'
$env:CARGO_HOME = "$lane/cargo"
$env:CARGO_BUILD_BUILD_DIR = "$lane/build"
$env:CARGO_TARGET_DIR = "$lane/target"
$env:TEMP = "$lane/tmp"
$env:TMP = "$lane/tmp"
$env:TMPDIR = "$lane/tmp"
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$configuration = Join-Path $work 'fem-browser-wgpu-cargo.toml'
Copy-Item -LiteralPath $canonical -Destination $lock
repo tools exec --light cargo -- --config 'build.rustc-wrapper=""' metadata --offline --format-version 1 --filter-platform wasm32-unknown-unknown --manifest-path $manifest > (Join-Path $work "fem-wgpu-$Label-metadata.json")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
repo tools exec --light bun -- (Join-Path $PSScriptRoot 'verify-detached-cargo-lock.ts') $canonical $lock
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
repo tools exec cargo -- --config 'build.rustc-wrapper=""' --config $configuration build --offline --locked --jobs 4 --manifest-path $manifest --profile prototype --target wasm32-unknown-unknown -p semio-renderer-wgpu-component --lib *> (Join-Path $work "fem-wgpu-$Label-live-build.log")
exit $LASTEXITCODE

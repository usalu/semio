$ErrorActionPreference = 'Stop'
$work = Join-Path $PSScriptRoot '🗑️generated'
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
$manifest = Join-Path $work 'wgpu-manifest-probe/Cargo.toml'
$configuration = Join-Path $work 'fem-browser-wgpu-cargo.toml'
repo tools exec cargo -- --config 'build.rustc-wrapper=""' --config $configuration build --offline --locked --jobs 4 --manifest-path $manifest --profile prototype --target wasm32-unknown-unknown -p semio-plugin-decl-surface --lib *> (Join-Path $work 'fem-child-projection-check.log')
exit $LASTEXITCODE
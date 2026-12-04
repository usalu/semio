$ErrorActionPreference = 'Stop'
$lane = 'G:/t/fwl'
$g = Join-Path $PSScriptRoot '🗑️generated'
$manifest = Join-Path $g 'draw-measure-law/Cargo.toml'
$active = Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^(cargo|rustc|rust-lld|link)\.exe$' -and $_.CommandLine -match '(?i)G:[/\\]t[/\\]fwl([/\\]|\b)' }
if ($active) { throw 'Focused native test lane is already active' }
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = "$lane/build"
$env:CARGO_TARGET_DIR = "$lane/target"
$env:TEMP = "$lane/tmp"
$env:TMP = $env:TEMP
$env:TMPDIR = $env:TEMP
$env:SEMIO_BUILD_MODE = 'prototype'
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$env:RUST_MIN_STACK = '67108864'
$filter = if ($args.Count -eq 1) { $args[0] } else { 'draw_measurement_tests::' }
repo tools exec cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 1 --manifest-path $manifest --lib $filter *> (Join-Path $g 'fem-draw-law-native-retry.log')
exit $LASTEXITCODE

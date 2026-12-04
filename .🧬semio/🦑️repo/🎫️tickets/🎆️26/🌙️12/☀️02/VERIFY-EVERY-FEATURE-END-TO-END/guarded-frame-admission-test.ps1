$ErrorActionPreference = 'Stop'
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = 'G:/t/actor-wire/build'
$env:CARGO_TARGET_DIR = 'G:/t/actor-wire/target'
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:SEMIO_TEST_ARTIFACT_DIR = Join-Path $PSScriptRoot '🗑️generated'
$env:TEMP = $env:SEMIO_TEST_ARTIFACT_DIR
$env:TMP = $env:TEMP
repo tools exec cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 2 --manifest-path 'C:/semio/Cargo.toml' -p semio-plugin-reactor-context --lib original_guarded_frame_admission_preserves_paid_bootstrap_and_cleanup *> (Join-Path $PSScriptRoot '🗑️generated/guarded-frame-admission-test.log')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
repo tools exec cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 2 --manifest-path 'C:/semio/Cargo.toml' -p semio-plugin-reactor-context --lib original_plugin_bootstrap_births_table_and_publisher_in_one_chain_under_the_whole_grant *> (Join-Path $PSScriptRoot '🗑️generated/ordinary-plugin-admission-test.log')
exit $LASTEXITCODE

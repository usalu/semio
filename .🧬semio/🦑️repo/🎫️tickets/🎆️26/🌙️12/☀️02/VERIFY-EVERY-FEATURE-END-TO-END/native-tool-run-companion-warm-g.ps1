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
$log = Join-Path $env:SEMIO_TEST_ARTIFACT_DIR 'native-tool-run-focused-warm-g.log'
repo tools exec cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 1 --manifest-path 'C:/semio/Cargo.toml' -p semio-plugin-tests-13 --test read-only-run a_read_only_run_finalizes_itself_and_frees_its_slot_for_the_next_start *> $log
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if (-not (Select-String -LiteralPath $log -Pattern 'test result: ok\. [1-9][0-9]* passed; 0 failed' -Quiet)) { Write-Error "Expected a passing selected test in $log"; exit 1 }

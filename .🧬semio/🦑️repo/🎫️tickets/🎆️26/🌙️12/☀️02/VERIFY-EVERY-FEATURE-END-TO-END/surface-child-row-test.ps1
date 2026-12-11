$ErrorActionPreference = 'Stop'
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = 'G:/t/actor-wire/build'
$env:CARGO_TARGET_DIR = 'G:/t/actor-wire/target'
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:SEMIO_TEST_ARTIFACT_DIR = Join-Path $PSScriptRoot '🗑️generated'
$env:TEMP = $env:SEMIO_TEST_ARTIFACT_DIR
$env:TMP = $env:TEMP
repo tools exec cargo -- test --offline --locked --jobs 2 --manifest-path 'C:/semio/Cargo.toml' -p semio-plugin-decl-surface --test surface-child-row *> (Join-Path $PSScriptRoot '🗑️generated/native-surface-child-row-workspace.log')
exit $LASTEXITCODE

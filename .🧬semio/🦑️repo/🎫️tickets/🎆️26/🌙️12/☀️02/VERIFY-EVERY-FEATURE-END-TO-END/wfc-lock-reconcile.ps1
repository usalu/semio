param([Parameter(Mandatory)][ValidateSet('grid3d','bitmap','grid2d')][string]$Workspace)
$ErrorActionPreference = 'Stop'
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = 'G:/t/actor-wire/build'
$env:CARGO_TARGET_DIR = 'G:/t/actor-wire/target'
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:SEMIO_TEST_ARTIFACT_DIR = Join-Path $PSScriptRoot '🗑️generated'
$env:TEMP = $env:SEMIO_TEST_ARTIFACT_DIR
$env:TMP = $env:TEMP
$names = @{grid3d='🧱️grid3d';bitmap='🖼️bitmap';grid2d='🔲️grid2d'}
$manifest = Join-Path (Join-Path 'C:/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts' $names[$Workspace]) 'Cargo.toml'
$log = Join-Path $env:SEMIO_TEST_ARTIFACT_DIR "wfc-lock-reconcile-$Workspace.log"
repo tools exec cargo -- metadata --offline --format-version 1 --manifest-path $manifest *> $log
exit $LASTEXITCODE

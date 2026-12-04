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
$artifacts = 'C:/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts'
foreach ($check in @(@{Name='grid3d'; Workspace='🧱️grid3d'}, @{Name='bitmap'; Workspace='🖼️bitmap'}, @{Name='grid2d'; Workspace='🔲️grid2d'})) {
    $directory = Join-Path $env:SEMIO_TEST_ARTIFACT_DIR "wfc-lock-candidate-$($check.Name)"
    New-Item -ItemType Directory -Path $directory -Force | Out-Null
    $manifest = Join-Path (Join-Path $artifacts $check.Workspace) 'Cargo.toml'
    $lock = Join-Path $directory 'Cargo.lock'
    $log = Join-Path $directory 'metadata.log'
    repo tools exec cargo -- -Z unstable-options metadata --offline --no-deps --format-version 1 --manifest-path $manifest --lockfile-path $lock *> $log
    if ($LASTEXITCODE -ne 0) { Write-Output "Candidate failed: $($check.Name)"; exit $LASTEXITCODE }
    if (!(Test-Path -LiteralPath $lock -PathType Leaf)) { throw "Candidate lock absent: $($check.Name)" }
}

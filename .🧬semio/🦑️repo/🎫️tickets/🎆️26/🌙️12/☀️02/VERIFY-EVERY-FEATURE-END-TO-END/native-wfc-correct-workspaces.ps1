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
$checks = @(
    @{ Workspace = '🧱️grid3d'; Package = 'semio-s-artifact-wfc-grid3d-editor'; Filter = 'the_fill_completion_is_owned_by_the_editor_across_window_focus'; Log = 'native-wfc-grid3d-corrected.log' },
    @{ Workspace = '🖼️bitmap'; Package = 'semio-s-artifact-wfc-bitmap-tests'; Filter = 'the_output_palette_only_offers_author_actions'; Log = 'native-wfc-bitmap-corrected.log' },
    @{ Workspace = '🔲️grid2d'; Package = 'semio-s-artifact-wfc-grid2d-v1'; Filter = 'the_completion_effect_addresses_the_same_preview_instance'; Log = 'native-wfc-grid2d-completion-corrected.log' },
    @{ Workspace = '🔲️grid2d'; Package = 'semio-s-artifact-wfc-grid2d-v1'; Filter = 'the_solve_command_starts_the_fill_run'; Log = 'native-wfc-grid2d-start-corrected.log' }
)
$failed = $false
foreach ($check in $checks) {
    $log = Join-Path $env:SEMIO_TEST_ARTIFACT_DIR $check.Log
    $manifest = Join-Path (Join-Path $artifacts $check.Workspace) 'Cargo.toml'
    repo tools exec cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 1 --manifest-path $manifest -p $check.Package --lib $check.Filter *> $log
    $code = $LASTEXITCODE
    $result = Get-Content -LiteralPath $log -Raw
    if ($code -ne 0 -or $result -notmatch 'test result: ok\. [1-9][0-9]* passed; 0 failed') {
        Write-Output "Failed selected test $($check.Filter) with exit $code"
        $failed = $true
    } else {
        Write-Output "Passed selected test $($check.Filter)"
    }
}
if ($failed) { exit 1 }

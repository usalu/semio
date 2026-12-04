param([switch]$WfcFollowup)

$ErrorActionPreference = 'Stop'
if ($WfcFollowup) {
    $previous = Get-CimInstance Win32_Process -Filter 'ProcessId=53184'
    if ($previous -and $previous.Name -eq 'pwsh.exe' -and
        ([DateTimeOffset]$previous.CreationDate).ToUnixTimeMilliseconds() -eq 1796309738153 -and
        $previous.CommandLine.EndsWith('/native-tool-run-warm-g.ps1')) {
        $owner = Get-Process -Id $previous.ProcessId -ErrorAction SilentlyContinue
        if ($owner) {
            Write-Output 'Waiting for the read-only Tool Runs test to release the warm Cargo lane'
            while (!$owner.HasExited) { [void]$owner.WaitForExit(60000) }
        }
    }
}
$root = 'G:/t/actor-wire'
if (!(Test-Path -LiteralPath (Join-Path $root 'target') -PathType Container) -or
    !(Test-Path -LiteralPath (Join-Path $root 'build') -PathType Container)) {
    throw 'The verified actor build lane is absent'
}
$output = Join-Path $PSScriptRoot '🗑️generated'
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = Join-Path $root 'build'
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:SEMIO_TEST_ARTIFACT_DIR = $output
$env:TEMP = $output
$env:TMP = $output
if ($WfcFollowup) {
    $checks = @(
        @{ Package = 'semio-s-artifact-wfc-grid3d'; Filter = 'the_fill_completion_is_owned_by_the_editor_across_window_focus'; Log = 'native-wfc-grid3d-completion-warm-g.log' },
        @{ Package = 'semio-s-artifact-wfc-bitmap'; Filter = 'the_output_palette_only_offers_author_actions'; Log = 'native-wfc-bitmap-completion-warm-g.log' },
        @{ Package = 'semio-s-artifact-wfc-grid2d'; Filter = 'the_completion_effect_addresses_the_same_preview_instance'; Log = 'native-wfc-grid2d-completion-warm-g.log' },
        @{ Package = 'semio-s-artifact-wfc-grid2d'; Filter = 'the_solve_command_starts_the_fill_run'; Log = 'native-wfc-grid2d-start-warm-g.log' }
    )
} else {
    $checks = @(@{ Package = 'semio-plugin'; Filter = 'a_read_only_run_finalizes_itself_and_frees_its_slot_for_the_next_start'; Log = 'native-tool-run-read-only-warm-g.log' })
}
$failed = $false
foreach ($check in $checks) {
    $log = Join-Path $output $check.Log
    repo tools exec cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 1 --manifest-path 'C:/semio/Cargo.toml' -p $check.Package --lib $check.Filter *> $log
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

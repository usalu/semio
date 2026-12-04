$ErrorActionPreference = 'Stop'
$owners = @(
    @{ Id = 66796; Package = 'semio-s-artifact-wfc-bitmap-tests' },
    @{ Id = 71032; Package = 'semio-s-artifact-wfc-grid3d-editor' },
    @{ Id = 52380; Package = 'semio-s-artifact-fem-3d-model' }
)
foreach ($owner in $owners) {
    $observed = Get-CimInstance Win32_Process -Filter ('ProcessId=' + $owner.Id)
    if ($observed -and $observed.Name -eq 'cargo.exe' -and $observed.CommandLine.Contains($owner.Package)) {
        $process = Get-Process -Id $owner.Id -ErrorAction SilentlyContinue
        if ($process -and ([DateTimeOffset]$process.StartTime).ToUnixTimeMilliseconds() -eq ([DateTimeOffset]$observed.CreationDate).ToUnixTimeMilliseconds()) {
            Write-Output "Waiting for verified native owner $($owner.Package)"
            $process.WaitForExit()
        }
    }
}

$handoff = Get-CimInstance Win32_Process -Filter 'ProcessId=62888'
if ($handoff -and $handoff.Name -eq 'powershell.exe' -and $handoff.CommandLine.Contains('wfc-native-active-abort.ps1') -and ([DateTimeOffset]$handoff.CreationDate).ToUnixTimeMilliseconds() -eq 1796362685223) {
    Write-Output 'Waiting for WFC active abort controller PID 62888'
    $process = Get-Process -Id 62888 -ErrorAction SilentlyContinue
    if ($process -and ([DateTimeOffset]$process.StartTime).ToUnixTimeMilliseconds() -eq 1796362685223) { $process.WaitForExit() }
}
while ($true) {
    $writer = Get-CimInstance Win32_Process -Filter "Name='rustc.exe'" | Where-Object { $_.CommandLine -match 'G:[/\\]t[/\\]actor-wire[/\\]' }
    if (-not $writer) { break }
    Write-Output "Waiting for actor-wire rustc $($writer.ProcessId)"
    Start-Sleep -Seconds 10
}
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
$env:RUST_MIN_STACK = '67108864'
$artifacts = 'C:/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts'
$checks = @(
    @{ Workspace = '🖼️bitmap'; Package = 'semio-s-artifact-wfc-bitmap-tests'; Filter = 'the_output_palette_only_offers_author_actions'; Log = 'native-wfc-bitmap-sequential-retry.log' },
    @{ Workspace = '🔲️grid2d'; Package = 'semio-s-artifact-wfc-grid2d-v1'; Filter = 'the_completion_effect_addresses_the_same_preview_instance'; Log = 'native-wfc-grid2d-completion-sequential-retry.log' },
    @{ Workspace = '🔲️grid2d'; Package = 'semio-s-artifact-wfc-grid2d-v1'; Filter = 'the_solve_command_starts_the_fill_run'; Log = 'native-wfc-grid2d-start-sequential-retry.log' }
)
$failed = $false
foreach ($check in $checks) {
    $log = Join-Path $env:SEMIO_TEST_ARTIFACT_DIR $check.Log
    $manifest = Join-Path (Join-Path $artifacts $check.Workspace) 'Cargo.toml'
    Write-Output "Starting selected test $($check.Filter)"
    $ErrorActionPreference = 'Continue'
    repo tools exec --light cargo -- --config 'build.rustc-wrapper=""' test --offline --locked --jobs 1 --manifest-path $manifest -p $check.Package --lib $check.Filter *> $log
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    $result = Get-Content -LiteralPath $log -Raw
    if ($code -ne 0 -or $result -notmatch 'test result: ok\. [1-9][0-9]* passed; 0 failed') {
        Write-Output "Failed selected test $($check.Filter) with exit $code"
        $failed = $true
    } else {
        Write-Output "Passed selected test $($check.Filter)"
    }
}
if ($failed) { exit 1 }

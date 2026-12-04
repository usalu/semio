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
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = 'G:/t/actor-wire/build'
$env:CARGO_TARGET_DIR = 'G:/t/actor-wire/target'
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:RUST_MIN_STACK = '67108864'
$env:SEMIO_TEST_ARTIFACT_DIR = Join-Path $PSScriptRoot '🗑️generated'
$manifest = 'C:/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml'
$outputLog = Join-Path $env:SEMIO_TEST_ARTIFACT_DIR 'native-wfc3d-active-abort.log'
$ErrorActionPreference = 'Continue'
repo tools exec --light cargo -- --config 'build.rustc-wrapper=\"\"' test --offline --locked --jobs 1 --manifest-path $manifest -p semio-s-artifact-wfc-3d-wfc3d --lib aborting_mid_run_cancels_and_never_writes_set_solve *> $outputLog
$code = $LASTEXITCODE
if ($code -ne 0) { exit $code }
if ((Get-Content -LiteralPath $outputLog -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { exit 1 }
exit 0

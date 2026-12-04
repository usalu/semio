param(
    [switch]$Resume,
    [string]$ManifestPath = 'C:/semio/🌎️hub/Cargo.toml',
    [ValidateSet('semio-hub-wfc-component', 'semio-hub-fem-component')]
    [string]$Package = 'semio-hub-wfc-component',
    [ValidatePattern('^[a-z0-9-]+[.]log$')]
    [string]$LogLeaf = 'wfc-browser-component-work-grant.log'
)

$ErrorActionPreference = 'Stop'
$warm = 'J:\t\codex-fem-camera'
$lane = 'G:\t\cwfg'
$output = Join-Path $PSScriptRoot '🗑️generated'
if ((Resolve-Path -LiteralPath 'G:\t').Path -ne 'G:\t' -or
    (Get-Volume -DriveLetter G).DriveType -ne 'Fixed' -or (!$Resume -and (Get-PSDrive G).Free -lt 100GB)) {
    throw 'The independent build lane requires a local volume. Creating its seed requires 100 GiB free.'
}
$seed = @('cargo\git', 'cargo\registry', 'target\wasm32-wasip2\prototype', 'build\wasm32-wasip2\prototype')
if ($Resume) {
    foreach ($directory in $seed) {
        if (!(Test-Path -LiteralPath (Join-Path $lane $directory) -PathType Container)) {
            throw "Existing WFC seed is missing $directory"
        }
    }
    if (!(Test-Path -LiteralPath "$lane\tmp" -PathType Container)) { throw 'The seed copy has not completed' }
} else {
    if (Test-Path -LiteralPath $lane) { throw 'The WFC build lane already exists' }
    foreach ($directory in $seed) {
        $src = Join-Path $warm $directory
        $dst = Join-Path $lane $directory
        $log = Join-Path $output ('wfc-work-grant-copy-' + $directory.Replace('\', '-') + '.log')
        robocopy $src $dst /E /XJ /R:0 /W:0 /MT:4 /NFL /NDL /NJH "/LOG:$log"
        if ($LASTEXITCODE -ge 8) { throw "Copy failed for $directory" }
    }
}

$scratch = Join-Path $lane 'tmp'
[IO.Directory]::CreateDirectory($scratch) | Out-Null
$env:TEMP = $scratch
$env:TMP = $scratch
$env:TMPDIR = $scratch
$env:CARGO_HOME = Join-Path $lane 'cargo'
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:CARGO_TARGET_DIR = Join-Path $lane 'target'
$env:CARGO_BUILD_BUILD_DIR = Join-Path $lane 'build'
$env:CARGO_INCREMENTAL = '0'
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:SEMIO_BUILD_MODE = 'prototype'
$env:RUST_MIN_STACK = '134217728'
$env:CARGO_UNSTABLE_FEATURE_UNIFICATION = 'true'
$env:CARGO_RESOLVER_FEATURE_UNIFICATION = 'selected'
$profile = (Get-Item -LiteralPath 'C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/native-fem-profile.toml').FullName
$log = Join-Path $output $LogLeaf
$ErrorActionPreference = 'Continue'
repo tools exec --light cargo -- --config "build.rustc-wrapper=''" --config $profile build --offline --locked --jobs 3 --manifest-path $ManifestPath --profile prototype --target wasm32-wasip2 -p $Package --lib *> $log
exit $LASTEXITCODE

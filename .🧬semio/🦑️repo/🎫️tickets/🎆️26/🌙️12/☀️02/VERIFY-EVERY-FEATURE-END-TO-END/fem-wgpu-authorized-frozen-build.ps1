param(
    [switch]$StoreNarrowCodegen,
    [switch]$StoreUnoptimized,
    [switch]$IsolateCargoConfig,
    [switch]$Retirement
)

$ErrorActionPreference = 'Stop'
$work = Join-Path $PSScriptRoot '🗑️generated'
$label = if ($Retirement) { 'retirement' } else { 'authority' }
if ($Retirement) { $IsolateCargoConfig = $true }
$receiptPath = Join-Path $work "fem-wgpu-checkout-$label.json"
$receipt = Get-Content -LiteralPath $receiptPath -Raw | ConvertFrom-Json
$root = (Resolve-Path -LiteralPath $receipt.root).Path
if ($root -ne (Join-Path $receipt.state ('s/' + $receipt.id)) -or
    $receipt.origin -ne 'C:\semio' -or
    $receipt.id -notmatch '^[a-f0-9]{12}$') { throw 'Unexpected frozen checkout identity' }

$marker = Get-Content -LiteralPath (Join-Path $root 'package.json') -Raw | ConvertFrom-Json
if (!$marker.workspaces -or !(Test-Path -LiteralPath (Join-Path $root '📋️project.json') -PathType Leaf)) {
    throw 'The frozen checkout omitted its mutation-source workspace authority'
}

repo tools exec --light bun -- (Join-Path $PSScriptRoot 'fem-wgpu-frozen-hold.ts') $receiptPath "$PID"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$verifyOutput = Join-Path $work "fem-wgpu-checkout-$label-verified.json"
$captureScript = 'C:/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts'
repo tools exec --light bun -- $captureScript verify $root > $verifyOutput
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$verify = Get-Content -LiteralPath $verifyOutput -Raw | ConvertFrom-Json
$extraSource = @($verify.extra | Where-Object {
    !$IsolateCargoConfig -or !(
        $_.StartsWith('.cache/b/r/m/u/l/d/b/', [StringComparison]::Ordinal) -or
        $_.StartsWith('.cache/rustc-ice/', [StringComparison]::Ordinal)
    )
})
if (!$verify.ok -or $verify.digest -ne $receipt.digest -or $extraSource.Count) { throw 'Frozen source verification did not match' }

$input = Join-Path $work 'wgpu-manifest-probe'
$dir = Join-Path $work $(if ($Retirement) { 'fz3' } else { 'fz2' })
[IO.Directory]::CreateDirectory($dir) | Out-Null
$manifestText = Get-Content -LiteralPath (Join-Path $input 'Cargo.toml') -Raw
if (([regex]::Matches($manifestText, 'C:/semio/')).Count -ne 2) { throw 'Unexpected manifest source declarations' }
$manifest = Join-Path $dir 'Cargo.toml'
$lock = Join-Path $dir 'Cargo.lock'
[IO.File]::WriteAllText($manifest, $manifestText.Replace('C:/semio/', ($root.Replace('\', '/') + '/')))
Copy-Item -LiteralPath (Join-Path $input 'Cargo.lock') -Destination $lock

$compilerEnv = Join-Path $dir 'env.toml'
$names = 'SEMIO_WORKSPACE_ROOT', 'SEMIO_MACHINE_STATE_DIRECTORY', 'SEMIO_SOURCE_SNAPSHOT_DIGEST', 'SEMIO_SOURCE_SNAPSHOT_ORIGIN'
$rows = @('[env]') + @(
    foreach ($name in $names) {
        $value = $receipt.environment.$name
        if ([string]::IsNullOrEmpty($value)) { throw "Missing snapshot authority $name" }
        "$name = { value = $(ConvertTo-Json -InputObject $value -Compress), force = true }"
    }
) + "SEMIO_OFFLOAD_INPUT_ROOT = { value = $(ConvertTo-Json -InputObject $root -Compress), force = true }"
[IO.File]::WriteAllLines($compilerEnv, [string[]]$rows)

$lane = if ($Retirement) { 'C:/semio/.cache/fw2' } else { 'C:/semio/.cache/fwr' }
[IO.Directory]::CreateDirectory("$lane/x") | Out-Null
$env:TEMP = "$lane/x"
$env:TMP = "$lane/x"
$env:TMPDIR = "$lane/x"
$env:CARGO_HOME = 'J:/t/codex-fem-camera/cargo'
$env:CARGO_BUILD_BUILD_DIR = "$lane/b"
$env:CARGO_TARGET_DIR = "$lane/t"
$env:CARGO_BUILD_RUSTC = 'C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe'
$env:RUSTC = $env:CARGO_BUILD_RUSTC
$env:CARGO_CACHE_AUTO_CLEAN_FREQUENCY = 'never'
$env:CARGO_PROFILE_PROTOTYPE_INCREMENTAL = 'false'
$env:SEMIO_BUILD_MODE = 'prototype'
$configuration = Join-Path $work 'fem-browser-wgpu-cargo.toml'
$cargoStart = @('-Z', 'unstable-options', '-C', $root)
if ($IsolateCargoConfig) {
    $snapshotConfig = Join-Path $root '.cargo/config.toml'
    $cargoStart = @('-Z', 'unstable-options', '-C', 'C:/', '--config', $snapshotConfig)
}
if ($Retirement) {
    $cargoStart += '--config', ('build.build-dir="' + "$lane/b" + '"')
}
$metadataOutput = Join-Path $work "fem-wgpu-frozen-$label-metadata.json"
repo tools exec --light cargo -- @cargoStart --config 'build.rustc-wrapper=""' --config $compilerEnv metadata --offline --format-version 1 --filter-platform wasm32-unknown-unknown --manifest-path $manifest > $metadataOutput
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
repo tools exec --light bun -- (Join-Path $PSScriptRoot 'verify-detached-cargo-lock.ts') (Join-Path $root 'Cargo.lock') $lock
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = Get-Content -LiteralPath $metadataOutput -Raw | ConvertFrom-Json
$unfrozen = @($metadata.packages | Where-Object {
    $_.source -eq $null -and $_.manifest_path -ne $manifest -and
    !$_.manifest_path.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase)
})
if ($unfrozen.Count) { throw 'Cargo resolved a live local source outside the verified checkout' }
$storeProfile = @()
if ($Retirement) {
    $storeProfile += '--config', 'profile.prototype.incremental=false'
}
if ($StoreNarrowCodegen) {
    $storeProfile += '--config', 'profile.prototype.package."semio-os-store-durable-group-wire".codegen-units=64'
}
if ($StoreUnoptimized) {
    $storeProfile += '--config', 'profile.prototype.package."semio-os-store-durable-group-wire".opt-level=0'
    $storeProfile += '--config', 'profile.prototype.package."semio-os-store-durable-group-wire".incremental=false'
}
repo tools exec cargo -- @cargoStart --config 'build.rustc-wrapper=""' --config $compilerEnv --config $configuration @storeProfile build --offline --locked --jobs 3 --manifest-path $manifest --profile prototype --target wasm32-unknown-unknown -p semio-renderer-wgpu-component --lib *> (Join-Path $work "fem-wgpu-frozen-$label-build.log")
exit $LASTEXITCODE

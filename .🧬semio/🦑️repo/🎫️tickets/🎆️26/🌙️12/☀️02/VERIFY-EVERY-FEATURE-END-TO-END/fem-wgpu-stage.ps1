param(
    [Parameter(Mandatory)][string]$WasmPath,
    [Parameter(Mandatory)][string]$PreviousRawSha256,
    [datetime]$BuiltAfter,
    [switch]$RequireFrameRepairs,
    [switch]$Diagnostic
)

$ErrorActionPreference = 'Stop'
$raw = (Resolve-Path -LiteralPath $WasmPath).Path
if ($PSBoundParameters.ContainsKey('BuiltAfter') -and (Get-Item -LiteralPath $raw).LastWriteTimeUtc -le $BuiltAfter.ToUniversalTime()) {
    throw 'Renderer output predates the selected build'
}
if ($RequireFrameRepairs) {
    foreach ($marker in 'superseded=', 'bridge-phase=') {
        rg --text --fixed-strings --quiet -- $marker $raw
        if ($LASTEXITCODE -ne 0) { throw "Renderer output lacks $marker" }
    }
}
$hash = (Get-FileHash -LiteralPath $raw -Algorithm SHA256).Hash
if ($hash -eq $PreviousRawSha256) { throw 'Renderer output still matches the previous build' }

$generated = Join-Path $PSScriptRoot '🗑️generated'
$stageName = if ($Diagnostic) { 'wgpu-diagnostic' } else { 'wgpu' }
$staged = Join-Path $generated $stageName
[IO.Directory]::CreateDirectory($staged) | Out-Null
$candidate = Join-Path $generated ('wgpu-bindgen-' + $hash.Substring(0, 12))
[IO.Directory]::CreateDirectory($candidate) | Out-Null
$bindgen = 'C:/semio/.cache/b/r/m/cargo/home/bin/wasm-bindgen.exe'
if ((& $bindgen --version) -ne 'wasm-bindgen 0.2.129') { throw 'Unexpected wasm-bindgen version' }
& $bindgen --target web --no-typescript --out-dir $candidate --out-name semio-renderer-wgpu-component $raw
if ($LASTEXITCODE -ne 0) { throw "wasm-bindgen exited $LASTEXITCODE" }

$artifacts = @('semio-renderer-wgpu-component.js', 'semio-renderer-wgpu-component_bg.wasm')
foreach ($artifact in $artifacts) {
    $path = Join-Path $candidate $artifact
    if ((Get-Item -LiteralPath $path).Length -eq 0) { throw "Empty renderer artifact $artifact" }
    [IO.File]::Move($path, (Join-Path $staged ($artifact + '.next')), $true)
}
foreach ($artifact in $artifacts) {
    $path = Join-Path $staged $artifact
    [IO.File]::Move($path + '.next', $path, $true)
    Get-FileHash -LiteralPath $path -Algorithm SHA256 | Select-Object Hash, Path
}
"Raw renderer SHA-256 $hash"

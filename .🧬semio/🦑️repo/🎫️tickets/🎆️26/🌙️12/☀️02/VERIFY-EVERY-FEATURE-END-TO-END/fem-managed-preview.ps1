param(
    [Parameter(Mandatory)][ValidateSet('vite','proxy')][string]$Server,
    [Parameter(Mandatory)][ValidateSet('fem2d','fem3d')][string]$Variant,
    [switch]$Diagnostic
)

$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../../../../../../..')).Path
$vite = Join-Path $workspace '.cache/b/d/m/j/bc1c60095d104292e8ef/node_modules/vite/bin/vite.js'
$config = Join-Path $workspace '✏️s/🧑‍💻dev/🎭️variants/🏗️fem/🏗️builder/🌐️vite/🟦️.ts'
$port = if ($Variant -eq 'fem3d') { 6124 } else { 6126 }
if ($Diagnostic) { $port += 10 }
Set-Location -LiteralPath $workspace
if ($Server -eq 'proxy') {
    $env:FEM_PREVIEW_WGPU = '1'
    $env:FEM_PREVIEW_WGPU_DIAGNOSTIC = if ($Diagnostic) { '1' } else { '0' }
    $env:FEM_PREVIEW_MANAGED_PLUGIN = '1'
    repo tools exec --light bun -- (Join-Path $PSScriptRoot 'fem-preview.ts') serve $port ($port + 1)
    exit $LASTEXITCODE
}

$env:SEMIO_PLUGIN = $Variant
$env:SEMIO_RENDERER = 'wgpu'
$env:SEMIO_BUILD_MODE = 'prototype'
$env:SEMIO_VITE_HMR = '0'
$env:VITE_SEMIO_PLUGIN = $Variant
$env:VITE_SEMIO_RENDERER = 'wgpu'
$env:SEMIO_VITE_CACHE_DIRECTORY = Join-Path $workspace ".cache/b/p/m/${Variant}-managed-preview-$port"
repo tools exec --light bun -- $vite --mode prototype --config $config --configLoader native --host 127.0.0.1 --port $port --strictPort --clearScreen false
exit $LASTEXITCODE

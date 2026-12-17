param([Parameter(Mandatory)] [string] $Bun, [ValidateRange(1, 180)] [int] $WaitMinutes = 150)

$ErrorActionPreference = 'Stop'
$ticketDir = $PSScriptRoot
$generatedDir = Join-Path $ticketDir '🗑️generated'
$preview2d = 'http://127.0.0.1:6167/'
$preview3d = 'http://127.0.0.1:6168/'
$receiptPath = ('🔌️plugin-modules','🏗️fem','🧾️receipt.json' | ForEach-Object { [Uri]::EscapeDataString($_) }) -join '/'
$deadline = (Get-Date).AddMinutes($WaitMinutes)
$previousDigest = '5b008d310a472522d8e5a7afbaf0e4a3400f24177b03c72cb0f078c18460db24'
function Get-PreviewDigest([string] $preview) {
    try { (Invoke-RestMethod -Uri ($preview + $receiptPath) -TimeoutSec 5).wasmSha256 }
    catch { $null }
}
do {
    $left = Get-PreviewDigest $preview2d
    $right = Get-PreviewDigest $preview3d
    if ($left -match '^[0-9a-f]{64}$' -and $left -eq $right -and $left -ne $previousDigest) { break }
    Start-Sleep -Seconds 15
} while ((Get-Date) -lt $deadline)
if ($left -notmatch '^[0-9a-f]{64}$' -or $left -ne $right -or $left -eq $previousDigest) { throw 'Both FEM candidate receipts were not present before the deadline' }
Write-Output "Validating WASM $left"
$cases = @(
    @{Name='draw'; File='fem2d-draw-region-smoke.ts'; Arguments=@('2d',$preview2d)},
    @{Name='first-draw'; File='fem2d-draw-region-smoke.ts'; Arguments=@('2d',$preview2d); Flag='FEM_FIRST_REGION_DRAW'},
    @{Name='boundary'; File='fem2d-canvas-boundary-smoke.ts'; Arguments=@('2d',$preview2d)},
    @{Name='settings-2d'; File='fem-analysis-settings-smoke.ts'; Arguments=@('2d',$preview2d)},
    @{Name='settings-3d'; File='fem-analysis-settings-smoke.ts'; Arguments=@('3d',$preview3d)},
    @{Name='mesh-2d'; File='fem-local-mesh-size-smoke.ts'; Arguments=@('2d',$preview2d); Flag='FEM_CROWDED_MESH'},
    @{Name='mesh-3d'; File='fem-local-mesh-size-smoke.ts'; Arguments=@('3d',$preview3d); Flag='FEM_CROWDED_MESH'},
    @{Name='thickness'; File='fem2d-region-thickness-smoke.ts'; Arguments=@($preview2d)},
    @{Name='solid'; File='fem3d-solid-authoring-smoke.ts'; Arguments=@('3d',$preview3d)},
    @{Name='draw-solid'; File='fem3d-draw-solid-smoke.ts'; Arguments=@('3d',$preview3d); Digest=$true},
    @{Name='mesh-window-2d'; File='fem-mesh-window-smoke.ts'; Arguments=@('2d',$preview2d)},
    @{Name='mesh-window-3d'; File='fem-mesh-window-smoke.ts'; Arguments=@('3d',$preview3d)},
    @{Name='mesh-inspector-2d'; File='fem-mesh-inspector-smoke.ts'; Arguments=@('2d',$preview2d)},
    @{Name='mesh-inspector-3d'; File='fem-mesh-inspector-smoke.ts'; Arguments=@('3d',$preview3d)},
    @{Name='face-viewport'; File='fem3d-face-support-smoke.ts'; Arguments=@($preview3d,'--canvas')}
)
$failed = 0
foreach ($test in $cases) {
    $arguments = $test.Arguments
    $testLog = Join-Path $generatedDir ("fem-authoring-13-browser-" + $test.Name + ".log")
    if ($test.Flag) { [Environment]::SetEnvironmentVariable($test.Flag, '1', 'Process') }
    if ($test.Digest) { [Environment]::SetEnvironmentVariable('FEM_EXPECTED_DIGEST', $left, 'Process') }
    try {
        & $Bun (Join-Path $ticketDir $test.File) @arguments *> $testLog
        $result = $LASTEXITCODE
    } finally {
        if ($test.Flag) { [Environment]::SetEnvironmentVariable($test.Flag, $null, 'Process') }
        if ($test.Digest) { [Environment]::SetEnvironmentVariable('FEM_EXPECTED_DIGEST', $null, 'Process') }
    }
    Write-Output ($test.Name + ' exit=' + $result)
    if ($result -ne 0) { $failed += 1 }
}
if ($failed) { throw "$failed browser scenarios failed" }

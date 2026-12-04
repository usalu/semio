param([ValidatePattern('^[a-z0-9-]+[.]log$')][string]$LogLeaf = 'fem-native-component-after-space-recovery.log')

$ErrorActionPreference = 'Stop'
$minimumFree = 20GB
$deadline = [DateTimeOffset]::UtcNow.AddHours(2)
while ((Get-PSDrive G).Free -lt $minimumFree) {
    if ([DateTimeOffset]::UtcNow -ge $deadline) { throw 'Scratch drive did not recover 20 GiB' }
    Start-Sleep -Seconds 10
}
$active = Get-CimInstance Win32_Process | Where-Object {
    $_.Name -match '^(cargo|rustc|rust-lld|link)\.exe$' -and
    $_.CommandLine -match '(G:[\\/]t[\\/]cwfg(?:[\\/]|\b)|semio-hub-wfc-component.*wasm32-wasip2)'
}
if ($active) { throw 'An existing compiler already owns the FEM scratch lane' }
Write-Output ("Resuming warm FEM component build with {0} GiB available" -f [math]::Round((Get-PSDrive G).Free / 1GB, 1))
& (Join-Path $PSScriptRoot 'wfc-work-grant-build.ps1') -Resume -Package 'semio-hub-fem-component' -LogLeaf $LogLeaf
exit $LASTEXITCODE

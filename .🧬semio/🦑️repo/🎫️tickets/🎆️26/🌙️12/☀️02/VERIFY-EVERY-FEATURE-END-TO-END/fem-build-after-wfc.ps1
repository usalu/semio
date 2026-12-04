param([int]$CargoProcessId,[string]$ExpectedStart)
$ErrorActionPreference = 'Stop'
$owner = Get-Process -Id $CargoProcessId -ErrorAction SilentlyContinue
if ($owner -and $owner.ProcessName -eq 'cargo' -and $owner.StartTime.ToString('o').StartsWith($ExpectedStart)) {
    while (!$owner.HasExited) { [void]$owner.WaitForExit(60000) }
}
Write-Output 'Previous WFC Cargo process released the warm lane'
& (Join-Path $PSScriptRoot 'wfc-work-grant-build.ps1') -Resume -Package 'semio-hub-fem-component' -LogLeaf 'fem-browser-current-local-build.log'
exit $LASTEXITCODE

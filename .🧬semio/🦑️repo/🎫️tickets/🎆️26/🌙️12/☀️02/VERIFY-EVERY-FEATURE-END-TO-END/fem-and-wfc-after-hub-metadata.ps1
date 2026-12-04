param(
    [Parameter(Mandatory)][int]$MetadataProcessId,
    [Parameter(Mandatory)][long]$MetadataStarted
)
$ErrorActionPreference = 'Stop'
$metadata = Get-CimInstance Win32_Process -Filter ('ProcessId=' + $MetadataProcessId)
if ($metadata -and ([DateTimeOffset]$metadata.CreationDate).ToUnixTimeMilliseconds() -eq $MetadataStarted) {
    if ($metadata.Name -ne 'pwsh.exe' -or $metadata.CommandLine -notmatch 'hub-lock-results-reconcile/locked-metadata\.json') {
        throw 'Hub metadata process identity changed'
    }
    $owner = Get-Process -Id $MetadataProcessId -ErrorAction SilentlyContinue
    if ($owner -and ([DateTimeOffset]$owner.StartTime).ToUnixTimeMilliseconds() -eq $MetadataStarted) {
        Write-Output 'Waiting for the verified Hub metadata command to release Cargo'
        $owner.WaitForExit()
    }
}
$generated = Join-Path $PSScriptRoot '🗑️generated'
$resolved = Join-Path $generated 'hub-lock-results-reconcile/locked-metadata.json'
if (!(Test-Path -LiteralPath $resolved -PathType Leaf) -or (Get-Item -LiteralPath $resolved).Length -eq 0) {
    throw 'Hub metadata did not resolve with the provided lock'
}
$runner = Join-Path $PSScriptRoot 'wfc-work-grant-build.ps1'
$ErrorActionPreference = 'Continue'
& powershell.exe -NoProfile -File $runner -Resume -Package 'semio-hub-fem-component' -LogLeaf 'fem-native-component-results-replay.log'
$fem = $LASTEXITCODE
Write-Output "FEM process exit $fem"
& powershell.exe -NoProfile -File $runner -Resume -Package 'semio-hub-wfc-component' -LogLeaf 'wfc-grid3d-app-completion-retry.log'
$wfc = $LASTEXITCODE
Write-Output "WFC process exit $wfc"
if ($fem -ne 0) { exit $fem }
exit $wfc

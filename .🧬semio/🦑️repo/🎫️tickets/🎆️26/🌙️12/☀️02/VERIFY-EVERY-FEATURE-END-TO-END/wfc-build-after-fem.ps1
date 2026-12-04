param([int]$FemOwnerId, [long]$FemOwnerStartMilliseconds)
$ErrorActionPreference = 'Stop'
$existing = Get-CimInstance Win32_Process -Filter ('ProcessId=' + $FemOwnerId)
if ($existing) {
    $observed = ([DateTimeOffset]$existing.CreationDate).ToUnixTimeMilliseconds()
    if ($observed -ne $FemOwnerStartMilliseconds -or $existing.Name -ne 'pwsh.exe' -or
        $existing.CommandLine -notmatch 'wfc-work-grant-build\.ps1.*-Package semio-hub-fem-component -LogLeaf fem-browser-current-local-repair\.log') {
        throw 'The FEM warm target owner did not match the recorded process'
    }
    $owner = Get-Process -Id $FemOwnerId -ErrorAction SilentlyContinue
    if ($owner) {
        Write-Output 'Waiting for the verified FEM owner to release the warm target'
        $owner.WaitForExit()
    }
}
& (Join-Path $PSScriptRoot 'wfc-work-grant-build.ps1') -Resume -Package 'semio-hub-wfc-component' -LogLeaf 'wfc-grid3d-app-completion-build.log'
exit $LASTEXITCODE

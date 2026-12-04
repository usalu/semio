param([Parameter(Mandatory)][int]$FemBuildProcessId, [Parameter(Mandatory)][long]$FemBuildStarted)
$ErrorActionPreference = 'Stop'
$previous = Get-CimInstance Win32_Process -Filter ('ProcessId=' + $FemBuildProcessId)
if ($previous -and ([DateTimeOffset]$previous.CreationDate).ToUnixTimeMilliseconds() -eq $FemBuildStarted) {
    if ($previous.Name -ne 'powershell.exe' -or $previous.CommandLine -notmatch 'wfc-work-grant-build\.ps1.*-Package semio-hub-fem-component') {
        throw 'The FEM warm target owner did not match the recorded process'
    }
    $owner = Get-Process -Id $previous.ProcessId -ErrorAction SilentlyContinue
    if ($owner -and ([DateTimeOffset]$owner.StartTime).ToUnixTimeMilliseconds() -eq $FemBuildStarted) {
        Write-Output 'Waiting for the verified FEM owner to release the warm component lane'
        $owner.WaitForExit()
    }
}
& (Join-Path $PSScriptRoot 'wfc-work-grant-build.ps1') -Resume -Package 'semio-hub-wfc-component' -LogLeaf 'wfc-grid3d-app-completion-build.log'
exit $LASTEXITCODE

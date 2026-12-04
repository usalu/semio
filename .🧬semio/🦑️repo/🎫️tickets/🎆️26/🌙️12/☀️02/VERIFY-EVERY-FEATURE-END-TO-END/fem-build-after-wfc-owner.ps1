$ErrorActionPreference = 'Stop'
$previous = Get-CimInstance Win32_Process -Filter 'ProcessId=21376'
if (-not $previous -or $previous.Name -ne 'powershell.exe' -or $previous.CommandLine -notmatch 'wfc-build-after-current-fem\.ps1.*-FemBuildProcessId 45556') { throw 'Expected WFC controller is absent' }
$owner = Get-Process -Id $previous.ProcessId
if (([DateTimeOffset]$owner.StartTime).ToUnixTimeMilliseconds() -ne ([DateTimeOffset]$previous.CreationDate).ToUnixTimeMilliseconds()) { throw 'WFC controller identity changed' }
Write-Output 'Waiting for WFC controller to release the warm component lane'
$owner.WaitForExit()
& (Join-Path $PSScriptRoot 'wfc-work-grant-build.ps1') -Resume -Package 'semio-hub-fem-component' -LogLeaf 'fem-native-component-viewer-replay.log'
exit $LASTEXITCODE

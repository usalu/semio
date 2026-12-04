
$process=Get-CimInstance Win32_Process -Filter 'ProcessId=67172'
if($process) {
  $children=@(Get-CimInstance Win32_Process -Filter 'ParentProcessId=67172')
  if($process.Name -ne 'bun.exe' -or !$process.CommandLine.Contains('wfc-accept-grid3d-after-link.mjs') -or !$process.CommandLine.Contains('wfc-after-owner-loss-pwsh.log') -or $children.Count) { throw 'Watcher identity or child processes changed' }
  Stop-Process -Id 67172 -ErrorAction Stop
}

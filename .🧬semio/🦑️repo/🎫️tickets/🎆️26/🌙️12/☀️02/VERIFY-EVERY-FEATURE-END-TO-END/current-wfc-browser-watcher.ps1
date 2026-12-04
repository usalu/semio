
$process=Get-CimInstance Win32_Process -Filter 'ProcessId=67172'
if($process) {
  $children=@(Get-CimInstance Win32_Process -Filter 'ParentProcessId=67172' | Select-Object ProcessId,Name)
  [pscustomobject]@{pid=$process.ProcessId;name=$process.Name;matching=$process.CommandLine.Contains('wfc-accept-grid3d-after-link.mjs') -and $process.CommandLine.Contains('wfc-after-owner-loss-pwsh.log');children=$children} | ConvertTo-Json -Compress
}

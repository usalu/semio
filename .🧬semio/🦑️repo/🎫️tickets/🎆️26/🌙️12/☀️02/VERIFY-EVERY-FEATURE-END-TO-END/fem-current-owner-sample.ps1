$ids = @(73556,62876,78524,69368,43156)
function Get-ProjectSample {
  $all = Get-CimInstance Win32_Process
  $selected = [Collections.Generic.HashSet[int]]::new()
  foreach ($id in $ids) { [void]$selected.Add($id) }
  for ($depth=0; $depth -lt 7; $depth++) {
    foreach ($process in $all) {
      if ($selected.Contains([int]$process.ParentProcessId)) { [void]$selected.Add([int]$process.ProcessId) }
    }
  }
  $all | Where-Object { $selected.Contains([int]$_.ProcessId) } | Select-Object ProcessId,ParentProcessId,Name,UserModeTime,KernelModeTime,ReadTransferCount,WriteTransferCount
}
$before = @(Get-ProjectSample)
Start-Sleep -Seconds 3
$after = @(Get-ProjectSample)
foreach ($p in $after) {
  $old = $before | Where-Object ProcessId -eq $p.ProcessId | Select-Object -First 1
  if ($old) {
    [PSCustomObject]@{ processId=$p.ProcessId; parentId=$p.ParentProcessId; name=$p.Name; cpuSec=($p.UserModeTime+$p.KernelModeTime-$old.UserModeTime-$old.KernelModeTime)/10000000; readBytes=$p.ReadTransferCount-$old.ReadTransferCount; writtenBytes=$p.WriteTransferCount-$old.WriteTransferCount }
  } else {
    [PSCustomObject]@{ processId=$p.ProcessId; parentId=$p.ParentProcessId; name=$p.Name }
  }
}
Get-PSDrive C,G | Select-Object Name,Free


$processes=Get-CimInstance Win32_Process
$wanted=@(69956)
for($depth=0;$depth -lt 7;$depth++) {
  $wanted=@($wanted + @($processes | Where-Object { $wanted -contains $_.ParentProcessId } | ForEach-Object ProcessId) | Select-Object -Unique)
}
foreach($process in $processes) {
  if($wanted -notcontains $process.ProcessId -or $process.Name -notmatch '^(rustc|rust-lld|cargo)\.exe$') { continue }
  $line=$process.CommandLine
  $crate=[regex]::Match($line,'--crate-name\s+([^\s]+)').Groups[1].Value
  $flags=@([regex]::Matches($line,'(?:opt-level|codegen-units|linker-plugin-lto|lto|embed-bitcode|debuginfo)=[^\s]+') | ForEach-Object Value)
  [pscustomobject]@{pid=$process.ProcessId;name=$process.Name;crate=$crate;flags=$flags;workingSetBytes=$process.WorkingSetSize;writeBytes=$process.WriteTransferCount;cpuMs=([double]$process.UserModeTime+[double]$process.KernelModeTime)/10000} | ConvertTo-Json -Compress
}

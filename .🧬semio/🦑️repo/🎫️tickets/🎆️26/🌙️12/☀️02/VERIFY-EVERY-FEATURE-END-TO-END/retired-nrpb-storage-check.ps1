$root = 'G:\t\nrpb'
$processes = @(Get-CimInstance Win32_Process | Where-Object {
  $_.ProcessId -ne $PID -and ($_.CommandLine -replace '/', '\') -match [regex]::Escape($root)
} | Select-Object ProcessId,ParentProcessId,Name)
$directory = Get-Item -LiteralPath 'G:\t\nrpb\debug\build' -ErrorAction Stop
$drive = Get-PSDrive -Name G
[PSCustomObject]@{free=$drive.Free;source=$directory.FullName;attributes=$directory.Attributes.ToString();related=$processes} | ConvertTo-Json -Compress
if ($processes.Count -ne 0) { exit 3 }
if ($directory.FullName -ne 'G:\t\nrpb\debug\build' -or ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) { exit 4 }

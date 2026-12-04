
$root = 'G:\t\fwl'
$expected = Join-Path $root 'build\debug\build'
$processes = @(Get-CimInstance Win32_Process | Where-Object {
  $_.ProcessId -ne $PID -and ($_.CommandLine -replace '/', '\') -match [regex]::Escape($root)
} | Select-Object ProcessId,ParentProcessId,Name)
$directory = Get-Item -LiteralPath $expected -ErrorAction Stop
[PSCustomObject]@{free=(Get-PSDrive -Name G).Free;source=$directory.FullName;attributes=$directory.Attributes.ToString();related=$processes} | ConvertTo-Json -Compress
if ($processes.Count -ne 0) { exit 3 }
if ($directory.FullName -ne $expected -or ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) { exit 4 }

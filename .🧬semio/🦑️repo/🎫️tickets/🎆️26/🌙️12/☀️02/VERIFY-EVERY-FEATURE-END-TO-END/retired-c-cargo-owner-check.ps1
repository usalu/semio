$ids = @('bulkchk', 'replace', 'reb')
$rows = @()
$processes = @(Get-CimInstance Win32_Process)
foreach ($id in $ids) {
  $base = "C:\t\$id"
  $root = Join-Path $base 'debug\build'
  $directory = Get-Item -LiteralPath $root -ErrorAction Stop
  if ($directory.FullName -ne $root -or ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) { exit 3 }
  $references = @($processes | Where-Object { $_.ProcessId -ne $PID -and ($_.CommandLine -replace '/', '\') -match [regex]::Escape($base) } | Select-Object ProcessId,ParentProcessId,Name)
  $rows += [PSCustomObject]@{root=$directory.FullName; related=$references}
}
[PSCustomObject]@{ free=(Get-PSDrive C).Free; lanes=$rows } | ConvertTo-Json -Compress -Depth 5
if (@($rows | Where-Object { $_.related.Count -gt 0 }).Count -ne 0) { exit 4 }

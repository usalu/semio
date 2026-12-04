
$processes=Get-CimInstance Win32_Process
$matches=@($processes | Where-Object { $_.ProcessId -ne $PID -and $_.Name -match '^(repo|bun|powershell|pwsh|node)\.exe$' -and $_.CommandLine -match 'backup-restore-drill' })
$matches | Select-Object ProcessId,ParentProcessId,Name,@{Name='Started';Expression={$_.CreationDate.ToUniversalTime().ToString('o')}} | ConvertTo-Json -Compress

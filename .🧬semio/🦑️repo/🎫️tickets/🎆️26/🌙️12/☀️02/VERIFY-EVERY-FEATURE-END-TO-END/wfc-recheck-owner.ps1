
$all=Get-CimInstance Win32_Process
$wanted=@($all | Where-Object { $_.Name -match '^(cargo|rustc|rust-lld|powershell|pwsh|bun|repo)\.exe$' -and ($_.ProcessId -eq 78524 -or $_.CommandLine -match 'cwfg|semio-hub-wfc-component|wfc-work-grant-build\.ps1' -or ($_.Name -match '^(cargo|rustc|rust-lld)\.exe$' -and $_.ParentProcessId -eq 78524)) -and $_.CommandLine -notmatch 'wfc-recheck-owner|CurrentNativeAndWfcOwner' })
$wanted | Select-Object ProcessId,ParentProcessId,Name,@{Name='target';Expression={ ($_.CommandLine -match 'cwfg') }},@{Name='wfc';Expression={ ($_.CommandLine -match 'semio-hub-wfc-component|wfc-work-grant-build\.ps1') }} | ConvertTo-Json -Compress
if(Test-Path -LiteralPath 'G:/t/cwfg/wasm32-wasip2/prototype') { Get-ChildItem -LiteralPath 'G:/t/cwfg/wasm32-wasip2/prototype' -Filter '*wfc*' -File | Select-Object Name,Length,LastWriteTimeUtc | ConvertTo-Json -Compress }

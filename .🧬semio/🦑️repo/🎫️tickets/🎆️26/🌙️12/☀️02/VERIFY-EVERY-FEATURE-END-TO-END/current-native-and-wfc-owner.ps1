
$all=Get-CimInstance Win32_Process
$owners=@($all | Where-Object { $_.CommandLine -match 'wfc-after-hub-lock-refresh-fresh|wfc-work-grant-build\.ps1.*semio-hub-wfc-component|framework-renderer-wgpu:native-build' -and $_.Name -match 'repo|bun|powershell|pwsh' })
$owners | Select-Object ProcessId,ParentProcessId,Name,@{Name='wfc';Expression={$_.CommandLine -match 'wfc-' }},@{Name='native';Expression={$_.CommandLine -match 'framework-renderer-wgpu:native-build' }} | ConvertTo-Json -Compress
$raw='G:/t/cwfg/wasm32-wasip2/prototype/semio_hub_wfc_component.wasm'
if(Test-Path -LiteralPath $raw){Get-Item -LiteralPath $raw | Select-Object Length,LastWriteTimeUtc | ConvertTo-Json -Compress}

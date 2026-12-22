# 💓️ The life task of the worker status install: `start` registers and starts the new tray program once under the interactive principal of the account with `--life <marker>`, `look` prints its state and last result, `drop` stops and removes it. The installer drains the running task only after the marker exists. @see ./🟦️.ts
param(
    [Parameter(Mandatory)][ValidateSet('start', 'look', 'drop')][string]$Action,
    [string]$App,
    [string]$Marker
)

$ErrorActionPreference = 'Stop'
$task = 'semio-fleet-worker-status-life'
switch ($Action) {
    'start' {
        if (-not $App -or -not $Marker) { throw 'start needs -App and -Marker' }
        New-Item -ItemType Directory -Path (Split-Path $Marker) -Force | Out-Null
        $user = [Security.Principal.WindowsIdentity]::GetCurrent().Name
        $principal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited
        $settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit (New-TimeSpan -Minutes 10) -MultipleInstances IgnoreNew -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -Hidden
        $lifeAction = New-ScheduledTaskAction -Execute $App -Argument ('--life "' + $Marker + '"') -WorkingDirectory (Split-Path $App)
        Register-ScheduledTask -TaskName $task -Action $lifeAction -Settings $settings -Principal $principal -Force | Out-Null
        Start-ScheduledTask -TaskName $task
    }
    'look' {
        $found = Get-ScheduledTask -TaskName $task -ErrorAction SilentlyContinue
        if (-not $found) { 'State=Absent'; return }
        "State=$($found.State)"
        "LastTaskResult=$((Get-ScheduledTaskInfo -TaskName $task).LastTaskResult)"
    }
    'drop' {
        if (Get-ScheduledTask -TaskName $task -ErrorAction SilentlyContinue) {
            Stop-ScheduledTask -TaskName $task -ErrorAction SilentlyContinue
            Unregister-ScheduledTask -TaskName $task -Confirm:$false
        }
    }
}

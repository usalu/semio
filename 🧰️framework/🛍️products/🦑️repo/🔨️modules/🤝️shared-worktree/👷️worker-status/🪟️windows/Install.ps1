param(
    [Parameter(Mandatory)][string]$Worktree,
    [switch]$VerifyOnly,
    [switch]$Stage
)

$ErrorActionPreference = 'Stop'
$Worktree = (Resolve-Path -LiteralPath $Worktree).Path
$fleet = Join-Path $env:LOCALAPPDATA 'semio\fleet'
$sources = @((Join-Path $PSScriptRoot 'Activity.cs'), (Join-Path $PSScriptRoot 'Program.cs'), (Join-Path $PSScriptRoot 'Services.cs'), (Join-Path $PSScriptRoot 'Topology.cs'), (Join-Path $PSScriptRoot 'Machines.cs'), (Join-Path $PSScriptRoot 'Storage.cs'), (Join-Path $PSScriptRoot 'Accounts.cs'), (Join-Path $PSScriptRoot 'Dashboard.cs'))
$sha = [Security.Cryptography.SHA256]::Create()
try {
    $hashes = ($sources | ForEach-Object { (Get-FileHash -LiteralPath $_).Hash }) -join ''
    $digest = ([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::ASCII.GetBytes($hashes)))).Replace('-', '').Substring(0, 16)
} finally {
    $sha.Dispose()
}
$homeDirectory = Join-Path $fleet "worker-status\$digest"
New-Item -ItemType Directory -Path $homeDirectory -Force | Out-Null
$app = Join-Path $homeDirectory 'SemioWorkerStatus.exe'
if (-not (Test-Path -LiteralPath $app)) {
    $compiler = Join-Path ([Runtime.InteropServices.RuntimeEnvironment]::GetRuntimeDirectory()) 'csc.exe'
    if (-not (Test-Path -LiteralPath $compiler)) {
        $compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
    }
    $temporary = Join-Path $homeDirectory "compile-$PID.exe"
    try {
        & $compiler /nologo /target:winexe /codepage:65001 /optimize+ /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:System.Web.Extensions.dll /r:System.ServiceProcess.dll "/out:$temporary" @sources
        if ($LASTEXITCODE -ne 0) { throw 'Worker status compilation failed' }
        try { [IO.File]::Move($temporary, $app) } catch [IO.IOException] {
            if (-not (Test-Path -LiteralPath $app)) { throw }
        }
    } finally {
        if (Test-Path -LiteralPath $temporary) { Remove-Item -LiteralPath $temporary }
    }
}
$fixture = Join-Path (Split-Path $PSScriptRoot) '🧪️activity.json'
$start = [Diagnostics.ProcessStartInfo]::new($app, ('--self-test "' + $fixture + '"'))
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardError = $true
$smoke = [Diagnostics.Process]::Start($start)
try {
    $diagnostic = $smoke.StandardError.ReadToEnd()
    $smoke.WaitForExit()
    if ($smoke.ExitCode -ne 0) { throw "Worker status self-test failed ($($smoke.ExitCode)) $diagnostic" }
} finally {
    $smoke.Dispose()
}
if ($VerifyOnly) { $app; return }
if ($Stage) {
    $current = Join-Path (Split-Path $homeDirectory) 'SemioWorkerStatus.exe'
    $task = Get-ScheduledTask -TaskName 'semio-fleet-worker-status' -ErrorAction SilentlyContinue
    $change = -not $task -or $task.State -ne 'Running' -or $task.Actions[0].Execute -ne $current -or -not (Test-Path -LiteralPath $current) -or (Get-FileHash -LiteralPath $current).Hash -ne (Get-FileHash -LiteralPath $app).Hash
    ConvertTo-Json -Compress @{ app = $app; change = [bool]$change }
    return
}

$user = [Security.Principal.WindowsIdentity]::GetCurrent().Name
$principal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $user
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1) -MultipleInstances IgnoreNew -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -Hidden
$statusTask = 'semio-fleet-worker-status'
$installDirectory = Split-Path $homeDirectory
$installed = Join-Path $installDirectory 'SemioWorkerStatus.exe'
$replace = -not (Test-Path -LiteralPath $installed) -or (Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash -LiteralPath $app).Hash
$statusAction = New-ScheduledTaskAction -Execute $installed -Argument ('--status "' + $Worktree + '"') -WorkingDirectory $installDirectory
$previousStatus = Get-ScheduledTask -TaskName $statusTask -ErrorAction SilentlyContinue
$previousAction = if ($previousStatus) { $previousStatus.Actions[0] }
if ($previousStatus -and ($replace -or $previousAction.Execute -ne $installed)) {
    $previousProcesses = Get-CimInstance Win32_Process -Filter "Name='SemioWorkerStatus.exe'" |
        Where-Object { $_.ExecutablePath -eq $previousStatus.Actions[0].Execute -and $_.CommandLine -match '\s--status\s' }
    Stop-ScheduledTask -TaskName $statusTask
    foreach ($process in $previousProcesses) { Wait-Process -Id $process.ProcessId -Timeout 5 -ErrorAction SilentlyContinue }
}
$next = Join-Path $installDirectory "status-$PID.next"
$backup = Join-Path $installDirectory "status-$PID.previous"
try {
    if ($replace) {
        Copy-Item -LiteralPath $app -Destination $next
        if (Test-Path -LiteralPath $installed) { [IO.File]::Replace($next, $installed, $backup) }
        else { [IO.File]::Move($next, $installed) }
    }
    Register-ScheduledTask -TaskName $statusTask -Action $statusAction -Trigger $trigger -Settings $settings -Principal $principal -Force | Out-Null
    Start-ScheduledTask -TaskName $statusTask
    Start-Sleep -Milliseconds 750
    if ((Get-ScheduledTask -TaskName $statusTask).State -ne 'Running') {
        Start-ScheduledTask -TaskName $statusTask
        Start-Sleep -Milliseconds 750
        if ((Get-ScheduledTask -TaskName $statusTask).State -ne 'Running') { throw 'Worker status task did not stay running' }
    }
} catch {
    if ($previousAction) {
        Stop-ScheduledTask -TaskName $statusTask -ErrorAction SilentlyContinue
        if (Test-Path -LiteralPath $backup) { [IO.File]::Replace($backup, $installed, $next) }
        Set-ScheduledTask -TaskName $statusTask -Action $previousAction | Out-Null
        Start-ScheduledTask -TaskName $statusTask
    }
    throw
} finally {
    foreach ($temporary in $next, $backup) {
        if (Test-Path -LiteralPath $temporary) { Remove-Item -LiteralPath $temporary }
    }
}

$installed

# SPDX-License-Identifier: AGPL-3.0-only
# 🐕️ Root-level (SYSTEM) liveness watchdog of a fleet worker on Windows, the twin of watchdog.sh with the same policy.json, probes, decision and thresholds.
# 🧭️ Usage: powershell -File watchdog.ps1 [run | tick | evidence | probes | decide -State <file> -At <s> -Uptime <s> -Failed <0|1>]
#   run       forever: one tick every intervalSeconds (the scheduled task starts it at boot and again every minute, a running copy ignores that);
#   decide    the decision alone, state in -State as JSON (the language-agnostic tests drive it).
# The decision is the same as decideWatchdogV1 (../🟦️.ts) and decide() of ./🐚️.sh: ../🧪️tests/🔣️.json holds the steps all three answer alike.
param([Parameter(Position = 0)][string]$Command = 'run', [string]$State, [long]$At, [long]$Uptime, [int]$Failed)
$ErrorActionPreference = 'Stop'
$Here = Split-Path -Parent $MyInvocation.MyCommand.Path
$PolicyPath = if ($env:WATCHDOG_POLICY) { $env:WATCHDOG_POLICY } else { Join-Path $Here 'policy.json' }
$Policy = Get-Content -Raw -Encoding UTF8 $PolicyPath | ConvertFrom-Json
$L = $Policy.limits
$StateDirectory = if ($env:WATCHDOG_STATE_DIR) { $env:WATCHDOG_STATE_DIR } else { $Policy.paths.windowsState }
$EvidenceDirectory = if ($env:WATCHDOG_EVIDENCE_DIR) { $env:WATCHDOG_EVIDENCE_DIR } else { $Policy.paths.windowsEvidence }

<# 🐕️ The decision of one tick (see decideWatchdogV1): returns the action and the next state. #>
function Get-WatchdogDecision($Limits, $Previous, [long]$Now, [long]$UptimeSeconds, [bool]$Bad) {
  $kept = @($Previous.reboots | Where-Object { ($Now - $_) -lt $Limits.rebootWindowSeconds })
  $zero = @{ failures = 0; since = 0; stage = 'ok'; stageAt = 0; reboots = $kept }
  if ($UptimeSeconds -lt $Limits.bootGraceSeconds -or -not $Bad) { return @{ action = 'none'; state = $zero } }
  $failures = [int]$Previous.failures + 1
  $since = if ([int]$Previous.failures -eq 0) { $Now } else { [long]$Previous.since }
  $next = @{ failures = $failures; since = $since; stage = $Previous.stage; stageAt = [long]$Previous.stageAt; reboots = $kept }
  $action = 'none'
  switch ($Previous.stage) {
    'ok' { if ($failures -ge $Limits.failureThreshold -and ($Now - $since) -ge $Limits.windowSeconds) { $action = 'evidence'; $next.stage = 'evidence'; $next.stageAt = $Now } }
    'evidence' { $action = 'detach'; $next.stage = 'detach'; $next.stageAt = $Now }
    default {
      if ($Previous.stage -eq 'detach' -and ($Now - [long]$Previous.stageAt) -lt $Limits.graceSeconds) { break }
      if ($kept.Count -lt $Limits.maxReboots) { $action = 'reboot'; $next.stage = 'detach'; $next.stageAt = $Now; $next.reboots = @($kept) + @($Now) }
      elseif ($Previous.stage -eq 'detach') { $action = 'rate-limited'; $next.stage = 'held'; $next.stageAt = $Now }
    }
  }
  return @{ action = $action; state = $next }
}

function Read-WatchdogState([string]$Path) {
  $zero = [pscustomobject]@{ failures = 0; since = 0; stage = 'ok'; stageAt = 0; reboots = @() }
  if (-not (Test-Path -LiteralPath $Path)) { return $zero }
  try { $value = Get-Content -Raw -Encoding UTF8 $Path | ConvertFrom-Json; if ($null -eq $value.stage) { return $zero }; return $value } catch { return $zero }
}
function Write-WatchdogState([string]$Path, $Value) {
  New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Path) | Out-Null
  $json = [pscustomobject]@{ failures = $Value.failures; since = $Value.since; stage = $Value.stage; stageAt = $Value.stageAt; reboots = @($Value.reboots) } | ConvertTo-Json -Compress
  Set-Content -LiteralPath "$Path.new" -Value $json -Encoding UTF8
  Move-Item -Force -LiteralPath "$Path.new" -Destination $Path
}
function Get-WatchdogConf([string]$Key) {
  $file = Join-Path $Here 'watchdog.conf'
  if (-not (Test-Path -LiteralPath $file)) { return '' }
  foreach ($line in Get-Content -Encoding UTF8 $file) { if ($line.StartsWith("$Key=")) { return $line.Substring($Key.Length + 1).Trim() } }
  return ''
}

<# ⏱️ Runs a script block in a runspace with a hard time limit: returns the output, or $null (and $false in $script:TimedOut) when it did not end; a block stuck in the kernel is abandoned, never waited for. #>
function Invoke-Bounded([scriptblock]$Block, [object[]]$Arguments, [int]$Seconds) {
  $shell = [powershell]::Create().AddScript($Block.ToString())
  foreach ($argument in $Arguments) { $shell.AddArgument($argument) | Out-Null }
  $handle = $shell.BeginInvoke()
  if ($handle.AsyncWaitHandle.WaitOne($Seconds * 1000)) { $script:TimedOut = $false; try { $output = $shell.EndInvoke($handle) } catch { $output = $null; $script:TimedOut = $true }; $shell.Dispose(); return $output }
  $script:TimedOut = $true
  return $null
}

$Probes = @{
  exec = { cmd.exe /d /c exit 0; $LASTEXITCODE -eq 0 }
  home = { param($path) [bool]$path -and (Test-Path -LiteralPath $path) -and ($null -ne (Get-Item -LiteralPath $path -Force)) }
  worktree = { param($tree) [bool]$tree -and (Test-Path -LiteralPath $tree) -and ($null -ne (Get-Item -LiteralPath $tree -Force)) }
  state = { param($directory) if (-not $directory -or -not (Test-Path -LiteralPath $directory)) { return $false }; $file = Join-Path $directory ".watchdog-probe-$PID"; $stream = [IO.File]::Open($file, 'Create', 'Write', 'None'); try { $stream.WriteByte(120); $stream.Flush($true) } finally { $stream.Dispose() }; Remove-Item -LiteralPath $file -Force; -not (Test-Path -LiteralPath $file) }
  ssh = { param($port) if (-not $port) { return $false }; $client = New-Object Net.Sockets.TcpClient; try { $client.Connect('localhost', [int]$port); $stream = $client.GetStream(); $stream.ReadTimeout = 5000; $buffer = New-Object byte[] 4; $count = $stream.Read($buffer, 0, 4); $count -eq 4 -and [Text.Encoding]::ASCII.GetString($buffer) -eq 'SSH-' } finally { $client.Dispose() } }
}

<# 🩺️ Runs every declared probe in a runspace of its own with probeTimeoutSeconds as the hard limit and returns the ids that failed. A probe other than exec counts only after it succeeded once on this machine (a marker in the state directory). #>
function Invoke-WatchdogProbes {
  $arguments = @{ exec = @(); home = @(Get-WatchdogConf 'home'); worktree = @(Get-WatchdogConf 'worktree'); state = @(Get-WatchdogConf 'state'); ssh = @(Get-WatchdogConf 'sshPort') }
  $running = @{}
  foreach ($id in $Policy.probes) {
    $shell = [powershell]::Create().AddScript($Probes[$id].ToString())
    foreach ($argument in $arguments[$id]) { $shell.AddArgument($argument) | Out-Null }
    $running[$id] = @{ shell = $shell; handle = $shell.BeginInvoke() }
  }
  $deadline = (Get-Date).AddSeconds($L.probeTimeoutSeconds)
  foreach ($id in $Policy.probes) { $left = [int][Math]::Max(0, ($deadline - (Get-Date)).TotalMilliseconds); [void]$running[$id].handle.AsyncWaitHandle.WaitOne($left) }
  $failed = @()
  New-Item -ItemType Directory -Force -Path $StateDirectory | Out-Null
  foreach ($id in $Policy.probes) {
    $marker = Join-Path $StateDirectory "seen.$id"
    $ok = $false
    if ($running[$id].handle.IsCompleted) { try { $ok = (@($running[$id].shell.EndInvoke($running[$id].handle)) | Select-Object -Last 1) -eq $true } catch { $ok = $false }; $running[$id].shell.Dispose() }
    if ($ok) { Set-Content -LiteralPath $marker -Value '' } elseif ($id -eq 'exec' -or (Test-Path -LiteralPath $marker)) { $failed += $id }
  }
  return $failed
}

function Write-WatchdogLog([string]$Line) {
  New-Item -ItemType Directory -Force -Path $EvidenceDirectory | Out-Null
  $log = Join-Path $EvidenceDirectory 'decisions.log'
  if ((Test-Path -LiteralPath $log) -and (Get-Item -LiteralPath $log).Length -gt $L.logMaxBytes) { Move-Item -Force -LiteralPath $log -Destination "$log.1" }
  Add-Content -LiteralPath $log -Value ('{0} {1}' -f (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ'), $Line) -Encoding UTF8
}
function Get-WatchdogText([string]$Key, [long]$Seconds) {
  $parts = foreach ($language in 'en', 'de') { $Policy.texts."$language$Key".Replace('{seconds}', "$Seconds").Replace('{directory}', $EvidenceDirectory).Replace('{count}', "$($L.maxReboots)").Replace('{hours}', "$([int]($L.rebootWindowSeconds / 3600))") }
  return $parts -join ' / '
}

<# 🧾️ Captures the diagnostics of a wedged machine into a new directory below the evidence directory and keeps the newest evidenceKeep of them. #>
function Save-WatchdogEvidence([string]$Label) {
  $directory = Join-Path $EvidenceDirectory ('{0}-{1}' -f (Get-Date).ToUniversalTime().ToString('yyyyMMddTHHmmssZ'), $Label)
  New-Item -ItemType Directory -Force -Path $directory | Out-Null
  $captures = [ordered]@{
    processes = { Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 40 Id, ProcessName, WorkingSet64, CPU | Format-Table -AutoSize | Out-String -Width 200 }
    os = { Get-CimInstance Win32_OperatingSystem | Select-Object LastBootUpTime, FreePhysicalMemory, TotalVisibleMemorySize | Format-List | Out-String }
    volumes = { Get-Volume | Format-Table -AutoSize | Out-String -Width 200 }
    disks = { Get-Disk | Format-Table -AutoSize | Out-String -Width 200 }
    listeners = { Get-NetTCPConnection -State Listen | Select-Object LocalAddress, LocalPort, OwningProcess | Format-Table -AutoSize | Out-String -Width 200 }
    events = { Get-WinEvent -LogName System -MaxEvents 150 | Select-Object TimeCreated, Id, ProviderName, LevelDisplayName, Message | Format-List | Out-String -Width 200 }
  }
  foreach ($name in $captures.Keys) {
    $text = Invoke-Bounded $captures[$name] @() $L.commandSeconds
    if ($script:TimedOut) { $text = "timed out after $($L.commandSeconds) s" }
    $text = [string]$text
    if ($text.Length -gt $L.evidenceMaxBytes) { $text = $text.Substring(0, $L.evidenceMaxBytes) }
    Set-Content -LiteralPath (Join-Path $directory "$name.txt") -Value $text -Encoding UTF8
  }
  $old = @(Get-ChildItem -LiteralPath $EvidenceDirectory -Directory | Where-Object { $_.Name -match '^\d{8}T' } | Sort-Object Name)
  if ($old.Count -gt $L.evidenceKeep) { $old | Select-Object -First ($old.Count - $L.evidenceKeep) | ForEach-Object { Remove-Item -Recurse -Force -LiteralPath $_.FullName } }
}

function Invoke-WatchdogTick {
  New-Item -ItemType Directory -Force -Path $StateDirectory, $EvidenceDirectory | Out-Null
  $at = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
  $uptime = [long]((Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalSeconds
  $failed = @(Invoke-WatchdogProbes)
  $statePath = Join-Path $StateDirectory 'state.json'
  $decision = Get-WatchdogDecision $L (Read-WatchdogState $statePath) $at $uptime ($failed.Count -gt 0)
  Write-WatchdogState $statePath $decision.state
  Set-Content -LiteralPath (Join-Path $StateDirectory 'heartbeat') -Value $at
  if ($failed.Count -gt 0) { Write-WatchdogLog ("failed probes: {0} (failures {1}, action {2})" -f ($failed -join ' '), $decision.state.failures, $decision.action) }
  $seconds = $at - [long]$decision.state.since
  switch ($decision.action) {
    'evidence' { Write-WatchdogLog (Get-WatchdogText 'Evidence' $seconds); Save-WatchdogEvidence 'evidence' }
    'detach' { Write-WatchdogLog (Get-WatchdogText 'Detach' $seconds); Save-WatchdogEvidence 'detach' }
    'rate-limited' { Write-WatchdogLog (Get-WatchdogText 'RateLimited' $seconds); Save-WatchdogEvidence 'rate-limited' }
    'reboot' {
      Write-WatchdogLog (Get-WatchdogText 'Reboot' $seconds); Save-WatchdogEvidence 'reboot'
      Start-Process -FilePath shutdown.exe -ArgumentList '/r', '/t', '0', '/f', '/d', 'p:4:1', '/c', 'semio watchdog' -WindowStyle Hidden
      Start-Sleep -Seconds ($L.commandSeconds * 3)
      Restart-Computer -Force
    }
  }
}

switch ($Command) {
  'decide' {
    $decision = Get-WatchdogDecision $L (Read-WatchdogState $State) $At $Uptime ($Failed -ne 0)
    Write-WatchdogState $State $decision.state
    $decision.action
  }
  'tick' { Invoke-WatchdogTick }
  'probes' { (Invoke-WatchdogProbes) -join ' ' }
  'evidence' { Save-WatchdogEvidence 'manual' }
  'run' { while ($true) { try { Invoke-WatchdogTick } catch { Write-WatchdogLog "tick failed: $($_.Exception.Message)" }; Start-Sleep -Seconds $L.intervalSeconds } }
  default { Write-Error 'usage: watchdog.ps1 [run | tick | evidence | probes | decide -State <file> -At <s> -Uptime <s> -Failed <0|1>]'; exit 2 }
}

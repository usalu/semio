<#
 🚑️ Windows worker bugcheck triage: lists every bugcheck of the last 60 days from the System log (no elevation needed), the running non-Microsoft kernel drivers, and, when run elevated, names the driver that holds each faulting address and the modules on the faulting thread's stack (for rdbss.sys the mini-redirector that called it: nfsrdr.sys for Client for NFS, mrxsmb.sys for SMB, p9rdr.sys for WSL) by parsing the kernel minidumps with kernel-dump-module.py.
 Usage (an elevated PowerShell, or a session on a worker whose provisioning step 3d collected the dumps to %ProgramData%\semio\crash, for the driver names): powershell -ExecutionPolicy Bypass -File windows-bugcheck-triage.ps1
 See https://learn.microsoft.com/windows-hardware/drivers/debugger/bug-check-code-reference2
#>
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$elevated = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Write-Output "== Bugchecks (System log, 60 days)"
Get-WinEvent -FilterHashtable @{ LogName = 'System'; Id = 1001; ProviderName = 'Microsoft-Windows-WER-SystemErrorReporting'; StartTime = (Get-Date).AddDays(-60) } -ErrorAction SilentlyContinue |
  ForEach-Object { "{0:yyyy-MM-dd HH:mm}  {1}" -f $_.TimeCreated, ($_.Message -split "`n")[0].Trim() }
Write-Output "`n== Running non-Microsoft kernel drivers"
Get-CimInstance Win32_SystemDriver | Where-Object State -eq 'Running' | ForEach-Object {
  $p = if ($_.PathName) { $_.PathName.Replace('\??\', '').Replace('\SystemRoot', $env:windir) } else { $null }
  if ($p -and $p -like 'system32*') { $p = Join-Path $env:windir $p }
  $i = if ($p) { Get-Item -LiteralPath $p -ErrorAction SilentlyContinue } else { $null }
  [pscustomobject]@{ Name = $_.Name; Company = $i.VersionInfo.CompanyName; Version = $i.VersionInfo.FileVersion; File = if ($i) { $i.Name } else { $p } }
} | Where-Object { $_.Company -notmatch 'Microsoft' } | Sort-Object Company | Format-Table -AutoSize | Out-String -Width 200
Write-Output "== Faulting driver per minidump"
$dumps = if ($elevated) { "$env:windir\Minidump" } else { Join-Path $env:ProgramData 'semio\crash' }
if (-not $elevated -and -not (Test-Path -LiteralPath $dumps)) { Write-Output "not elevated and no collected dumps in ${dumps}: run the fleet provisioning elevated once (step 3d registers the task \semio\crash-collect, which copies every minidump there), or rerun this script in an elevated PowerShell"; exit 0 }
$python = (Get-Command python -ErrorAction SilentlyContinue).Source
if (-not $python) { Write-Output "python not found on PATH"; exit 1 }
Get-ChildItem "$dumps\*.dmp" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | ForEach-Object {
  Write-Output ("-- {0} ({1:yyyy-MM-dd HH:mm})" -f $_.Name, $_.LastWriteTime)
  & $python -I (Join-Path $here 'kernel-dump-module.py') $_.FullName
}

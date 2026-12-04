param([int[]]$Owner)
$ErrorActionPreference = 'Stop'
function Read-Counters {
    Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,Name,UserModeTime,KernelModeTime,ReadTransferCount,ReadOperationCount,WriteTransferCount,OtherOperationCount,OtherTransferCount
}
$before = @(Read-Counters)
Start-Sleep -Seconds 10
$after = @(Read-Counters)
$tree = [System.Collections.Generic.HashSet[int]]::new()
foreach ($item in $Owner) { [void]$tree.Add($item) }
do {
    $oldCount = $tree.Count
    foreach ($process in $after) {
        if ($tree.Contains($process.ParentProcessId)) { [void]$tree.Add($process.ProcessId) }
    }
} while ($tree.Count -gt $oldCount)
$previous = @{}
foreach ($process in $before) { $previous[$process.ProcessId] = $process }
$sample = foreach ($process in $after) {
    if (!$tree.Contains($process.ProcessId)) { continue }
    $prior = $previous[$process.ProcessId]
    if ($null -eq $prior) { continue }
    [pscustomobject]@{
        pid = $process.ProcessId
        parent = $process.ParentProcessId
        name = $process.Name
        cpuMs = [math]::Round((([double]$process.UserModeTime + $process.KernelModeTime) - ([double]$prior.UserModeTime + $prior.KernelModeTime)) / 10000)
        reads = [double]$process.ReadOperationCount - $prior.ReadOperationCount
        readBytes = [double]$process.ReadTransferCount - $prior.ReadTransferCount
        otherOperations = [double]$process.OtherOperationCount - $prior.OtherOperationCount
        otherBytes = [double]$process.OtherTransferCount - $prior.OtherTransferCount
        writeBytes = [double]$process.WriteTransferCount - $prior.WriteTransferCount
    }
}
ConvertTo-Json -InputObject @($sample | Sort-Object -Property cpuMs -Descending) -Depth 3

$ErrorActionPreference = 'Stop'
function Read-CompilerOwners {
    Get-CimInstance Win32_Process -Filter "Name='rustc.exe' OR Name='cargo.exe' OR Name='rust-lld.exe' OR Name='link.exe'" | ForEach-Object {
        $lane = [regex]::Match($_.CommandLine, '(?i)[/\\](actor-wire|cwfg|sqlite-stage|gen3d-native-direct)[/\\]')
        if ($lane.Success) {
            $package = [regex]::Match($_.CommandLine,'--crate-name\s+([^\s]+)')
            [pscustomobject]@{
                lane = $lane.Groups[1].Value
                processId = $_.ProcessId
                created = $_.CreationDate
                name = $_.Name
                package = $package.Groups[1].Value
                cpu = [int64]$_.KernelModeTime + [int64]$_.UserModeTime
                writes = [int64]$_.WriteTransferCount
                working = [int64]$_.WorkingSetSize
            }
        }
    }
}
$before = @{}
foreach ($row in Read-CompilerOwners) { $before[$row.processId] = $row }
Start-Sleep -Seconds 5
foreach ($row in Read-CompilerOwners) {
    $old = $before[$row.processId]
    if ($old -and $old.created -eq $row.created) {
        [pscustomobject]@{
            lane = $row.lane
            processId = $row.processId
            name = $row.name
            package = $row.package
            cpuMs = ($row.cpu - $old.cpu) / 10000
            writeBytes = $row.writes - $old.writes
            workingMiB = [math]::Round($row.working / 1MB)
        } | ConvertTo-Json -Compress
    }
}

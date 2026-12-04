
$cpu=Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'"
$os=Get-CimInstance Win32_OperatingSystem -Property TotalVisibleMemorySize,FreePhysicalMemory
$computer=Get-CimInstance Win32_ComputerSystem -Property NumberOfLogicalProcessors
[pscustomobject]@{logicalProcessors=$computer.NumberOfLogicalProcessors;cpuPercent=$cpu.PercentProcessorTime;memoryTotalKiB=$os.TotalVisibleMemorySize;memoryFreeKiB=$os.FreePhysicalMemory} | ConvertTo-Json -Compress

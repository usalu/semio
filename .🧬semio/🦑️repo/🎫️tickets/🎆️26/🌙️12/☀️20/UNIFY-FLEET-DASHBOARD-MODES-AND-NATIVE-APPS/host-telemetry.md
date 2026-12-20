# Dashboard Host Telemetry

The dashboard samples the machine running the worker. Its structured response records OS version, CPU utilization, memory utilization, battery discharge watts when available, active accounts, installed program names and versions, running process IDs and names, and the 20 highest-ranked entries from the repository blocker list. Unavailable readings carry a null value or an empty list and an explanation in the blockers list. Successful installed program inventories are cached in memory for five minutes. Probe commands have deadlines and capped output.

| Platform | Metrics | Inventory |
| --- | --- | --- |
| macOS | `sw_vers`, the interval CPU reading from `top`, the system-wide free percentage from `memory_pressure`, and battery discharge from IORegistry | `who`, `ps`, and `system_profiler` |
| Linux | `os-release`, aggregate tick deltas from `/proc/stat`, `MemAvailable` from `/proc/meminfo`, and discharging battery sensors in sysfs | `who`, process names from `/proc`, and the available dpkg, RPM, pacman, or apk installed package databases |
| Windows | OS, CPU, and memory CIM providers plus available WMI battery discharge rates | `quser`, `Get-Process`, and the current-user and system uninstall registry entries |

Battery discharge telemetry is a measure of battery power delivered while discharging. Desktop hosts and laptops on external power typically lack this signal. Package and application inventory covers the listed platform providers. Manually copied programs and applications registered only in other stores may be absent.

## Verification

- Three isolated Rust tests passed. They cover a shared JSON fixture across the Linux, macOS, and Windows parsers, merging missing-reading explanations with repository blockers, and stopping a long-running probe at its deadline.
- Independent jq evaluation matched the shared fixture's Linux CPU percentage and Windows account deduplication, memory percentage, and battery wattage.
- Isolated Cargo checks with tests enabled passed for `x86_64-pc-windows-gnu` and `x86_64-unknown-linux-gnu`. Live Windows and Linux probes remain unverified.
- A live macOS run returned macOS 27.3, numeric CPU and memory utilization, one account, 339 programs, 501 processes, 20 repository blockers, and a battery availability explanation on a desktop host.
- The repository's test-file call stayed pending, reported as blocker `g1-m03-294`. The user-authorized isolated native checks used the source directly.

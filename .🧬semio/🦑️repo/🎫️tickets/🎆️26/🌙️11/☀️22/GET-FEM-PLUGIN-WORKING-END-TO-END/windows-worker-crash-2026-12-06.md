# Windows Worker Crash 2026-12-06

## What happened
- 14:34 the machine stopped with bugcheck `0x50 PAGE_FAULT_IN_NONPAGED_AREA (0xFFFFFFFFFFFFFFFF, 0, 0xFFFFF8074D061DBA, 2)` and rebooted (System log 41/1001/6008, minidump `C:\Windows\Minidump\120626-11546-01.dmp`).
- 2026-12-04 22:36 the identical bugcheck: `0x50 (0xFFFFFFFFFFFFFFFF, 0, 0xFFFFF80215B71DBA, 2)`. Both faulting instruction addresses end in `…1DBA`: the same instruction of the same kernel module, loaded at another address per boot (KASLR). A kernel-mode driver read address `-1` (an invalid handle or pointer used as an address).
- Earlier bugchecks on this machine: 2026-10-21 `0x3B` (exception in a system service) and 2026-10-07 `0x9F` (driver power state failure).
- Both 0x50 crashes happened under the heaviest load of this ticket: a wasm build (rustc, thin LTO), a headless Chromium matrix and native cargo test runs at the same time. The faulting driver is load-triggered, not random memory corruption (that would not hit the same instruction twice).

## Faulting driver
Not yet named: the minidumps and WER kernel reports are readable only elevated, and the agent session is not elevated (it must not approve a UAC prompt). Running non-Microsoft kernel drivers, the likely candidates (low-level port I/O and filter drivers are the classic 0x50 sources):
- `AsIO2.sys`, `AsIO3.sys`, `IOMap64.sys` (ASUS hardware-I/O for Armoury Crate / AI Suite; IOMap64 updated 2026-08-19)
- `MsIo64.sys` (MICSYS), `CtiAIo64.sys` (Creative): direct port and physical-memory I/O drivers
- `acsock64.sys` (Cisco AnyConnect socket filter): sits in every socket call, and the workload drives heavy localhost traffic (vite, Chromium CDP, the replica daemon)
- `nvlddmkm.sys` is unlikely: its current events are routine `CMDre` notices and none precede either crash.

## Triage tooling (ticket)
- `windows-bugcheck-triage.ps1`: lists every bugcheck of the last 60 days and the running non-Microsoft drivers without elevation; elevated it names the driver holding each faulting address per minidump.
- `kernel-dump-module.py`: parses a kernel triage dump (`PAGEDU64`) driver list and maps an address to `driver+offset`; checked against a synthetic dump.

## Robustness changes for long worker runs
- `matrix-v3/run.mjs --resume`: keeps the rows of `<out>/results.jsonl` and runs only the checks without one, so a reboot costs only the check in flight. `full-matrix-2026-12-05.sh` passes it with `MATRIX_RESUME=1` and appends to the per-app logs.
- `fem-wasm-pipeline.sh`: a build cut off by a crash can leave truncated artifacts that cargo trusts; the pipeline marks a build in flight and wipes the FEM lane when the previous run never finished (added after the r10 run, because a running bash script must not be edited).
- No crash corruption in the shared tree: every modified source file was checked for empty or NUL-filled content after the reboot.

## Remaining action (needs elevation, the user's)
Run the triage elevated to name the driver, then update or remove it (for the ASUS / MICSYS / Creative I/O drivers: uninstall the vendor utility that installs them, or turn on Memory Integrity, which blocks most of them; for `acsock64.sys`: update or remove Cisco AnyConnect). The same applies to every Windows worker of the fleet that has these drivers installed.

# 🩻️ Windows Worker Bugcheck 2026-12-10 (0x3B): Root Cause and Fix

Follows `bugcheck-2026-12-08-root-cause-and-fix.md` in the same ticket.

## What happened

| | |
|---|---|
| Machine | g1-m05, Windows 11 Pro 23H2, Ryzen 7 5800X (16 threads), **64 GB** RAM (2 x 32 GB Patriot, XMP DDR4-3600), RTX A2000 (driver 32.0.15.8216), firmware 1804 (2021) |
| Bugcheck | **0x3B SYSTEM_SERVICE_EXCEPTION** `(0xC0000005, 0xFFFFF800374F8638, 0xFFFFBC084CBCEE20, 0)`: an access violation inside kernel code reached through a system service. Logged 23:51:55 (dump `C:\WINDOWS\Minidump\121026-12203-01.dmp`, WER report `Kernel_3b_d95e...`). The last heartbeat before the crash is 23:49:25 |
| Second stop | After that boot the event log runs until 23:56:58, then nothing until 03:11:18 (Kernel-Power 41 without a bugcheck record, 6008 "unexpected"). A hard hang or power loss minutes after the crash boot, with nobody at the machine for 3 h |
| Load | one wasm cargo build (-j 8), 4-5 native cargo test builds (-j 3/4) in `C:\t` lanes, headless Playwright with software GL, two vite servers, the replica daemon |

## Evidence

- **The faulting module is not named.** The minidump (`icacls`: access denied) and the WER archive folders are administrator-only; this session is not elevated and an elevated copy (`Start-Process -Verb RunAs`) was declined at the UAC prompt. No debugger is installed (`cdb`/`kd` absent; only `dbgcore.dll`/`dbghelp.dll` of the SDK). The address cannot be mapped from the event alone: kernel bases are randomised per boot (the two 0x50 addresses differ yet share the low bits `1DBA`). So the 0x3B module and the 0x0A module (12-08) stay unnamed. This is the reason for the collector below.
- **Not resource exhaustion.** Now: commit limit 94 GB (64 GB RAM + 28 GB system-managed page file), 24.5 GB committed, 51 GB physical free, nonpaged pool 1.3 GB, paged pool 3.0 GB, 125k handles in total (System 6k, explorer 3k). `repo capacity status`: 40 GB available over a floor of 4 GB. The 5-job build load cannot have reached the 94 GB commit limit, and pool exhaustion would be 0x19/0xC2/0x1A, not 0x3B. The Resource-Exhaustion-Detector has not fired in 30 days.
- **No machine-check record, but no proof of sound hardware.** No WHEA-Logger event since 2024 (the only four are from 2024-01-05), no NTFS/disk/volmgr error other than the volmgr 161 "dump creation failed" that follows every crash here. Zen 3 memory and Infinity Fabric faults do not always raise WHEA.
- **The crash codes differ, which is the signature of corrupted state, not of one driver bug:** 0x50 (rdbss, address -1, same offset twice), 0x0A (pool read at DISPATCH_LEVEL), 0x3B (c0000005 in a system service), plus a hang after the last boot. One deterministic redirector bug explains the 0x50 pair only. Three different kernel faults and a no-record stop within a week, all under 16-thread full load, are what an unstable platform produces: XMP 3600 with two 32 GB modules (beyond the 3200 that AMD validates for the 5800X) on a 2021 AGESA, or a boost/IF instability under sustained all-core load.
- **GPU is a secondary suspect.** `nvlddmkm` event 153 ("Error occurred on GPUID: 700") at 23:46:31, three minutes before the crash, and at 00:19 the same day; event 14 (`CMDre`) logs about every second day since 11-27, mostly at session start. No crash lines up with them within seconds, and the browsers ran with software GL. Not excluded.
- **Defender is a plausible participant, not proven.** `MsMpEng.exe` itself crashed (AppCrash) on 12-10 14:08, nine hours before, under the same load. WdFilter sits under every compiler write.
- **Posture unchanged since 12-08:** updates from 2025-11-13 (OS out of servicing), firmware 2135 days old, memory integrity off, `ASUS AsIO/IOMap`, `MsIo64`, `CtiAIo64`, Cisco `acsock` and WIBU `WibuKey` third-party kernel drivers loaded, sleep after 10 min on AC (power index 0x258) still in force because the provisioning step 3c was never run on this machine, `CrashDumpEnabled=3` (small).
- **Gate bypass.** The machine-wide admission gate exists (`repo capacity run|status`, `repo cargo`: memory floor, load per core, swap, open files, first come first served). The crash load did not go through it: 156 ad-hoc scripts in the FEM ticket call raw `cargo ... -j N` with `RUSTC_WRAPPER=` and `--config build.rustc="rustc"` (the graph-free route), so six builds with 8+4+4+3+3+3 jobs plus rustc's own `-Z threads=0` ran on 16 threads at load far above the per-core ceiling that the gate would have enforced.

## Root cause (decision)

Not proven; the evidence supports, in this order: (1) kernel-mode memory corruption or instability of the platform under sustained all-core load (three different fault shapes, no driver in common, no resource exhaustion, firmware and memory profile outside what AMD validates), with the NFS redirector and third-party kernel drivers as the places where it surfaces; (2) a deterministic `rdbss.sys` defect (the 0x50 pair); (3) a filter or GPU driver fault (Defender/WdFilter, NVIDIA) not excludable without the dump. Resource exhaustion is ruled out. The load was uncontrolled because the admission gate was bypassed by raw cargo.

## Fix implemented

| Where | Change |
|---|---|
| `🗺️topology/🥾️provision/🔵️.ps1` step **3d** (elevated, zero-touch, idempotent) | Registers the SYSTEM task `\semio\crash-collect` (at startup, +2 min, and once now): it copies every new `C:\Windows\Minidump\*.dmp` to `%ProgramData%\semio\crash` (ACL: SYSTEM and administrators write, users read; newest 20 kept) so that any non-elevated session can name the driver. Adds the Defender exclusion for the build lanes `C:\t` (warns when tamper protection or a policy refuses it). |
| same, step 3c | A page file that is not system managed is now **set** to system managed (was a warning): the commit limit follows the load and a kernel dump always fits. |
| `🗺️topology/⌨️command/🟦️.ts` | New Windows host check `crashcollect` from the same probe (`crashCollector` fact via `Get-ScheduledTask`, no elevation): warns when the task is missing or unreadable and says to re-run provisioning (step 3d). English and German texts. The check count of Windows reports is 7 host checks. |
| `🧪️tests/🩻️host-posture/` | Language-agnostic law `🔣️.json` extended (7 cases: missing, registered, absent, malformed `"yes"`, non-object), judged by the preflight and by the independent Python oracle; the live probe test requires `crashCollector` readable. `🧪️tests/🟦️.ts` Windows posture test covers the new check in ok, warn, unknown and German. |
| `🤝️shared-worktree/README.md` | Preflight row for the collector, and what step 3d does. |
| ticket 26/11/22 `windows-bugcheck-triage.ps1` | Not elevated, it now reads `%ProgramData%\semio\crash` instead of exiting, so `kernel-dump-module.py` names the module and the stack callers of every collected dump. |

Tests: `🩻️host-posture` 3 pass (including the live probe on this machine, `crashCollector=false`), the Windows posture test passes, the topology suite stays at 62 pass / 17 fail (the same native-Windows failures as before). `🔵️.ps1`, the collector body and the triage script parse without errors.

## Not done (and why)

1. **Governor enforcement for raw cargo.** The gate exists and is sufficient (`repo capacity run --memory=<MB> --cpu=<cores> -- cargo ... -j <cores>` waits for memory above the floor and load below the ceiling, grants carry through child processes). What is missing is that nothing forces a raw `cargo` call through it: 156 ticket scripts bypass it and a machine-wide PATH or `BASH_ENV` shim would change every shell of every worker. Interim rule (memory `windows-worker-bugcheck`): the sum of `-j` of all concurrent native builds on a worker stays at most 8 on 16 threads, and every native cargo call runs under `repo capacity run --cpu=<j> --memory=<j*2048> --`. A shim that does this for every `cargo` on a worker needs its own ticket and design.
2. **The module of the 0x3B and 0x0A dumps.** Needs one elevated step, below.

## Left to the operator (needs elevation or a decision)

1. Run `powershell -ExecutionPolicy Bypass -File ...\🔵️.ps1` elevated on g1-m05 (step 3d collects the four existing dumps within seconds and applies CrashDumpEnabled=7 and no AC sleep from 3c), then run `windows-bugcheck-triage.ps1` non-elevated: it prints the module for 0x3B and 0x0A with its stack callers. If it names `nfsrdr.sys`/`rdbss.sys` or a filter, act on that; if it names `ntoskrnl.exe`/`win32k*`, the platform is the suspect.
2. **Memory:** set the DIMM profile to JEDEC 3200 (or 3000) instead of XMP 3600 for one week (BIOS; not changed here) and update the B550 firmware (1804 is from 2021). If no bugcheck follows during a week of the same load, the platform was the cause.
3. Update the OS to a serviced release and the NVIDIA driver; remove `AsIO/IOMap`, `MsIo64`, `CtiAIo64` or update them (memory integrity cannot be turned on while they load).
4. Delete `S:\t`, `S:\t$lane`, `S:\copilot-play-74c74d48` (preflight `store.stray`).

NOT FIXED: the faulting module of the 0x3B (and 0x0A) dump is still unnamed because the dumps need elevation (the UAC request was declined) and raw cargo builds still bypass the capacity gate; the collector, Defender lane exclusion, page-file and preflight changes take effect on the next elevated provisioning of each worker.

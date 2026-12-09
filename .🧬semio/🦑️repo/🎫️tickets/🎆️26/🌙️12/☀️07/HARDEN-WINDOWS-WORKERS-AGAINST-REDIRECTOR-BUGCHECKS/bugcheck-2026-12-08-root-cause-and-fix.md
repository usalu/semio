# 🩻️ Windows Worker Bugcheck 2026-12-08: Root Cause and Fix

This report follows `redirector-bugcheck-root-cause.md` (the 0x50 bugchecks of 12-04 and 12-06) in the same ticket.

## What happened

| | |
|---|---|
| Machine | g1-m05: Windows 11 Pro 23H2 (22631), AMD Ryzen 7 5800X (8 cores, 16 threads), ASUS TUF GAMING B550M-PLUS (WI-FI), firmware **1804 from 2021-02-02**, 2 × 32 GB Patriot DDR4-3600 C18 running at 3600 |
| Bugcheck | **0x0A IRQL_NOT_LESS_OR_EQUAL** `(0xFFFFE601EEE7A0D0, 0x2, 0x0, 0xFFFFF80641935199)`: a read (P3 = 0) of a pool address at DISPATCH_LEVEL (P2 = 2) from code at `0xFFFFF80641935199` |
| Crash time | **03:22:18 local** (02:22:18Z). The newest file write on disk is 03:22:18.5, the next boot started at 03:22:41. Event 6008 says 03:02:21, but that is the event log's last heartbeat, not the crash time: events were logged until 03:17:36. |
| Dump | `C:\Windows\Minidump\120826-10078-01.dmp` (small dump). volmgr 161 "Dump file creation failed" is logged at every boot after a crash; the minidump itself was written each time. |
| Load | FEM wasm cargo build (`-j 6`, lanes `C:\t\wd`, `C:\t\wdb`, TMP `C:\t\wdtmp`; `wdb` last written 03:16:44), two vite dev servers, a headless Chromium matrix, and the replica daemon. |

## Evidence

- **Not power, not thermal, not reported hardware errors.** Kernel-Power 41 carries `BugcheckCode=10` with `PowerButtonTimestamp=0` and `SleepInProgress=0`. No WHEA-Logger event exists in the System log at all. Resource-Exhaustion-Detector last fired on 2026-11-04. The machine had been awake since 12-06 16:32.
- **The store mount was busy at the crash second.** 35 tracked files were written at 03:22:17–18 and are now **all NUL bytes at their full size**. They are spread across unrelated areas (process modules, `native-build` receipts, plugin examples and assets) in one second: an incoming replica batch being applied. The replica reads each blob from `S:\v1\blobs` over Client for NFS (`nfsrdr.sys` → `rdbss.sys`) and renames a copy into the worktree. So the redirector was carrying that I/O at the moment of the crash, as it was at the 12-04 crash, when cargo TMP was on `S:`. The build lanes were on `C:` this time.
- **The faulting module is not named yet.** The minidump and the WER kernel report (`ReportArchive\Kernel_a_541de…`) can be read only elevated, and this session is not elevated. `kernel-dump-module.py` already tries every bugcheck parameter, so an elevated `windows-bugcheck-triage.ps1` names the module at P4 and its stack callers.
- **A different code and instruction from the 0x50 pair.** The 0x50 crashes read address −1 at `rdbss.sys+0x1DBA`. This one reads a valid-looking pool address at IRQL 2: a stale pointer to freed or paged pool used inside a DPC or spinlock path. That is the same class of fault, use-after-free or a race, under the same load. Random memory corruption would not hit `rdbss+0x1DBA` twice, so the pattern points at driver code, not at RAM.
- **Crash history of this machine (System 1001 and 41):**

  | Date | Code | Context |
  |---|---|---|
  | 2026-05-13 | 0x9F DRIVER_POWER_STATE_FAILURE (3) | power transition |
  | 2026-07-28 | 0xA0 INTERNAL_POWER_ERROR (0xF0) | `SleepInProgress=1` |
  | 2026-09-17, 10-05, 11-04 | hard reset, no bugcheck | 11-04: low virtual memory, python 22 GB |
  | 2026-10-07 | 0x9F (3) | `SleepInProgress=4` (sleep transition) |
  | 2026-10-21 | 0x3B SYSTEM_SERVICE_EXCEPTION (c0000005) | |
  | 2026-12-04, 12-06 | 0x50 at `rdbss.sys+0x1DBA` | build and replica I/O on the NFS store |
  | **2026-12-08** | **0x0A**, module pending elevated triage | replica applying a batch from the NFS store |

  Three of the older crashes happened in **sleep or power transitions**. The worker sleeps after **10 min** without input on AC power (`STANDBYIDLE` = 600 s).
- **The posture of the machine:**
  - Newest update: 2025-11-13, **390 days** old (23H2 is out of servicing). `rdbss.sys` and `nfsrdr.sys` are the RTM build `10.0.22621.1`.
  - Firmware: **2135 days** old. It predates the AGESA updates that fixed Zen 3 stability, USB and power issues.
  - Crash capture: **small dumps only** (`CrashDumpEnabled=3`), which lack the pool and the full stacks.
  - Memory integrity (HVCI): **off**, with VBS running. Third-party kernel drivers are loaded: ASUS `AsIO2/AsIO3/IOMap64`, `MsIo64`, Creative `CtiAIo64` and Cisco `acsock64`.
- **User-mode crashes do not point at RAM.** 41 of 51 `git.exe` access violations in 60 days are at the same offset `0x14c734`: a deterministic git bug, not memory instability.

## Conclusion

The kernel faults in driver code under combined build, browser and replica load, again while the NFS redirector serves the store: two crashes proven in `rdbss.sys`, the third with the redirector busy at the crash second. Every condition that makes such a driver bug likely or invisible is present on this worker:

1. a year-old unserviced kernel with RTM redirector binaries;
2. five-year-old firmware;
3. unisolated third-party kernel drivers;
4. sleep transitions, which caused three earlier bugchecks;
5. crash capture too small to name the driver.

The exact module of the 0x0A crash needs one elevated triage run (below). The fixes below do not depend on it: they close every one of those conditions on every Windows worker and make the next crash name its driver.

**A second defect, in the fleet itself, makes every crash worse.** The replica applies incoming files without fsync ("no fsync: the tree is a cache and a rescan restores the state"), but it fsyncs its state rows. After a crash the state says "applied, size S, mtime M" for files whose bytes never reached the disk. The rescan compares size and mtime, so those files stay as NUL silently. Any later detection then publishes the NULs to the whole fleet as a local edit. This crash left 35 such files on g1-m05, one of which (`owned-execution/📥️capture/🟦️.ts`) breaks every `bun` run on this machine.

## Fix (implemented)

| Where | Change |
|---|---|
| `🗺️topology/⌨️command/🟦️.ts` | New Windows host checks from **one** language-neutral PowerShell probe without elevation (`windowsHostScriptV1`, parsed by `parseWindowsHostFactsV1`, judged by `windowsHostChecksV1`): `updates` (moved into the probe, 60 days), **`crashdump`** (warns unless 1, 2 or 7), **`sleep`** (warns unless AC sleep and hibernation are never), **`bugchecks`** (warns on any bugcheck in 30 days and lists the newest five with date and code), **`firmware`** (warns over 730 days), **`isolation`** (warns while memory integrity is off). Each warns, never fails, and each says how to fix it. The probe reads registry values, `powercfg` hex indices, CIM enums and event *properties*, never localised text. |
| `🗺️topology/🥾️provision/🔵️.ps1` | New idempotent **step 3c**: sets `CrashDumpEnabled=7` (automatic memory dump) unless it is already 1, 2 or 7, warns when the page file is not system-managed, and sets `standby-timeout-ac 0` and `hibernate-timeout-ac 0`. Provisioning is elevated and zero-touch, so every worker that runs it is hardened, and the preflight reports the drift on every worker that has not. |
| `🗺️topology/📖️texts/🔣️.json` | English and German names and messages for the five new checks. |
| `🗺️topology/🧪️tests/🩻️host-posture/` | **Language-agnostic law**: `🔣️.json` holds 7 cases of raw probe output, instant and expected verdicts (including g1-m05's real facts, the boundaries and malformed or non-object output). `🟦️.ts` judges them with the preflight, and `🐍️oracle.py`, an independent standard-library Python implementation, must produce the same result. A third test runs the real probe on Windows and requires every value to be readable without elevation. |
| `🗺️topology/🧪️tests/🟦️.ts` | The Windows `updates` preflight test now covers all six host checks through the probe: all ok, all warn, unreadable, and none on Linux. |
| `🤝️shared-worktree/README.md` | Preflight table rows for the new checks and where the law lives. |
| ticket `torn-state-hashes.ts`, `restore-torn-files.py` | Repair of this crash's torn files. The first reads, read-only, the sha256 that the local replica state records for each torn path. The second restores a path byte-exactly from the store blob of that hash, only while the file is still all-NUL and only when the blob hashes to its name, via fsynced temporary file and rename. `replica verify` could not be used: its store fold stops at segment 92 of g1-m02 ("Closed fleet event required"), an event shape that this machine's installed fleet code does not accept. |

## Results

- **Torn files repaired:** 29 files restored on g1-m05, 0 skipped; afterwards no tracked file is all-NUL (`torn-files-2026-12-08.md`). Before the repair, `repo tools exec` and every `bun` run that imports the process modules failed with "Unexpected" at `owned-execution/📥️capture/🟦️.ts:1:1`.
- **Tests:**
  - `🩻️host-posture/🟦️.ts`: 3 pass. The 7 law cases agree between the preflight and the Python oracle, every verdict renders in English and German, and the live probe on this machine reads every value without elevation.
  - Topology suite: 62 pass, 17 fail. That is the same count as before this change; the failures come from the native-Windows account home `C:\Users\Ueli` in the Linux-path helpers, the Python oracles and `/bin/sh`.
  - `🔵️.ps1` parses without errors.
- **Live preflight on g1-m05** (`🗑️generated` deleted; the lines):
  - `WARN Windows updates: … 2025-11-13, 390 days ago`
  - `WARN crash dump capture: only small dumps are written (CrashDumpEnabled=3)`
  - `WARN sleep on AC power: this worker sleeps after 10 min …`
  - `WARN kernel crashes: 3 kernel crashes in the last 30 days (2026-12-08 0x0000000A, 2026-12-06 0x00000050, 2026-12-04 0x00000050)`
  - `WARN firmware: firmware 1804 is from 2021-02-02, 2135 days ago`
  - `WARN memory integrity: memory integrity is off`
  - `WARN store contents: S:\ holds 3 entries besides the journal v1`

## Not fixed here (follow-up)

**Crash-durable replica applies.** The replica must never record an applied file as durable before its bytes are. Two ways: fsync the staged file before the rename and before the state row that names it is persisted, or, after an unclean shutdown, rehash every path applied since the last clean persist. It must also refuse to publish a local "edit" that turns a recorded non-empty file into all-NUL bytes of the same size. Without this, any crash on any worker can leave silent NUL files that a later rescan publishes to the whole fleet. This is a change to the replica's apply path and state, with its own tests: a task of its own.

## Left to the operator (needs elevation or a decision)

1. **Run the triage elevated once:** `powershell -ExecutionPolicy Bypass -File windows-bugcheck-triage.ps1` (ticket 26/11/22). It names the module at `0xFFFFF80641935199` and its callers. If it is `nfsrdr.sys`/`rdbss.sys` again, the kernel network redirector is the confirmed cause on three of three crashes. Decide then whether Windows workers should reach the store through a user-mode protocol instead of a kernel mount; SMB uses `rdbss.sys` as well.
2. **Re-run the provisioning script elevated on every Windows worker** (step 3c), then restart: kernel dumps and no AC sleep.
3. **Update every Windows worker** to a serviced feature release with the current cumulative update (preflight `updates`), and **the firmware** (preflight `firmware`; for g1-m05 the current ASUS TUF GAMING B550M-PLUS (WI-FI) BIOS).
4. **Turn on memory integrity** (preflight `isolation`). It lists incompatible drivers first: uninstall Armoury Crate/AI Suite (`AsIO*`, `IOMap64`), the MICSYS and Creative I/O utilities (`MsIo64`, `CtiAIo64`), and update or remove Cisco AnyConnect (`acsock64`).
5. Delete the stray `S:\t`, `S:\t$lane` and `S:\copilot-play-74c74d48` (preflight `store.stray`; still present).

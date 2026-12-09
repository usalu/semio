# 🧯 Windows Worker Redirector Bugchecks: Root Cause and Hardening

## Evidence

- Both recent bugchecks are `0x50 PAGE_FAULT_IN_NONPAGED_AREA` at the **same instruction**, `rdbss.sys+0x1DBA`. Arg1 is `0xFFFFFFFFFFFFFFFF`, so a read of address -1, which points to a stale or corrupt pointer. They happened on 2026-12-04 22:36 and 2026-12-06 14:52; the elevated run of `windows-bugcheck-triage.ps1` in ticket 26/11/22/GET-FEM-PLUGIN-WORKING-END-TO-END named the driver. The earlier suspects in `windows-worker-crash-2026-12-06.md`, the third-party drivers, are ruled out.
- `rdbss.sys` (Redirected Drive Buffering SubSystem) is the shared library of every Windows network file system client: Client for NFS (`nfsrdr.sys`), SMB (`mrxsmb.sys`) and WSL (`p9rdr.sys`).
- On this worker (`g1-m05`) the only network file system in use is the fleet store `S:`. It is mounted by Client for NFS (NFSv3, `mount=hard`, `locking=no`, rsize/wsize 1 MiB) from the macOS group server `\\192.168.178.70\Users\Shared\semio-store`. The WSL distributions were stopped and no SMB drive was mapped.
- On 2026-12-04 an agent pointed `TMP`/`TEMP` of a native cargo build at `S:\t\femtmp`. The brief in session `748c6187` said "TMP/TEMP pointing to `S:\t\femtmp`", and a cargo lane `S:\t$lane` was created as well. The share still holds rustc's `cargo-argfile.*` and a `.nfs*` silly-rename file, last written **at 22:36, the minute of the first bugcheck**. A full parallel rustc build ran its temporary I/O through `nfsrdr` → `rdbss` under heavy CPU and memory load.
- On 2026-12-06 nothing but the replica daemon was using `S:`. The load was again a wasm build plus a headless Chromium matrix. The replica constantly reads and writes the journal on `S:\v1`. Event visibility on this machine is slow: p95 52.8 s against the 5 s limit.
- The OS is Windows 11 Pro 23H2 (22631). Its servicing ended in November 2025, and the newest installed update is KB5068865 from 2025-11-13, **389 days old**. `rdbss.sys` and `nfsrdr.sys` report the RTM file version `10.0.22621.1`. Any redirector fix shipped since then is missing.
- No public report names this exact fault (searched; nothing for `rdbss`+NFS+0x50 on Windows 11).

## Conclusion

The faulting code is Microsoft's redirector library (`rdbss.sys`), driven by the Client for NFS mount of the fleet store under heavy machine load. The confirmed amplifier was build I/O that agents put on the store. The OS carries a year of missing kernel fixes. Without symbols, the stack cannot prove `nfsrdr.sys` was the caller. `kernel-dump-module.py` now prints the stack modules so that the next elevated triage settles this.

## Changes

| Where | Change |
|---|---|
| `🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts` | New preflight check `store.stray`, on every platform: warns when the store root holds anything but `v1`, and names the entries. Dot entries (`.metadata_never_index`, `._*`, `.nfs*`) and `lost+found` count as metadata. New probe `list`. |
| same | New preflight check `updates` on Windows: warns when the newest installed update (`Get-HotFix`) is older than 60 days (`PREFLIGHT_LIMITS_V1.updatesWarnDays`), and when it cannot be read. |
| same | Fixed a Windows `store mount` check that failed on every machine whose `PATH` puts a POSIX `mount.exe` (Git for Windows) first. It now runs `%SystemRoot%\System32\mount.exe`. It accepts the source that `mount.exe` shortens with `~` (`\\192.168.178.70\Users\Shared\semio-s~`), names the protocol (`nfs`/`smb`) as the type and keeps the properties as options. |
| `🗺️topology/📖️texts/🔣️.json` | English and German texts for the new checks. |
| `🗺️topology/🧪️tests/🟦️.ts` | Three new tests: stray entries and metadata, update age (ok, stale, unreadable, Linux has no check), and `mount.exe` resolution with tilde truncation. The check counts went from 24 to 25. |
| `🤝️shared-worktree/README.md` | Rows for both new checks in the preflight table. |
| ticket 26/11/22 `kernel-dump-module.py` | New `callers()`: lists the modules on the stored stack after the faulting address, for example `rdbss.sys+0x1DBA <- nfsrdr.sys+0x5A10`. Validated on a synthetic PAGEDU64 dump. `windows-bugcheck-triage.ps1` documents the output. |
| ticket 26/11/22 `*.sh` | 5 shell scripts converted from CRLF to LF (the preflight `guards.scripts` warning). |

The topology suite has 62 passing tests, including all three new ones. The other 17 fail on native Windows for reasons unrelated to this change: an account home `C:\Users\Ueli` handed to Linux-path helpers, the Python oracles, and `/bin/sh`. They failed the same way before the change.

The live preflight on g1-m05 now shows:
- `ok store mount` (it was a false FAIL before),
- `WARN store contents (copilot-play-74c74d48, t, t$lane)`,
- `WARN Windows updates (2025-11-13, 389 days)`.

## Left to the operator (needs elevation or a decision)

1. **Delete the stray build directories** `S:\t` and `S:\t$lane`. They are this machine's own build leftovers from 12-04; the agent sandbox refuses removals at a drive root. Also check `S:\copilot-play-74c74d48` (2025-11-29, not from this session) and delete it if nobody uses it.
2. **Update every Windows worker** to a serviced Windows 11 feature release with the current cumulative update. 23H2 Pro gets no more fixes. The preflight `updates` warning now flags each worker.
3. **Run `windows-bugcheck-triage.ps1` elevated once more.** The new `stack modules:` line names the caller of `rdbss.sys`. If it is `nfsrdr.sys`, switch Windows workers from Client for NFS to SMB against the group server; macOS serves SMB natively. That is a fleet topology decision: today the topology reserves `smb` for Windows group servers.
4. Optional, for this worker: AutoAdminLogon (preflight `logon` warning), and the 52 s event visibility (preflight `visibility` warning).

## Rules for agents (also in memory `windows-worker-bugcheck`)

- Never put `TMP`, `TEMP`, `CARGO_TARGET_DIR`, `CARGO_BUILD_BUILD_DIR`, caches or build lanes on the fleet store (`S:` on Windows, `/mnt/semio-store` and `/Volumes/semio-store` elsewhere). Build lanes belong on a local disk (`C:\t\<lane>`).

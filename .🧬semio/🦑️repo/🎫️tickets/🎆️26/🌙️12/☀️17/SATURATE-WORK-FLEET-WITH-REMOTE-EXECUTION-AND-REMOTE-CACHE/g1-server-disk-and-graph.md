# g1-server: disk reclaim and graph sidecar (2026-12-18)

Paths relative to `🧰️framework/` unless noted. Times CET.

## 1. Disk

Free space on `/System/Volumes/Data` (926 GiB): 44-47 GiB at the start (96 % used), 265-278 GiB after (71-74 % used). `repo tools setup all` passed the APFS host commitment check afterwards (floor was 99.5 GB) and went on to prepare the stores (see Verification).

### What was big (physical vs logical)
`du` is logical on APFS; lanes and overlays are clones of the live tree, so most of it is shared and freeing it frees nothing.

| Consumer | Logical | Physical gain when removed |
|---|---|---|
| `~/.lv.sparseimage` (mounted, retired overlay volume of the old layout, last write Dec 17 08:34, no holder) | 128 GiB volume, 22 GiB used, 190+ GiB allocated sparse image | ~188 GiB |
| `~/.cache/semio/cas.sparsebundle` (unmounted, unreferenced old backing of the CAS, last write Dec 16 14:16) | 25 GB | ~25 GB |
| `~/.l/3f08/s` snapshot lanes (7 lanes x 22 GB) + `c` frozen copies 3 x 3 GB | 164 GB | ~0.15 GB for the 2 lanes retired (APFS clones: 160k inodes gone, 150 MB back) |
| `~/Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw` | 70 GB allocated | not touched (see below) |
| `/Users/Shared/semio-store` (v1: blobs 39, fleet 15.5, bootstrap 14.6, snapshots 13, native 5, sourcing-recovery 3.2 GB) | 91 GB | not touched; shared fleet store, no collector offered anything |
| `.cache/b` (r 19, d 13, birth-ed16012b 6.3 mounted), `.cache/f` 4.6 | 41 GB | not touched, live partitions |

### Reclaimed by category
- Retired overlay volume `~/.lv`: ~188 GiB (59.7 -> 255.5 GiB free in one step, `freedBytes` 202,273,533,952 as reported by the repo function). Removed with the repo's own `reclaimOverlayVolumeV1` (unmount with plain `umount`, end the disk image helper, remove image). First dry run answered `held` by one process: my own `lsof +D ~/.lv`; after killing it the verdict was `would-remove`.
- Old CAS sparsebundle: ~25 GB (253.3 -> 278.4 GiB free). Not mounted (`hdiutil info`), not referenced by any code except detach name matchers; the CAS is the plain 0.77 GiB `~/.cache/semio/cas` directory now. Deleted by hand (no collector knows it).
- Snapshot lanes: `snapshotPruneV1(recent 2, quiet 30 min)` retired `repo-2` and `repo-5` (leased lanes `main`, `repo-3`, `repo-4` and the newest were kept): ~0.15 GB.
- Total: ~213 GB real (free 47 -> 265..278 GiB; the free figure moves with concurrent builds).

### Not reclaimed, and why
- Docker.raw (70 GB, Docker not running, last write Nov 16): the user's Docker VM disk. It may hold containers or volumes, so I left it. Reclaim with Docker Desktop (Troubleshoot, clean data) if it is not needed.
- `repo cache gc --dry-run`: 0 B, `repo fleet collect g1-server --dry-run`: request 21082859179e stayed `requested` (the worker could not promote: `Cannot find module './🧲️group/🟦️.ts'` in `🏛️sealed/🚦️trampoline`, another agent's half-edit, transient). `cache cas status`: 0.77 GiB used of the 1 GiB cap.
- `repo cache status`: `~/.l source-snapshots` is recorded as 8 KiB of 16 GiB although ~164 GB sit there. The area is a `tree` whose namespaces (`^[0-9a-f]{4}$`) are never measured or collected as a whole and lanes are clones, so the ledger is blind to it. Not a reclaim bug by itself (the physical size is small) but the status line misleads.

### Root causes
1. The retired overlay volume is only collected by the mesh `collect` category `retired`, and that runs only when a collect is requested, i.e. below the emergency floor (`floorBytes` 24 GiB + 4 GiB trigger). With 57 GiB free it was never reached, so a 190 GiB sparse image sat for a day on a machine that was refusing provisioning (the setup floor is 99.5 GB). The routine collector (`repo cache gc`, the reclaim tick of the sidecar, `repo fleet collect`) did not know it.
2. The unmounted `cas.sparsebundle` is a leftover of an earlier CAS layout, owned by no collector (undeclared entries are only collected inside declared roots).

### Fix (collector bug)
`repo cache gc` now retires the volume as a registered host-relief writer, with the same safety verdicts as the floor collector (absent, holders unknown, foreign volume, land session live, held by a process, take):
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json`: collector enum `retired-volume`, row `retired-overlay-volume` (priority 43, root `{home}/.lv`, both languages).
- `.../🧹️disk-recovery/🟦️.ts`: collector union type.
- `.../🧹️disk-recovery/🔌️real/🟦️.ts`: binding of the row to `reclaimOverlayVolumeV1` of the mesh (real ports, dry run honoured, macOS only) and `retired-volume` added to the bounds `repo cache gc` applies (`collectMachineBoundsV1`).
- Test `.../🧹️disk-recovery/🧪️tests/🪦️retired-volume/🟦️.ts` (2 pass: registered row with unique priority and both languages; dry run names it and keeps the image, the collection removes an unmounted image nobody holds, `de` line names it). Neighbouring suites `🧪️tests/🟦️.ts`, `🧽️test-scratch`, `🗂️task-views` still pass (36).
- Not done: collection of unreferenced `*.sparsebundle` leftovers under `~/.cache/semio`, and a measured `source-snapshots` ledger line (physical bytes). Both need a design decision.

## 2. Graph sidecar: "Closed physical compiler lock request required"

### Evidence
- `.cache/f/runs/20261217T222545493Z-70248-l3567i/output.log` (the install): `The repo graph service did not become ready: Closed physical compiler lock request required.` (the `host-unavailable` message of `🏡️resident` carries the reason).
- `.cache/f/sidecar-crashes/graph.refusal` and `sidecars/code-graph.json` only showed transient half-edit refusals later (`Cannot find module './📣️blocker-report/🟦️.ts'`, another agent's folder that appeared at 02:25), not this error.

### Root cause
`PhysicalLockBackendV1.tryLock(mode)` was changed to require `"shared"|"exclusive"` (the Rust `try_take(PhysicalLockMode)` change of the same day) and refuses any other value with `PhysicalLockErrorV1("request")` = "Closed physical compiler lock request required". Six callers still called `tryLock()` with no mode:
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs` `tryStartupOwnerV1` (the startup owner of the graph service: this is why the service never became ready)
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` (writer owner), `.../🎫️gate/📖️status/🟦️.ts` (top marks writer)
- `.../🚉️land/🎭️stage-run/🟦️.ts` (stage overlay writer), `.../🧹️cache-gc/🪣️stage-sweep/🟦️.ts` (`cacheStageLockHeldV1` swallowed the refusal in `catch{return true}` and so judged every stage as held, which is why no stage was ever swept), `.../🏛️sealed/🚦️trampoline/📟️refresh.ts` (background refresh claim).

### Fix
All six now call `tryLock("exclusive")`; no `.tryLock()` without a mode is left in the tree.
- Test `🔨️modules/🏃️process/🔒️leases/📁️physical/🧪️tests/🧭️callers/🟦️.ts` (3 pass): `git grep --untracked` (independent oracle) finds no `tryLock()` without a mode in `*.ts`/`*.mjs`; a request without a mode throws `PhysicalLockErrorV1` "Closed physical compiler lock request required"; `cacheStageLockHeldV1` is false for a free lock and true while a live backend holds it (it was `true` for both before).

### Verification
- `code-graph.json` after the edit: `running` = `disk` = `1e5cb5b656dc`, `current: true`, pid 66292 up and stable; `sidecar-crashes/graph.refusal` was not rewritten by the new process. The role restarted by itself onto the fixed code (closure change).
- `repo graph --graph-policy=current` still answered `storage-backend` refused (the graph image is `absent`, see the cache ledger: tools, graph, dependencies, products, rust are "not mounted"/"absent"); this is the unprovisioned partitions that `repo tools setup all` creates, not a lock fault.

## Verification of the setup rerun
`repo tools setup all --language=en` was started after the reclaim (log `🗑️generated/g1/setup.txt`/`setup.err`). It passed the host commitment check (no refusal) and was in `dependencies: preparing the stores` (1.6 M steps counted, repeated phases, 28 % CPU of one child, machine saturated by ~30 concurrent rustc and bun processes) at the time of writing; see the end of this file for the final status.

## Files
Changed: the six call sites above, `🧬️schema/🔣️.json`, `🟦️.ts`, `🔌️real/🟦️.ts` of `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/`.
New: `🔨️modules/🏃️process/🔒️leases/📁️physical/🧪️tests/🧭️callers/🟦️.ts`, `.../🧹️disk-recovery/🧪️tests/🪦️retired-volume/🟦️.ts`.
Ticket folder scripts: `g1-lanes-probe.ts`, `g1-lanes-prune.ts`, `g1-overlay-volume.ts` (bun scripts that call the repo functions directly: lease owner probe, lane prune, overlay volume retire with `dry`/`run`). `🗑️generated/g1` holds the command output and is to be deleted when the ticket closes.

## Notes
- Two lessons of the process: a recursive `lsof +D` over a mount counts as a holder in the repo's own verdict (kill it first); `du` over `~/.l` is a logical size and misleads on clones.
- Free space fluctuates by 10-40 GiB within minutes on this machine (replica, rustc, other agents): the check needs the floor with margin, which now holds (265 GiB vs 99.5 GB).

## Setup status at hand-over (02:55)
Still running (pid 44091, `timeout 3000`), no refusal. The store preparation counted 1,826,505 steps, then no progress for 218 s of its 1800 s stall budget. Not finished: rerun `repo tools setup all --language=en` if it ends with a stall; output is in `🗑️generated/g1/setup.txt` and `setup.err`.

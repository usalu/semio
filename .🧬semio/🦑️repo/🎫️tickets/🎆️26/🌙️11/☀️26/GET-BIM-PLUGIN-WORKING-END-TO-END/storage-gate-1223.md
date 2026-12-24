# Component build storage gate (patch: storage-gate-1223.patch)

Not applied. Apply from the repo root with `git apply <this folder>/storage-gate-1223.patch` when no component build is running. The next command you start picks it up.

## Read this first
The first run after applying has no ledger yet, so it gets no carried credit. If the gate refuses that run (in log 109 it was 93 MiB short), nothing is written and it stays refused. Get one run admitted first, by freeing a few hundred MiB or by having the lane written by a run that passes the gate. A build that is running now uses the old code and writes no ledger.

## 1. Why the credit is lost
- The record of finished outputs lives only in memory: `retainedUnits={attempt:undefined}` in `driver-stages` (both call sites). A new process has nothing to credit.
- That record is also tied to the digest of the whole snapshot, so any edit anywhere in the repo voids it.
- The unit keys are not the cause. They hold package, version, crate, target, crate types, codegen units and profile, with no snapshot root.

## Fix
`<lane build>/semio-retained-units.json` keeps each finished unit with a content key: the unit key, features, profile, mode, platform, crate types, the digest of every source its `.d` names (paths below a snapshot root are stored relative to it) and the content keys of its dependencies. A later process credits a unit only if it computes the same content key from its own snapshot and the files still have the recorded size and mtime. Units Cargo reports as fresh are recorded from `compiler-artifact` messages, because they never reach the compiler broker.

Limit: values of `env!` dependencies are not re-checked. This affects only the disk estimate, and the running-space watchdog is unchanged.

## 2. Superseded versions
New gate step, before the cache collector: it removes a unit directory only if no recorded output is in it (by path or inode) and all its libraries belong to crates with exactly one planned variant, which is verified.

I could not confirm 909 stale files or 2.6 GB. On lane p4caeb1, every output with a different hash in its name is a hard link of the unit's own file (wasm: 1874 such names, 0 without a partner; host: 432, 0). A sum that counts each name counts those bytes twice. Expect this step to free little on that lane. It also regards only the current plan, so a version another request would use is rebuilt there.

## 3. Lane handover
Automatic: a new pool choice `adopt` hands a free lane with the same owner, workspace, crate set and flavour to the new snapshot, after `warm` and the busy check. `lane-handover.sh` is then not needed for that case. Another agent's lane is not taken.

## 4. A larger image
- Child filesystem 11776 MiB = 4096 MiB workspace + 1536 MiB birth and container overhead + 6144 MiB `componentBuildBytes` (compiler substrate `🧬️schema/🔣️.json`).
- Parent filesystem 17178861568 bytes has 16315 MiB usable. The child charge (11777 MiB) plus the 1024 MiB artifact share leaves 3514 MiB.
- So `componentBuildBytes` can go from 6 GiB to 9 GiB (`9663676416`) without touching the parent, leaving about 440 MiB. Anything above roughly 9.4 GiB needs a larger parent image.
- Cost: an undersized child is reborn once it is idle and the host has room, and that discards its content, so the next build is cold. This is from reading the code and was not tried. I did not change the value.

## Verification
- Ran, on a copy of the framework with the patch: 54 tests in 10 storage-gate and lane files, and 14 tests in the two Python-checked pool files, all passing. The component-pass module bundles.
- New tests use the refusal numbers of logs 104, 105, 107 and 109 and the 3697 MiB credit of log 108, with a Python oracle for content keys and SQLite for the handover.
- `backing.test.ts` fails to load without the patch too (`backingStorageShortfallDeviceV1` is not exported).
- Not run: any build, cargo or rustc, a type check, or a real component build.
- Unverified against real Cargo: the fresh-unit artifact names derived from `filenames` (no message logs were left), how much of the lane gets credited in practice, and that Cargo reuses units across snapshot roots after `adopt`.
- No Rust twin changes: the retained-credit record and the pool planner exist only in TypeScript.

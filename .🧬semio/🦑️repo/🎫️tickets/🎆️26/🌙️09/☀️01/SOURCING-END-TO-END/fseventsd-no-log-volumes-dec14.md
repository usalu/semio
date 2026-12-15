# fseventsd no_log on the non-cache volumes, 2026-12-14

## Root cause
`.fseventsd/no_log` only works when it is in the volume before macOS mounts it for the first time. A volume whose first mount lacks it gets a ROOT-owned `0700` `.fseventsd` from `fseventsd` itself, and from then on a user can neither write `no_log` into it nor remove the folder. Every write on the volume is journaled (5+ GB RSS).

| Volume | Who creates it | How the marker was handled | Result |
|---|---|---|---|
| Cache images `.cache/b/{d,r,p,t,l,o}/m` | `hdiutil create -srcfolder <seed>` (`createNativeImageVolumeSilenceSeedV1`, `nativeImageSeededCreateArgumentsV1`, Rust twin in `image-shards/shards.json` / `🧩️shard`) | marker is inside the image before the first mount | user-owned, silent |
| Overlay lane volume `~/.lv` | `landEnsureOverlayVolumeV1` (`💽️volume/🟦️.ts`) | `diskutil image create blank`, attach, THEN write markers, eject, re-attach. The first mount already created the root `.fseventsd`, so the write got EACCES (the earlier "tolerate EACCES" fix only hid it) | root-owned, journaled |
| `~/.land-volume-<random>/.lv` | no production code: only the real-volume test in `💽️volume/🧪️tests/🟦️.ts` (`mkdtemp(homedir(), ".land-volume-")` + `landEnsureOverlayVolumeV1`) | same path as `~/.lv`; the test's cleanup could not remove a still mounted dir and leaked it | root-owned, leaked mounts, never collected |
| `~/Library/Caches/semio/sourcing-deps-state-*` | no code path in the repo: a manually made sparsebundle (`/Volumes/semio-store/sourcing-recovery-*/dependencies-state.sparsebundle`) from the 2026-12-13 recovery (`cold-dependency-recovery-dec13.md`); only `SEMIO_DEPENDENCIES_STATE_DIRECTORY` points at it | created blank, never seeded | user-owned `.fseventsd` without `no_log` |

## Findings that shaped the fix
- `diskutil image create from <folder>` silently DROPS `.fseventsd` from the folder (verified), so a folder-sourced ASIF does not work.
- `hdiutil create -format ASIF` is not implemented.
- Working recipe (verified on this host, scratch image): `hdiutil create -format UDRW -srcfolder <seed>` then `diskutil image create from --format ASIF <seed.dmg> <image>` (block copy keeps `.fseventsd/no_log`, user-owned, no root log is ever created) then `diskutil image resize --size <bytes>b <image>` (unit `b` is exact; `m` is decimal megabytes). The intermediate dmg is removed afterwards.

## Fix (files)
Shared schema-first helper (silence module, one place for every volume):
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🧬️schema/🔣️.json`: `Protocol.asif` (converter, convert and resize arguments, unit `b`, intermediate suffix), `seededVolumeName`, new `AsifPlan` definition, `Corpus.asifPlans` required.
- `.../🤫️silence/🟦️.ts`: `nativeImageSeededAsifPlanV1` (pure command list), `createNativeImageSeededAsifV1` (runs it through a port, removes seed and intermediate, removes a half-built image on failure), `NativeImageSeededOptionsV1` (volume name, file system, extra seed files); `nativeImageSeededCreateArgumentsV1` takes the options; `createNativeImageVolumeSilenceSeedV1(files)` can carry extra files (the identity marker).
- `.../🤫️silence/🧪️tests/🔣️.json`: language-agnostic `asifPlans` cases (128 GiB overlay, initial-extent image, unaligned refusal).

Overlay volume:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts`: `create` now calls `createNativeImageSeededAsifV1` with all policy markers (including identity) in the seed, so a new volume is `ready` right after the first attach (no mark/eject/re-attach). New `landVolumeStagingVerdictV1` and `landVolumeStagingSweepV1`.
- `.../💽️volume/🔣️.json` + `🧬️schema/🔣️.json`: `filesystem` (`APFS`, keeps the case-insensitive names of the checkout it mirrors), `staging` (`prefix`, `graceMilliseconds`).
- `.../💽️volume/🧪️tests/🟦️.ts`, `🐍️oracle.py`, new `🔣️staging.json`.

`.land-volume-*` collection:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts`: the `land-overlays` collector (`repo cache gc`) runs `landVolumeStagingSweepV1`. A home is kept when younger than 10 min, when its lock pid lives, or when a mounted volume is held (`lsof`; an unanswerable `lsof` counts as held). An idle mounted volume gets a polite `diskutil eject` (never forced), then image, lock, mount point and home are removed leaf by leaf (`unlink`/`rmdir`, never recursive). `~/.lv` and any other folder are never touched.
- `.../🧹️disk-recovery/🧬️schema/🔣️.json` (bound text en/de), `.../🧪️tests/🟦️.ts` (new collector test).
- Verified on the host: the sweep found exactly one stale home (`~/.land-volume-tiJ9eD`, nothing open, test leftover), ejected and removed it; `~/.lv` (lane 3f08) stayed mounted. A second leaked mount of my own test run (`~/.land-volume-DROqDs`, caused by running the volume test against a stale sealed snapshot) was ejected and removed by me.

## Tests (run with `repo tools exec --light bun -- test <abs file>`, so the live tree is used; `repo test-file` ran a sealed snapshot older than these edits for the volume file)
- silence tests (`repo test-file`): 10 pass, 0 fail (3 new: corpus plans, fake-runner cleanup and failure, real seeded ASIF: user-owned `.fseventsd/no_log`, 256 MiB size, no root event folder after first write).
- overlay volume tests: 17 pass, 0 fail (3 new: staging fixture + Python oracle, leftovers sweep with dry run, real mounted volume kept while held and ejected and removed when idle; the existing real-volume test passes with the seeded creation and left no mount behind).
- disk-recovery tests: 31 pass, 3 fail; the 3 failures (registry command-name check, inode sweep ordering, same-volume snapshot test) are the ones recorded as pre-existing in `overlay-lane-collection-dec14.md`, none is in code I changed. The new collector test passes.
- `repo typecheck` of the 5 changed TS files was started and cancelled by me (own PID 62234): it needs 4096 MB and the capacity gate waited behind the live launch. NOT verified by tsc; bun transpiles and runs all the changed code paths above. Run `repo typecheck` on the 5 files once memory frees.

## Open
- `sourcing-deps-state-*` has no creating code, so nothing can be fixed at creation; recreate it with the same recipe (UDSB/sparsebundle variant of the helper is not implemented: the helper makes ASIF). Until then it keeps journaling; it is user-owned, so only a recreate fixes it. Not touched.
- Rust attach primitive (`🔗️attach/🦀️.rs`, `ensure_markers`) still writes markers after attach for other images; correct for seeded images, no change needed.
- `~/.lv` itself is still the old root-owned-journal volume until recreated (steps below).

## Safe steps to recreate the live `~/.lv` (do NOT run while any lane is live; not performed)
1. Make sure nothing uses it: `repo leases status --lease-directory=$HOME/.lv/o/.snapshot-leases` shows 0 held lanes, no sourcing launch runs, `lsof /Users/ueli/.lv | head` prints nothing and `pgrep -fl 'cargo|rustc|bun' ` shows none with cwd below `~/.lv` (`lsof -a -d cwd +D` is slow; the plain `lsof /Users/ueli/.lv` is enough).
2. Eject politely, no force: `diskutil eject /Users/ueli/.lv`. If it says busy, stop; find the holder and wait. Verify `mount | grep ' /Users/ueli/.lv '` is empty.
3. Keep the old image until the new one is verified: `mv /Users/ueli/.lv.asif /Users/ueli/.lv.asif.old` (15 GiB; the contents are derived overlays that the next launch rebuilds). Leave the empty `/Users/ueli/.lv` mount point folder (or `rmdir /Users/ueli/.lv` if it is empty; never `rm -rf`).
4. Recreate by any command that reaches `landEnsureOverlayVolumeV1` (the next `repo ... dev playground` launch does), or directly: from the checkout, `repo tools exec --light bun -- run <script>` where the script calls `landEnsureOverlayVolumeV1()` from `💽️volume/🟦️.ts` and prints the mount.
5. Verify: `ls -la /Users/ueli/.lv/.fseventsd` shows owner `ueli` and a `no_log` file, `/Users/ueli/.lv/.semio-overlay-volume` and `.metadata_never_index` exist, `mount | grep ' /Users/ueli/.lv '` shows `nobrowse`, `fs_usage`/`fseventsd` RSS stays flat after clones.
6. Only after a successful launch on the new volume: `rm /Users/ueli/.lv.asif.old` (literal path, a file). Restart nothing else.
7. Rollback if step 4 fails: `diskutil eject /Users/ueli/.lv` if mounted, remove the half-built `/Users/ueli/.lv.asif` (the helper already does), `mv /Users/ueli/.lv.asif.old /Users/ueli/.lv.asif`.
- Afterwards restart `fseventsd` is not needed; its memory drops once the old volume's journal is gone (it frees on its own).

# 📸 Source snapshot GC 2026-11-30

## Root cause

- Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts` (`snapshotRunV1`, lease in `🔒️lease/🟦️.ts`, base path from `landOverlayBaseV1` in `🚉️land/🟦️.ts`).
- A snapshot base is `~/.l/<sha256(root)[:4]>/s`, one per checkout root. `repo land` runs checks inside a scratch overlay `~/.l/3f08/w-<id>`; every command run in an overlay snapshots THAT root again into its own new base `~/.l/<hash(overlay)>/s/repo`.
- The overlay is deleted when the landing ends, its hash is never used again, and `snapshotPruneV1` (24 h, max 8 lanes) only ever looks at the base of the running command. So nobody collected the other bases: 162 folders, 44 with a lane, 117 empty stubs (one per overlay).
- Cost per orphan: a file-by-file copy (not a clone) of 44,6xx files (about 1.5 GB) or 168,6xx files (about 4.3 GB; receipt: 168,653 files copied in 394 s, 2 rounds), plus a 49 MB manifest. Before the GC `~/.l` held 100.5 GB apparent (du), and the disk had 4.6 GB free (98 % full).
- Event load: each orphan was created (about 44k-169k file creations) and the overlay it mirrored was also created and deleted, so one landing check produced roughly 100k-400k events plus the same again when the folder is later removed.

## Live vs dead (checked before deleting)

- Live: `~/.l/3f08` (checkout `/Users/ueli/Documents/semio`, lanes repo, repo-2, repo-3; lock owner pid 6408 alive, pid 6917 runs from `3f08/s/repo`).
- Dead: every other base; their liveRoot (overlay `w-*`) did not exist. Two stale locks (pids 28047, 76526) were dead processes.
- Not deletable: `~/.l/5048` holds 5 APFS volumes mounted below `s/repo/.cache/test-sandbox/...` (leaked test sandboxes, `mounted by ueli`). A recursive removal descends into the mounted volume and fails with EBUSY. Not unmounted by me: the owner may be a running test. Open item for whoever owns that test (`hdiutil detach` after confirming it is dead), then the next run collects the folder.

## Reclaimed

- Removed through the new lease-checked sweep `snapshotPruneOrphansV1`: 160 of 162 folders (117 stubs + 43 lanes, including 12 created during the sweep whose overlays had already been retired).
- Free disk: 4.6 GB before, 35.8 GB after (about 31 GB real; du counted 100 GB logically because overlay clones share blocks).
- Remaining: `3f08` 11.6 GB (live, 3 lanes; `repo-3` will age out at 24 h) and `5048` (mounts).
- `fseventsd` (pid 101) RSS sampled 1.7 GB to 5.4 GB while the deletions ran; the earlier 17 GB is mostly compressed/swapped, and only a root restart returns it. Deleting 2-3 million files itself produced events: expect one more burst, but no further growth from this source.

## Code change

- `📸️snapshot/🟦️.ts`: new `snapshotPruneOrphansV1(parent,nowMs,limits,graceMs)` (a base whose receipts' liveRoot are all gone, or that has no lane, no live lease, nothing touched within 10 min; takes a lease `orphans` while removing; skips folders that contain a mount point via new `snapshotMountsV1`; a failing removal is skipped, never thrown). Called after every `snapshotPruneV1` in `snapshotRunV1`, so each run sweeps all bases under `~/.l` (or `<chosen>/o`).
- Test `📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts`: orphan, live-root, held-lease, young-folder and empty-stub cases; passed once (1 pass, 3 expects) before the mount guard was added; rerun after the guard was queued behind the capacity warden and not confirmed when this report was written.
- `~/.l/.metadata_never_index` created so Spotlight (`mds`) stops indexing the trees (every file change otherwise feeds fseventsd and mds).
- `$T/snapshot-gc-run.ts` is the one-shot driver used for the reclaim.
- `repo cache gc` does NOT yet include this: `~/.l` is not a declared ledger area (`⚡️caching/💾️storage/🧾️ledger/🔣️policy.json`), so it is not even reported as undeclared. Open item: declare `~/.l` as an area and call `snapshotPruneOrphansV1` from the gc path. No wasm needed.

## Design for cheap creation (proposed, not implemented)

1. Do not snapshot an overlay at all: the overlay is already a private clone of the live tree that nobody else writes. Running the command directly in the overlay (mode `digest` over its manifest) removes the 44k-169k-file copy and its events entirely. This is the largest win (every `repo land` check).
2. Reuse by digest: key the lane by the sha256 digest (receipt `digest`) instead of by lane name; a command whose live tree digest equals an existing frozen lane takes a lease on it instead of refreshing a copy.
3. Materialize with APFS `clonefile(2)` of the lane root directory in one syscall (one directory clone is a single metadata operation with far fewer events than 170k creates); fall back to the existing copy elsewhere (ext4/btrfs reflink, NTFS copy). The existing file-by-file capture keeps the "moved during copy" consistency rounds, which need per-file reads, so clone the previous lane and then apply only the changed paths from the journal (already how `snapshotRefreshLaneV1` works).
4. Do not store the 49 MB `main.manifest.json` per orphan base; with (1) it disappears.
5. Overlay retirement should call the sweep (or remove its own `snapshotBaseV1(overlay)`) right at removal in `🚉️land/🟦️.ts` (the `finally` at the overlay `rmSync`).

## FSEvents consumers

- No `fs.watch`/FSEvents use in the snapshot, land or change-journal modules (grep). The only continuous writer is `main.changelog.jsonl` (journal, about 100 KB per hour).
- Other consumers of every event under `~/.l`: Spotlight (`mds`, now excluded by the marker), Time Machine `backupd`, Finder (pid 699). A Time Machine exclusion needs `tmutil addexclusion ~/.l` and `.cache` (changes a system setting: left to the dev). Without root I cannot list the FSEvents streams of fseventsd.
- The replica daemon (`semio/fleet`, pid 582, Application Support) watches the worktree; I did not find its exclude list in the time available, so verify it ignores `.cache` (the mounts under it are loopback volumes) and `~/.l` is outside the worktree anyway.

## Addendum: root fixes (coordinator request)

Test runs: `repo test-file` under `repo capacity run --memory=1024` queued for more than 10 minutes behind a cargo grant (the `repo` CLI itself waits for capacity), so the light TS tests were run with `bun test ./🟦️.ts` from each test folder (a few hundred MB each, sequentially) and the queued runs were cancelled. 5048 was removed by the coordinator; `~/.l` now holds only the live `3f08`.

### (4) Mount-guard pruner test
`📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts`: 1 pass, 0 fail (with `snapshotMountsV1` guard and failing removals skipped).

### (1) Creation side
- `snapshotRunV1` returns `inline` at once when the root is a `repo land` overlay (`snapshotOverlayRootV1`: `<~/.l or <chosen>/o>/<4 hex>/<lane or w-nonce>`). The overlay is already a private copy only the landing writes, so commands run in it directly: no second copy of 44k-169k files, no 49 MB manifest, no base.
- `snapshotRetireBaseV1(root)` removes the snapshot folder a retired overlay left behind (lease- and mount-guarded); called when `repo land` flow removes an overlay (`🚉️land/🧭️flow/🟦️.ts`) and when the remote worker disposes one (`🚉️land/👷️remote-worker/🟦️.ts`).
- Reuse by digest: already how a lane behaves (a second capture of an unchanged tree has `copied: 0`, new lanes are seeded by one clone of a donor lane via `snapshotSeedV1`). A cross-base reuse has no consumer once overlays no longer snapshot, so it was not added. Clone of the whole root directory with one `clonefile` is not implemented: the capture needs per-file consistency rounds and symlink rewriting after the seed, so per-directory cloning stays a design item.
- Test `📸️snapshot/🧪️tests/🪞️overlay-direct/🟦️.ts` with table `🧫️fixtures/🔣️.json` (overlay and non-overlay roots, inline run, retire with and without a held lease): 3 pass.

### (2) Ledger
- New optional root `host` (`~/.l`, `~` resolves to the home folder in `cacheRootDirectoryV1`/`cacheAreaDirectoryV1`, 16 GiB cap) and area `source-snapshots` (pattern `^[0-9a-f]{4}$`, 8 GiB budget, unused for 24 h, quiet 10 min, `guard: snapshot`). `.DS_Store` and `.metadata_never_index` are ignored. Schema: `host` optional root, `collect.guard` = `snapshot` (live lane lease `s/*.lock/owner` alive, or a volume mounted inside) or `mounts` (mount only); areas `test-sandbox` and `scratch` now use `mounts`.
- `observe` in `🧹️cache-gc/🏃️runner/🟦️.ts` applies the guard through `cacheSnapshotHolderV1`, so `repo cache gc`, the disk watermark and disk recovery (all use `collectCacheV1`) see and reclaim `~/.l` and never descend into a mount. `cacheRootIdsV1(ledger)` makes `host` optional for ledgers without it (runner, doctor probe).
- Machine budget: default total 208,642,506,752 to 225,822,375,936 (adds the host cap), store weights recomputed with the model test's independent Python split, build guide wording 194.3 to 210.3 GiB (en/de).
- Test `🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts` with table `🧫️fixtures/🔣️.json` (6 cases: live lease, dead lease, mount inside, mounts guard, elsewhere): 2 pass. Regression: ledger main 15, home 2, needs 9, ignored 2, sizes 1, machine 15, cache-gc main 24 and its 12 sub-suites (strays, directory, units, budget, future, scratch, publications, journals, verify, launch, quota) all pass; model 2 of 3 pass.
- Not verified end to end: `repo cache gc --dry-run --area=source-snapshots` (the CLI waited for capacity and was cancelled).
- Pre-existing failure: model test "the documentation states the declared numbers in English and German" fails at the partition table of `README.md` (the README no longer has the `| d |` table); the guide assertions before it pass. Not touched.

### (3) Test sandbox mounts
- Cause: the leaked volumes were in `<checkout>/.cache/test-sandbox/<mkdtemp>/…`, a unit that no owner file names; `dispose` detaches only the sandbox it created and `reclaimAbandonedTestSandboxesV1` only listed 8-hex sandboxes of the host-wide parent, so a killed run left its images attached, and the recursive removals then hit EBUSY or descended into the volumes.
- `🖼️images/🟦️.ts`: pure `strandedDiskImagesV1` (image below the root whose unit names a dead owner pid, or no owner and quiet longer than the grace period) and `detachStrandedDiskImagesV1` (capability-checked, never forced, only polite or holder-free detach). `♻️reclaim/🟦️.ts` runs it on every unthrottled reclaim sweep, i.e. on each sandbox creation, for the whole sandbox parent including checkout scratch units.
- Finalizer: `📁️root/🟦️.ts` now also disposes live sandboxes (detach, then remove) on SIGINT, SIGTERM and SIGHUP before re-raising the signal, in addition to the existing exit hook. A SIGKILL cannot run code; the next sweep above cleans it.
- GC pass: the ledger `mounts` guard on `test-sandbox` and `scratch` keeps `repo cache gc` from removing a unit with a mounted volume; the detach itself stays in the sandbox reclaim (a collector must not unmount).
- Test `🧪️testing/🏖️sandbox/🧪️tests/🏚️stranded-images/🟦️.ts` with table `🧫️fixtures/🔣️.json` (live owner, dead owner, old unowned, young unowned, outside root): 1 pass.

### Open
- Language ports of the fixtures (Go/Rust) are not written; the JSON tables are the shared contract.
- Time Machine exclusion for `~/.l` and `.cache` and the replica daemon's exclude list remain with the dev.
- wasm: not needed.

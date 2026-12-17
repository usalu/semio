# ainode37 inode pressure and dependency generations GC

## Findings (root cause)
- The dependency store already has a full generation collector (`planDependencyGenerationCollectionV1` / `collectUnpinnedDependencyGenerationsV1` in `⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection`), with holds, pointers, consumer pins, process-table use, pin leases, read-only chmod handling and inode-aware pressure (`min(bytes free, inodes free) < 0.25` retires every unreferenced ready generation at once). It is run by `repo cache gc` only for a whole collection or `--area=dependencies` (`🧹️cache-gc/⌨️command`).
- The warden (disk watermark) launched inode reclaims with `--resource=inodes --area=unit-cache,cargo-store,source-snapshots` (`inodes.areas`) and soft byte reclaims with the same list (`levels.soft.areas`). `dependencies` was in neither, so the dependency collector never ran under inode (or soft byte) pressure; only the hard level (all areas) reached it. That is why 11 unreferenced generations (~66k inodes each) survived.
- Heavy admission measured the volume with `measureCasPartitionV1`, which carries no file slots, so `inodeShort` in `awaitDiskWatermarkV1` was never true on the real path (only in tests with stubbed facts): inode admission was silently inactive for `admitBuildDiskV1`.
- `waitForSnapshotLaneInodesV1` (lane clone, entry count known) returned at once with no warden state, and after a wait that gave up (timeout, cooling, no controller) let the clone start and fail midway with ENOSPC.

## Changes
- `🌡️host-capacity/🧹️disk-watermark/🔣️.json`: `dependencies` added to `levels.soft.areas` and `inodes.areas` (byte and inode reclaim now reach the dependency collector; the existing collector does the byte/inode accounting and protection).
- `🌡️host-capacity/🧹️disk-watermark/🟦️.ts`: pure `diskInodeAdmissionV1` (hard inode mark + needed entries; no inode table admits).
- `🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json`: en+de text `refuseInodes` (names `repo cache gc --resource=inodes --reclaim=N`).
- `🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts`: `measureDiskPartitionFactsV1(path, measure)` keeps the given measurer and adds free inodes from statfs (fixes the silent inode blind spot).
- `🌡️host-capacity/💽️disk/🟦️.ts`: heavy wait measures with inodes; `waitForSnapshotLaneInodesV1` always runs the final check (also without warden, also after a gave-up wait) and refuses with `refuseInodes` instead of cloning into ENOSPC.
- Tests: updated area expectations in `🧹️disk-watermark/🧪️tests/{🟦️.ts,🎭️worker-hard-run.test.ts,🧫️fixtures/🔣️.json}`; new `📥️inode-admission.test.ts`, fixture `🧫️fixtures/📥️inode-admission.json`, Python oracle `🐍️oracle/📥️inode-admission.py`.

## Not changed (noted)
- Admission measures the CAS root and workspace volumes; a lane base on a third volume is not measured (no base path is passed to the admission).
- cargo build dir hash dirs and `.cache/b/r` are existing areas (unit-cache / cargo-store); not touched.

## Results
See bottom (appended after runs).

## Test results
- Run 1 (before the language fix): `📥️inode-admission.test.ts` oracle test passed (7 vectors, TS and Python agree); the lane-clone test failed only because the test environment had no language (no default language by design). Fixed: refusal text is always en+de ("both"); test sets SEMIO_LANGUAGE=en.
- Runs 2-5 could not finish. The shared `/home` volume ran out of inodes (down to 4-14 free) while other agents' lane clones and builds ran: capacity-gate waits of 400-900 s, then `ENOSPC ... mkdir host-capacity/lock`. I cancelled my own runs with SIGINT. The old code (still live, not promoted) has no working inode wait, which is the defect fixed here.
- Edited disk-watermark fixtures/tests (areas now end with `,dependencies`) were not re-run after the edit: `🟦️.ts` (line 139 and 206 expectations), `🎭️worker-hard-run.test.ts` and `🧫️fixtures/🔣️.json` need `repo test-file` once inodes are free.
- `SEMIO_REPO_SEAL=promote repo capacity status --language=en`: NOT promoted ("promotion of the live tree failed (ENOSPC ... stage.json)"; ran the last sealed snapshot).

## Open
- Re-run the three disk-watermark test files, then promote, once `/home` has inodes (about 311k free needed for a lane clone; free currently ~5).
- Whoever frees inodes now: unreferenced lanes under ~/.l and `.cache/b/r`, cargo hash dirs (`repo cache gc --resource=inodes --reclaim=500000 --area=unit-cache,cargo-store,source-snapshots,dependencies` after promotion).

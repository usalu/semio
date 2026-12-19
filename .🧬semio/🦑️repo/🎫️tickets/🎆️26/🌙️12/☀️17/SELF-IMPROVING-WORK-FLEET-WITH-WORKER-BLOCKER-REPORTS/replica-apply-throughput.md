# Replica apply throughput, native snapshot jump, red-test drift

## 1. Where the apply time went (g1-m21, g1-m06)

Evidence: mesh `status`/`log` of g1-m21 (native daemon, store on NFS `192.168.178.70:/Users/Shared/semio-store`), slow-turn lines: `follow=50..118 s` per turn for 1..34 applied paths, beat step `apply` for the whole turn, `persist` 3.7 s per save (257 MB checkpoint), 667k queued paths (class 3 loose objects behind 4912 checkout paths). The workers run the native Rust engine (`daemon.native: true`), not the TypeScript engine.

Local profile (release, APFS, synthetic puts, `sample`): 64 % of the apply was `put -> copy_verified -> sync_all`, which is `fcntl(F_FULLFSYNC)` on macOS: about 7 ms a file and it does not scale with threads (python micro bench: full flush 148 files/s single, 234/s with 16 threads; plain `fsync` 5k/s and 12k/s). The `stage_ahead` pool (16 workers) ran once per turn for 32 rows, every other row of the turn fell back to the one-by-one flushed copy. 4-12 % went to `align_spelling` listing every parent directory of every put (a 2600 entry `.git/objects/xx` directory per loose object).

Not reproducible locally (no access to the m21 process): the 5 s per path. NFS blob reads (stat, open, read per blob) multiply the per-file cost on m21; no O(manifest) cost per path showed up (110/s at 5000 queued with 0 or 300000 background rows).

## 2. Change (native engine only)

- `semio-framework-replica-journal` blob: `Sync::Data` (plain `fsync` on Apple, `sync_all` elsewhere) and `barrier(dir)` (one drive-cache flush per batch, no-op on non-unix).
- `engine-follow`: `stage_ahead` copies with `Sync::Data` in parallel and ends with one `barrier`; returns the staged count; a failed barrier drops the batch to the one-by-one path. Superseded events were already folded by the manifest (one head per path), only the newest blob is ever fetched.
- `engine/follow`: the apply loop restages rolling (when the prestaged rows fall to half of `stageRows`) instead of once per turn, so blob fetches overlap with bounded concurrency (`stageWorkers` 16) all turn long.
- `align_spelling`: a one second cache of directory listings (`spelling_settled`), full plan only when a component is listed under another spelling.
- The checkpoint stays on its own clock (`persistMilliseconds`), one per turn, not per event.

Numbers (release, APFS, 30000 synthetic puts, 1 s slices): before 110-131 events/s, after 1296 events/s (about 11x). Debug build, fixture of 100000 events (70000 unique paths): 681 events/s, 147 s.

Test: `⚙️engine/🧪️tests/⏱️throughput.rs` plays `🧫️fixtures/⏱️apply-throughput.json` (events, superseded percent, `floorEventsPerSecond` 400); Python oracle `⏱️apply-throughput.py` and TypeScript twin `⏱️apply-throughput.ts` derive the same final tree digest. Engine scenarios 178 pass, journal 25, daemon 56.

Open: on m21 the effect is expected but unmeasured until the new binary reaches it; the NFS cost per blob could be cut further by reading blobs from a local cache. The TypeScript engine was not changed (it does not run on the workers).

## 3. Native snapshot jump (blocker g1-server-1070)

Schema first: `🗜️compaction/🧲️lag-snapshot` gained `jumpRetryMilliseconds` and `JumpCase` vectors (9 rows). Twins: TS `lagJumpV1`, Rust `lag_snapshot::joiner_jump` and `joiner_jump_of` (reads heads, newest snapshot, decides `skip|look|jump`), Python oracle. Daemon: `far_jump` before each follow turn (compiled-in topology `replica.compaction`) sets `jump_wanted`, the existing `jump_step` seeds manifest and cursors from the snapshot. Texts `daemon.jump` EN/DE. Tests: compaction 17 pass, TS lag-snapshot and compaction 29 pass, daemon test `a_native_replica_far_behind_the_journal_jumps_to_the_newest_snapshot_and_reads_only_the_tail` (80000 events, snapshot, seeded joiner).

## 4. Red tests

- Compaction (3): default `staleHours` 168 -> 12 (the committed topology and the lag module), a retired origin that still attests holds the journal back (as the Rust twin), `snapshot-resume` alone does not make a holder ignorable (`journal-gap-jump` does); the Python oracle follows.
- `⚙️operations` (2 asked, 5 found): catalog `fleet hostname`/`fleet mesh`/`tools verify` flags, `capacity --pressure-history`, example `repo cache cas status --json`, runtime JSONs and help snapshot regenerated, test counts delegated section `hosts`. Still red there, not mine: `graph help describes the defaults by query scope`, and two `requires` tests.
- Sealed trampoline (all 62 pass): door passes `pinRoot`; inherited custody decided before the drift check; lost exports restored (`trampolineKernelEntriesV1`, `inheritedPartitionRefusalV1`, `promotionSummaryV1`, `failedOwnedDoorStartV1` with quarantine only for an unsignalled exit before ready) and `scheduler status|prioritize|cancel` stored-only again.
- The rest of the sealed tree (77 test files) shows more lost exports (`automaticReinstallV1`, `sealedCaptureOptionsV1`, `stageParallelV1`, `privateRustRecoveryBaseV1`, `nxAuthorizerCapturedStructureV1`): same last-writer-wins overwrite pattern, blocker filed.

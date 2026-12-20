# Worker stale disk writer: the snapshot, not promotion, wrote the old bytes (2026-12-19/20)

Follow-up of `replica-divergence.md` and `replica-divergence-2.md`.

## 1. Verdict

The hypothesis (promotion, refresh, adopt, rebaseline or boot restores an old sealed or frozen tree over the live tree) is **refuted**. There is no writer outside the replica engine. The twelve workers wrote the old bytes with the engine's ordinary apply, because their manifest said that was the head, and their manifest said so because **they were seeded from a stale snapshot of the store**. The journal is right; the snapshot is not.

Evidence, all read from the store and the workers:

| Path | Journal head (newest event) | What the workers wrote | Snapshot head (`1797647515047-g1-m16`, 12-19 03:32 and every later snapshot) |
| --- | --- | --- | --- |
| `gateway-tools/.../Cargo.toml` | `0791e272` (g1-m14 hlc `1797524485343`, member of change set `1797524479366`) | `ae24cd6d` | `ae24cd6d` (hlc `1797524465214`, the edit 20 s before the revert) |
| `.cargo/config.toml` | `3906a056` (hlc `1797399602934`) | `58a51b8b` (10 302 B, mtime 10:56 on g1-m14, 11:22 on g1-m11) | `58a51b8b` (hlc `1797380539883`, two puts older than the head) |
| `wgpu/.../raster-sources/.../Cargo.toml` | `a1eae204` | `467f4f32` | `467f4f32` |
| `native-tools/.../Cargo.toml` | `24cbf69e` | `8679286e` | `8679286e` |

The write times fit too: every worker file mtime of these paths lies between 10:47 and 11:22 UTC, the minutes of the restart, rebaseline and `stale-daemon` rounds, where a replica reseeds its manifest from the newest snapshot (`jump`, refold, proof; the journal below the snapshot cursors is gone for most origins). The promotion windows themselves wrote nothing: no `git` call, no sealed snapshot copy and no remote-cache restore targets the live tree (grepped `restore|checkout|reset|stash|cpSync|copyFile|renameSync` in the sealed promotion, the fleet collect classes, the remote-execution and checkout-test code; the only writers of the live tree are `engine-follow` (apply), `engine-sets` (`commit_set`), `↩️undo` and `🧱️partial`, all journal-driven).

Why nobody saw it: the attestation, the proof and the drift audit all measure the worker against its **manifest**, and the manifest is the stale head (equal to the disk). Only a comparison with the journal's newest event, or with the coordinator's disk, shows it.

## 2. Root cause in the snapshot

The daily compaction (`semio-fleet-compact`, `repo ... compact`, TypeScript `fleetCompactV1` -> `snapshotV1` -> `foldStoreV1(storeHeldFoldV1)`) folds the store with the held-origin rule: the puts of an origin whose attestation is below the publish floor are released only when `heldReleaseVerdictV1` says they are no stale tree. Two defects:

1. **No running head in a batch.** `storeHeldFoldV1.release` judged every put of one batch against the head *before the batch*. Two consecutive edits of one file by a held origin (g1-m14: `ae24cd6d` on base `0791e272`, then `0791e272` on base `ae24cd6d`, one segment) released the first (its base is the head) and held the second (its base is not the head), so the snapshot kept the edit and lost the revert. The replica twin `partitionHeldV1` and the Rust `partition_held` already keep a running head; the store fold did not. Measured on the snapshot of 12-17 03:30: 3 124 held-origin set puts and 4 450 blind puts were older in the snapshot than in the journal, plus 1 710 based puts.
2. **The error is permanent.** A snapshot is the base of the next one (`read_newest_snapshot` + the tail behind the cursors), the journal below the cursors is retired, and the replicas write lag snapshots from the newest one. A wrong head is never revisited; every later snapshot copies it (all 14 snapshots of 12-18 to 12-19 hold `ae24cd6d`).

## 3. Fixes (schema first, vectors, independent oracle)

- Schema `🎣️tiers/🧬️schema/🔣️.json`: `HeldBatchCase` (batch of events, heads before, expected release flags), `DriftAuditStarveCase`, `DriftAuditPolicy.starveSeconds` (60); fixture keys `heldBatches` (11 vectors, incl. the g1-m14 case) and `driftAuditStarves` (6 vectors) in `🧪️tests/🧫️fixtures/🔣️.json`.
- `heldBatchReleasedV1` (`🎣️tiers/🟦️.ts`) and `held_batch_released` (`🎣️tiers/🦀️.rs`): each put judged against the head the batch left; delete, link, Git and cache paths and held puts never move the head. `storeHeldFoldV1` (`🔁️replica/🧮️operations/🟦️.ts`) uses it. Independent oracle: `🎣️tiers/🧪️tests/🐍️.py` (standard library plus jsonschema) re-derives both vector sets, 0 mismatches.
- **Replay of the retained journal** (`replayRetainedV1`, `foldInto(..., replay)`, used by `snapshotV1`): before folding behind its cursor, each origin's retained segments below the snapshot cursor are folded again (newest hlc wins, held rule as above), so a snapshot that inherited a stale head mends itself as long as the journal still holds the newer event. The next daily snapshot heals what the earlier bug left.
- Test `🔁️replica/🧪️tests/📸️held-snapshot.ts`: consecutive edits of a held origin, a blind put between released ones, and a stale snapshot mended by the next one (real store on disk).

## 4. Drift audit stall

12 of 19 workers showed `checked: 23` for up to 20 h. Cause (not the hash or the register walk): the daemon runs `drift_step` only in a turn that is idle (`!busy`, no walk, nothing touched) and the engine also required an empty apply queue (`drift_idle`). A worker on a hot tree (other agents write every second, the full walk runs continuously, log lines `Walking the tree: n of 498081 paths`) is never idle, so the audit never ran after its first rows. Fix:

- `drift_idle` -> `drift_ready` (`⚙️engine/🔭️drift/🦀️.rs`): no queue condition; the rows of queued paths are already `pending` rows the audit leaves alone.
- Daemon (`🏃️daemon/🦀️.rs`): a slice also runs in a busy turn once `starveSeconds` passed since the last (`drift_audit_starved`, schema `DriftAuditStarveCase`); the slice stays bounded (512 rows, 64 MiB, 250 ms).
- `Cycle.lastMs` (`🔭️engine-drift/🦀️.rs`) is attested as `driftAudit.lastMs` (schema `🩺️attest`, type `FleetAttestationV1`), so a stalled audit shows as a stale `lastMs` with `running: true`.
- Not changed, said plainly: the audit compares the disk with the replica's own manifest head. A worker seeded from a wrong snapshot still passes it. Detection of that class stays with the journal-based coordinator sweep (`🧹️disk-sweep`) and the `manifestHeads` honest-sync check; the snapshot fix removes the source.

## 5. Repair of the data

1. Mended snapshot. `snapshot-write.ts` (ticket) ran the compaction's own `snapshotV1` with the fix on the coordinator: `snapshots/g1-server/1797726897707-000000-g1-server.json` (12-20 00:34 UTC, 1 258 054 entries), newest of the store, so every later seed, lag snapshot and the next daily compaction start from it. Checked against the retained journal (`snapcheck2.py` over all origins, cursors respected): 0 heads older than a retained event (the snapshot of 12-19 03:32 had 4 795 of them, 3 233 whose newest event is a set member and 1 562 plain; the newest base before the mend 4 311). `gateway-tools/Cargo.toml` head `0791e272`, `.cargo/config.toml` head `3906a056`. Third-party check of the repair: all 3 907 repaired heads whose file exists on the coordinator equal the coordinator's disk bytes (none equals the stale snapshot head); the other 404 are paths the coordinator does not hold.
2. Disk of the workers. `worker-stale-sweep.ts` read those 3 907 files through the gate verb `read` from 15 workers: 176 distinct paths differed on 11 to 13 workers each (`.cargo/config.toml`, ticket notes of 11-22 to 11-26, `🟨️.d.mts` of `owner-discovery`, ...; m01 and the coordinator-like replicas had 3; m02 and m06 lag), 17 rows without hash (a `.git/refs/remotes/...` ref and one `.try` file, refused by the verb) were left alone. `worker-disk-repair.ts` proved for 174 of them that the coordinator's file is the content of the newest journal event, and wrote 174 authority requests (batch `1797727185899-702cc8ee`), published as ordinary puts. Re-sweep two minutes later: m03, m07, m10, m11, m12, m13, m14, m15 differ in 1 path (the unreadable ref), m01 in 2; m02 and m06 (replica backlog) were still at 157 and 61 and converge when their queue drains.
3. The six paths of `replica-divergence-2.md` stay as repaired there.


## 6. Verification and rollout

- Vectors and oracle: `python3 -E 🎣️tiers/🧪️tests/🐍️.py`: 236 vectors, 0 mismatches (held batches, drift audit starve and everything before).
- Rust: `repo cargo --language=en --store=shared --configuration=prototype -- test -p semio-framework-replica-tiers`: 37 pass (the `heldBatches` and `driftAuditStarves` vectors, `starveSeconds` bound); `... test -p semio-framework-replica-engine --tests -- drift`: 3 pass (new: `the_drift_audit_looks_at_a_replica_with_a_busy_queue_and_attests_when_it_last_looked`); `... check -p semio-framework-replica-daemon`: exit 0. The full engine suite run (`🗑️generated/stale-writer-engine-full.log`) was still waiting for cargo capacity when this note was written.
- TypeScript (`repo test-file`): tiers `🧪️tests/🟦️.ts` 514 pass (held batch and starve vectors); `📸️held-snapshot.ts` 3 pass (consecutive edits, blind put between, stale snapshot mended); attest `🧪️tests/🟦️.ts` and replica `🔏️held-rebuild.ts` pass (schema accepts `lastMs`, the held fold still keeps a held origin's base-less tree out).
- Promotion: `SEMIO_REPO_SEAL=promote ... repo doctor --only=tools --language=en` exit 0 on attempt 6 (`promote-stale-writer.sh`, the promotion lock was held by other agents for the first five), so the sealed TypeScript carries `heldBatchReleasedV1`, the replay and the new snapshot rule; the next daily compaction uses them.
- Native daemon (drift audit under load, `lastMs`): the install `repo run repo-mcp:install` (`install-stale-writer.sh`, log `🗑️generated/install-stale-writer.log`) was started and was still compiling on a host with load 40 to 55; the workers adopt the binary by the paths of `replica-daemon-rollout.md` section 3 once it is published. Until then the workers keep the old drift audit, but they no longer get a stale head from the store (snapshot mended) and the 174 stale files are republished.

## 7. Not done

- The Rust `fleet_compact` (`🗜️compaction/🦀️.rs`) folds plain (no held rule); it never produced these snapshots (the daily job is the TypeScript compact) and needs no change, but the two compactions disagree by design. Making the held rule one shared function is a follow-up.
- Seeded replicas do not re-fold the retained journal themselves (engine `seed_step`); they rely on the mended snapshot. Doing it in the engine would re-judge old events with the local ring and could re-open the divergence class of `replica-divergence.md`.
- `🧹️disk-sweep` names are unchanged (it did not cover `.cargo/config.toml`); the repair of section 5 used the list of stale heads instead.

## 8. Files

- Changed: `🎣️tiers/` (`🟦️.ts`, `🦀️.rs`, `🧬️schema/🔣️.json`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🐍️.py`, `🧪️tests/🟦️.ts`, `🧪️tests/🦀️.rs`), `🔁️replica/🧮️operations/🟦️.ts`, `🔁️replica/⚙️engine/🔭️drift/🦀️.rs`, `🔁️replica/🔭️engine-drift/🦀️.rs`, `🔁️replica/🏃️daemon/🦀️.rs`, `🔁️replica/⚙️engine/🧪️tests/🦀️.rs`, `🩺️attest/🟦️.ts`, `🩺️attest/🧬️schema/🔣️.json` (all below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`).
- New: `🔁️replica/🧪️tests/📸️held-snapshot.ts`.
- Ticket scripts: `snapshot-repair.ts` (diff of the heads, `--write`), `snapshot-write.ts` (the compaction's `snapshotV1`), `worker-stale-sweep.ts` (disk of workers against a list of paths), `promote-stale-writer.sh`, `install-stale-writer.sh`; reused `worker-disk-repair.ts`, `path-history.ts`.

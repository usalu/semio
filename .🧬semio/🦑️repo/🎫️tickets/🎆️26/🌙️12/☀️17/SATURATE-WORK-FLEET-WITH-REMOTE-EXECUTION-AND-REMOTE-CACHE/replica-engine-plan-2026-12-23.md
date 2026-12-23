# Replica engine: plan (2026-12-23, ~17:00, nothing landed)

## 0. Machines that publish nothing (top of the list)

The marker exists on m04, m05, m06, m12 and m13. The causes differ; only one is shared.

| Machine | What holds it (status, attestation; 17:30) | Last put |
|---|---|---|
| m13 | daemon says `unsealed`: publishing stops **before** the lift code | 21.12 15:46 |
| m06 | `unsealed` too (attestation of 22.12 01:03), 20 unappliable paths | 21.12 04:54 |
| m12 | daemon not running since 22.12; it attested `sync: true` until then, so it was not receive-only for days | 22.12 05:49 |
| m04 | sync off on purpose, 35 544 queued | 20.12 15:02 |
| m05 | sync off on purpose, daemon does not start, 171 649 queued, not resynced | 18.12 22:52 |

**Shared cause (m06, m13).** The daemon looks for the seal of its binary once at start. The seal for the running darwin binary (`fb1d489b`) is in the store now, so that look failed back then (why is not known; m13 logged stale NFS handles). The running binary has no second look: `SealRecheck` is in live source and in the builds of 22.12, but the workers run `e13d499a`, built before. `unsealed` then stays until a restart.
**Smallest fix.** No engine change: ship a darwin binary that has `SealRecheck`, or restart the replica (`restart-replica`). Its vectors exist (`🔏️seal-recheck.json`); the TypeScript replica needs no seal and has no twin.

**Lift condition (your proposal).** Right for a busy fleet: both twins demand an empty queue and every head reached in the same instant, on every pass until the lift. Change: store the heads in the marker when it is set and compare against those; drop "queue empty" for paths whose queued event is newer than them. Test in both twins: marker, a put every pass, lift happens once the stored heads are applied. It is not what holds m06/m13 today.

**Two claims checked.** `resynced.json` is honoured by `rebaseline_age` (promotion and takeover) in Rust and TypeScript, not by `rebaseline_active` in either; so an unlifted marker plus an old `resynced.json` counts as "no rebaseline" for promotion. That is its own small bug: compare the hlc. m08 did not get out by publishing: its last put is 20.12 09:31. It attests `ground ok`, `sync false` and a queue of 113; its marker cannot be read (ssh refused).

## What exists

m03's version was read from the saved copy. None of it was compiled or tested by me.

| Problem | Live now | On m03 only (unpublished) | Missing |
|---|---|---|---|
| (a) journal re-read per pass | no fix | no fix: `📜️engine-history` is unedited; `↩️returns/📇️index` indexes **git** history for something else | all of it |
| (b) half-sent sets | change-set marks, apply gate | `🔁️replica/🧩️change-set` (Rust, TS twin, fixture, 3 scenarios), wired into publish: a round with an undecided path stays back | landing it; a rule that an importer waits for the file it needs across rounds |
| (c) old delete rows (g1-server-1338) | none | `🪦️expiry`: the rule with a test, **not wired** ("nothing forgets a row yet"). g1-m20 has a fixture and Python oracle in ticket DEV-WFC | wiring, both twins |
| (d) touched pack (g1-server-1352) | **done today**: `pack_turn` keeps progress for a freshened pack; `🧪️tests/🧬️freshened` (16:45) | – | reaching the workers |

Also only on m03: a take-back gate, engine drift repair, a walk memo, sync-off tests. These belong to their owner and are left alone.

## Holds

- g1-server-1296 and 1301 ask everybody not to edit engine, publish or their tests until the g1-server landing of 12-23. Live engine, publish and packgate changed at 15:47, and (d) arrived with that. Whether it was that landing is inferred, not confirmed.
- `77e179bf` holds a claim on `⚙️engine/🦀️.rs` (build repair).
- Staging does not touch live files. Landing needs both holds cleared.

## Order

1. **(a), now.** A history index that stays in the replica. Each pass reads only what segments gained: it keeps a read offset per segment, takes whole lines only, reads new segments and origins, and rebuilds if a segment shrank. `indexed()`, `indexed_shas()` and `stored_put_paths()` all answer from it. Events of segments that compaction removes stay remembered.
   - Shared vectors (append, torn tail, rotation, new origin, shrink, removal) for Rust and TypeScript, checked by an independent Python reading.
   - Measurement on a copy of `origins/*/segments` in the scratchpad.
   - Cost: the index stays in memory. Kept compact it is about 100–150 MB (estimate) on a daemon that already holds 2–3.5 GB, which is why (c) follows.
2. **(c).** Wire `🪦️expiry` with the g1-m20 fixture. Frees up to about 1 GB per daemon (blocker's estimate) and more than pays for (a).
3. **(b).** Take m03's `🧩️change-set` as it is, together with its owner; then decide whether importer order across rounds is still needed. No second version.
4. **(d).** Nothing to build.

## Rollout

Separate step, after your agreement: trial on m18 or m20 (`adopt`, 90 s), then the rest in groups. The sync on m03 stays as it is.

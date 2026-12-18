# Fleet replica catch-up: measurements, causes, fixes

## 1. Measured (store `attest.json` / `activity.json` plus gate `status` and `log`, 18 Dec 2026 04:35 to 05:15 CET)

| worker | queue at start | queue 20 min later | net apply | files | mode |
| --- | --- | --- | --- | --- | --- |
| g1-m06 | 105,104 | see section 5 | about 0.6 paths/s | 860k (fleet: 410k) | rebaseline marker set, `resynced:false`, compare 434,687 of 441,958 rows |
| g1-m17 | 11,801 (grew to 14.5k) | see section 5 | about 0.8 paths/s | 437k | rebaseline `resynced:true` |
| g1-m14 | 4,947 | see section 5 | about 0.55 paths/s | 446k | apply |
| g1-m01 | 1,705 | see section 5 | about 0.8 paths/s | 410k | apply |

Findings, in order of weight:
- **The apply rate is 0.5 to 0.8 paths/s on every worker.** Journal inflow is small (about 0.07 events/s fleet wide in a 90 s sample), so the backlog is not inflow. It is work the replica discovered itself (the rebaseline compare of m06 and m17 queues every file that differs from the head: 450k extra rows on m06) plus a standing queue of about 2,000 on every machine.
- **About 95 percent of every queue are loose git objects** (`absorb` counters of `activity.json`: m06 examined 102,978 and left 97,322; m17 9,152 of 9,152; m01 1,111 of 1,164; m16 1,991 of 2,050). Tiny content-addressed files, written one by one from the NFS store.
- **The loop is one serial thread, the follow lap overruns its slice.** Gate `log` slow-turn lines (m06, 43 min, 60 turns): follow 1,474 s, publish 955 s, 2,680 s in total; one turn took 250 s in follow although the catch-up slice is 4 s. m17: follow 1,087 s, publish 709 s in 56 turns. m01 (healthy): follow 68 s over 60 turns.
- **Serial NFS round trips per path.** `stage_ahead` (which pre-copies the next small blobs with 16 workers) first did `blob.is_file()` on the NFS store for up to `4 x batch` candidates one after the other, and `put` stat-ed the blob again although a pre-staged copy existed. With the store on NFS (192.168.178.70, 20 machines) each stat costs tens to hundreds of ms, so the parallel pool was fed by a serial front. This matches follow laps of 15 to 55 s with a handful of paths applied. Not profiled on the workers (no shell); the beat step sampled twice on m06 was `apply`, on m17 `refresh-fold`.
- **No queue-driven snapshot jump exists in the native daemon.** The JS replica has `jumpIfFar` (cursor distance >= `catchUpEvents` 20,000, only when `compaction.automatic`); the Rust engine jumps only on a journal gap (`jump_wanted`). The cursors of m06/m17 sit at the head (a few KB behind), so even the JS rule would not fire: the backlog is in the apply queue, not in the journal. A snapshot jump would not shorten it (the snapshot adoption enqueues the same paths). Threshold and trigger are therefore not wrong, they measure the wrong quantity for this case.
- **`sync:false` everywhere is an attestation artifact.** m06, m17, m14, m01, m16 and every other worker (code 73527fd9) write the plain fallback record (`failures: attest-refused`, hard coded `sync:false`, no `unappliable`, `expected`, `manifestRows`...): their full record is refused by the attestation schema and the reason was never recorded. Only g1-server (code 55b80edb) writes a full record. Anything that gates on `sync` (sidecar gating, healer, `fleet why-not-ready`) is blind on all workers.
- Retirement is not the cause: m06/m17/m14/m01 are lifted (probation records), the retired ones are m05 only.

## 2. Fixes in source

1. `🔁️replica/🛬️engine-follow/🦀️.rs` (Rust engine): `stage_ahead` no longer stats blobs serially; the existence check happens inside the 16 workers (`copy_verified` fails for a missing blob, the row is simply not staged). `put` skips the blob stat when a valid pre-staged copy exists. Test `a_staged_batch_checks_its_blobs_inside_the_workers_so_a_missing_blob_neither_stalls_nor_blocks_the_rest` in `⚙️engine/🧪️tests/🦀️.rs`. **Not compiled or run**: this host refuses Rust (`Compiler partition custody refused: Unavailable(Identity)`, the case-sensitive lane fault of fleet-case-sensitive-lane.md section 1), `repo test-rust` ended in 76 s with that refusal. Needs a Rust-capable machine and a sealed native build before any worker runs it.
2. `🩺️attest/🩺️attester/🦀️.rs` (+ test in `🩺️attest/🧪️tests/🦀️.rs`): the plain fallback record now carries a `faults` entry `attest-refused` whose text is the schema refusal (clipped to 512), so the cause of `sync:false` becomes readable from `attest.json`. Same status: not compiled here. Note: another agent edited `plain()` at the same time (`queue.checkout`); the edit was made on top of theirs.
3. Sidecar launcher (task 3): `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🛌️catch-up/🟦️.ts` (new) and `🟦️.ts`. When a role ends on a torn checkout (message `Cannot find module`, `Export named ... not found`, or none) within the stable window and the fresh attestation of this machine shows `queue.incoming > 0` (the `sync` flag is deliberately not read, see above), the launcher does not climb the crash ladder (up to 300 s): it retries every 30 s, and writes the typed record `v1/origins/<origin>/sidecar-catching-up-<role>.json` (`code: replica-catching-up`, events, since, en/de text). The record is removed when the role runs stable. What existed before: `readyReplicaBacklogV1` / `readyReplicaStallV1` (the ready loop only, fixed in fleet-case-sensitive-lane.md section 2); nothing for `agent`/`health`.
4. Tests: `🛰️sidecar/🧪️tests/🛌️catch-up/🟦️.ts`, 4 tests, `bun test` passes (22 expects). `repo typecheck --local` of the two sources: 0 errors. `repo test-file` could not run it: the pinned test tool bazel is not provisioned on g1-server (`repo tools setup all`).

## 3. Not done / open
- The launcher change has no integration test with a real crashing child; the pure decision and the record writers are tested.
- Remote effect needs the new code on the workers: the sidecar change reaches them only when their replica has applied it (the torn tree is the problem it addresses), the Rust changes need a sealed native build, which this host cannot make.
- Apply rate beyond 1 path/s needs measurement on a worker (a per-step timing in the slow-turn line would settle fsync versus NFS versus rank cost). Candidate: batch the directory fsyncs of loose objects, and let the absorb pass settle loose objects whose pack witness arrives.
- Root cause of the refused attestation is unknown until a worker runs fix 2.

## 4. Gate actions
No `restart-replica` / `rebaseline` was issued: m06 is at 98 percent of its compare and its state is saved, a restart reopens a 860k file tree (10 to 50 min) and does not change the apply rate; m17 is already resynced. Calls made: `status` and `log` on m06, m17, m14, m01 (read only).

## 5. Queue trend (sampled every 60 s from the store, 5 workers)
Window 19.0 min (start, middle, end):
- g1-m06: 107832 -> 107450 -> 107360 queued (sync False), net 0.41 paths/s
- g1-m17: 14420 -> 13904 -> 13702 queued (sync False), net 0.63 paths/s
- g1-m14: 3836 -> 3611 -> 2994 queued (sync False), net 0.74 paths/s
- g1-m01: 886 -> 510 -> 54 queued (sync True), net 0.73 paths/s
- g1-m16: 1923 -> 1798 -> 1672 queued (sync False), net 0.22 paths/s

## 6. Reverted: .git exclusion

The coordinator asked for `.git/**` to be excluded everywhere (CLAUDE.md: "`.git` is never shared"). I implemented it (empty `GitPolicy.shared`, a queue purge in the Rust follow turn) and it was reverted in full on the coordinator's instruction. Reason: sharing `HEAD`, `packed-refs`, `refs/**` and `objects/**` is a designed, load-bearing feature (README "Git state", commits replicating to the archivist, pack gate, consolidation, the `🌿️git` realm). Retiring it would leave a half-retired realm with failing tests and is not the scope of the catch-up task; the CLAUDE.md line conflicts with that design and the coordinator raises it with the user.

Restored to the exact previous text (`git show HEAD:` for the boundary files, and the README from the store blob of its last good version, so another agent's `queue.checkout` row stays): `🚧️boundary/🧬️schema/🔣️.json` (`GitPolicy` allow-list with `privateRefs`), `🚧️boundary/🟦️.ts`, `🚧️boundary/🛂️policy/🦀️.rs`, `🚧️boundary/🧪️tests/🐍️.py`, `🧪️tests/🟦️.ts`, `🧪️tests/🦀️.rs`, `🧪️tests/🧫️fixtures/🔣️.json`, `README.md` (Git state paragraph). `purge_private_queue` and its test are removed (with the allow-list restored, a private path is dropped by the apply loop as before, and cannot be queued by the fold).

Kept (semantics neutral): the blob existence check inside the stage workers, `put` skipping its own blob stat for a pre-staged copy (with its Rust test), the attester `faults` entry, the sidecar catch-up launcher.

Re-run after the revert: boundary bun suite 87 pass; Python oracle 281,562 vectors, 0 mismatches; `🔁️replica/🧪️tests/🌿️git.ts` see the report. Rust: parse only.

Kept measurement: about 95 percent of every lagging queue are loose git objects (m06 97,322 of 102,978 examined, m17 9,152 of 9,152, m01 1,111 of 1,164, m16 1,991 of 2,050), applied one path per event at 0.4 to 0.9 paths/s.

### Proposal for the real fix (not implemented)
- Loose objects should travel as consolidated packs. The consolidator already builds packs (`consolidate`, group server) and the absorb pass settles every loose object a witness pack holds. Make the producer side pack-first: consolidate loose objects of a burst into one pack event (one blob, one path) shortly after they appear, and stop publishing the individual loose objects once a pack covers them, so a lagging replica reads one pack instead of 100,000 paths and absorbs the objects it has queued.
- Or batch the apply: apply the queued `.git/objects/xx/yyyy` entries in one pass per fan-out directory (one directory listing, one directory fsync per directory, writes without a per-file `F_FULLFSYNC`, because objects are content-addressed and verified by hash and a torn one is recomputed), with blob existence checked in the parallel workers instead of per path. Measure first with a per-step timing in the slow-turn line.
- Either way, measure the apply rate per class (loose object, other file) in `activity.json`, so the next backlog is attributed without a profile.

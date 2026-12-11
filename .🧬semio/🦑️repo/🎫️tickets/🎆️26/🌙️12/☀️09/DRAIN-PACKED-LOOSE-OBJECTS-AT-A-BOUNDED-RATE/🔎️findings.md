# Drain Packed Loose Objects at a Bounded Rate

Ticket for the fleet blocker BOUND-FSEVENTSD-GROWTH-ON-FLEET-MACHINES: one unbounded `git prune-packed` on g1-server (about 460k unlinks) overflows fseventsd's 196,608-entry table, and the replicated loose objects keep coming back.

## 1. Census on g1-server (2026-12-09 23:50)

`git count-objects -v`: count 502,991 loose objects, prune-packable 459,589, 1 pack (`pack-7f7b76c2…`, 8.5 GB, `.keep`, consolidated 2026-12-06). `loose-census.sh` counts by modification day: 10k–131k per day since 2026-11-24, with 24,714 on 12-09 alone. `loose-types.sh` gives the types of the last day: 19,880 trees, 4,833 blobs, 1 commit.

### Writers

| Writer | Where | Volume |
|---|---|---|
| Archivist stage trees | `🌿️git/🟦️.ts` `writeTreeV1` writes stage trees into the real objects dir | main source, about 20k trees per day (g1-server is the archivist) |
| Member folds | `foldIndex` / `mergeTreesV1` | trees per fold |
| Stage blobs | packgate `materializeStageBlobs` writes canonical loose blobs not in fleet packs | blobs |
| Local pack rescue | `rescueLocalPacksV1` loosens objects of unpublished local packs | rare |
| Replica | materialises every peer's loose object (`objects/**` is shared) | fan-out of all of the above to all machines |
| Clients | git add/commit, GitKraken | small |

Git only freshens objects it already holds; it never rewrites a packed object as loose. The 460k prune-packable objects predate the 12-06 consolidation. That run packed every object, but consolidation retires packs only and never removes loose files. With `gc.auto=0` pinned, nothing removed them.

Gap: `refreshConsolidationV1` folds only when waste reaches 1 GiB, so new loose objects were never packed at all.

## 2. Design

All schema-first. The TS module is `🔁️replica/🧷️packgate/🪨️loose/🟦️.ts`, with a Rust twin at `…/🪨️loose/🦀️.rs`. Both are checked against shared vectors in `🧪️tests/🧫️fixtures/🪨️loose-drain.json`, and the Python oracle is `🧪️tests/🪨️loose-drain.py`.

- **Witness**: a pack that may vouch for a loose object on this machine. All of the following must hold (`LooseWitnessFacts`, `looseWitnessV1`):
  - the fleet register holds the `.pack`, `.idx` and `.keep` as puts;
  - this replica applied the `.pack` and `.idx` at the register's hlc, or published that version itself. The consolidating machine never applies its own pack, so g1-server's 8.5 GB pack had no applied row; the witness probe found this at 01:00, and the fix carries an extra test assertion;
  - the `.pack` on disk has the register's size;
  - the local consolidator has not authorised the stem to retire (`.git/semio-packs.json`).

  The `.idx` tables are read without git: fan-out plus binary search, cached by `dev:ino:size:mtimeNs`.
- **Absorb (no write, no delete)**: when the apply (`🛬️materialise`, Rust `follow`) or the heal sweep (`healGitPathV1`, Rust `heal_one`) meets a loose object that a witness holds, it never writes the file. Instead, the applied row becomes `{hlc: manifest hlc, operation: delete}`. Walks, the trust check and `verify` then skip the path and state still agrees with the manifest. A missing file is therefore never read as a local delete, and nothing is published.
- **Drain**: a token bucket in integer arithmetic (`LooseDrainPolicy`):
  - rate 1,500/min, burst 500, one step every 15 s;
  - hard window bound 2,000 per 60 s; a new bucket starts empty, and a clock that goes back gives no credit;
  - per step it walks the fan-out dirs from a cursor and unlinks only objects that are witnessed, not queued for apply, and idle for at least 10 min (`max(mtime, ctime)`);
  - only what was actually unlinked is spent; every unlink is absorbed.

  It is wired into `watchGit` (TS) and the daemon `git-glue` (Rust), and reports progress of stage `loose-drain`.
- **Incremental loose pack** (`🧱️consolidate`, `LoosePackPolicy`): mode `auto`/`loose` packs only the loose objects not yet in a pack, into a new kept pack, when there are at least 10,000 of them or the oldest is older than 24 h. It publishes the pack like a fold and retires nothing. The refresh checks every 60 min and still folds when waste or more than 16 kept packs call for it. The CLI `consolidate` reports `packed` (en/de texts).

### Fleet safety

A machine drains or absorbs an object only when its own copy of a complete, kept, applied fleet pack holds the id. Consolidation publishes the pack and waits until it is published before anything relies on it. Retiring a pack is excluded by the witness rule, and receivers apply pack deletes only when their packs are complete. So no machine can lose an object it lacks in a pack. Deletions of loose objects are never published (the existing pack gate), so the drain is local on each machine and cannot cascade.

### Bound proof

- `takeLooseDrain` grants at most `floor(credit / window)`. Credit is capped at burst × window and refills by elapsed time × rate.
- So any 60 s window grants at most burst + rate = 2,000.
- The oracle and both test suites check every vector and a random cadence sweep: the worst window peak observed is 1,625, which is ≤ 2,000.
- At 1,500/min, 460k objects take about 5.1 h. The fseventsd peak per minute stays at or below 2,000 entries.

## 3. Verification

| Suite | Result |
|---|---|
| `🔁️replica/🧪️tests/🪨️loose-drain.ts` | 6/6 before the incident (vectors and Ajv, window bound, Python oracle 215 checks, idx vs `git show-index`, drain step, two machines: pack, witness, bounded drain to zero, fsck, heal 0, no delete event, absorb of a rewritten loose object, verify clean) |
| `🧱️consolidate/🧪️tests/🟦️.ts` | 12/12 (adds a loose-mode test) |
| `🧪️tests/🩹️heal.ts` | 9/9 |
| `repo cargo test -p semio-framework-replica-packgate --lib` | 9/9 (4 loose tests: vectors, window bound, drain step, idx vs `git show-index`) |
| `repo cargo check -p semio-framework-replica-engine -p semio-framework-replica-daemon --all-targets` | clean, no warnings in the new code |
| `repo cargo test -p semio-framework-replica-engine --lib` | 22/22 (heal sweep, follow, walk never publishes an object delete) |
| `🧪️tests/🌿️git.ts` | 39/40. "a polling worker applies the current stage before Git health can block" also fails with my integration lines disabled (baseline), so it is not caused by this change |

Open:
- After the incident in section 4, the two-machine test stopped converging. The tree mixes stale and current lane files (`🔁️replica/🟦️.ts` imports `EVENT_DAEMON_POLICY_V1`, which the stale `🎣️tiers/🟦️.ts` lacks).

## 4. Incident: Stale Republish by g1-m11 and g1-m07

- At 00:31:20 g1-m11 published 36 paths and at 00:31:54 g1-m07 published 9 paths, all under `🤝️shared-worktree`. Each was an older version: HEAD, or g1-m15's 23:07 copy.
- g1-server logged "kept local edit", yet at 00:31:59 it wrote the stale content to disk.
- I restored from the journal blobs:
  - my five files;
  - `🔁️replica/🟦️.ts`, from g1-m12's 00:30:08 put;
  - three lane files.
- At 00:45:34 g1-m07 re-published the stale `🎣️tiers/🟦️.ts`, and g1-m15, g1-m12 and g1-m10 echoed it.
- The parent session has been alerted, and a note is in the side-session notes folder.
- Handed over at 00:55: the coordinator's publish-lag lane (local_8a435117) owns the fix. It will restore tiers with the `EventDaemonPolicy` export and stop or resync g1-m07 and g1-m11. This ticket makes no further restores until that lane reports the tree loads and stays stable. Tools: `path-history.ts` and `recover-own-puts.ts`.

## 5. Production state on g1-server

- The replica `run` child (pid 55864, started 00:15:58) emitted no `loose-drain` progress. The drain needs a witness: the kept pack must be applied at the register's hlc with a matching size. `witness-probe.ts` prints these facts (read-only). It could not run because the stale schema revert removed `LooseDrainPolicy`, and needs a rerun once the tree is consistent.
- The daemon picks up the drain only after it restarts on a consistent tree.
- Loose count at 23:50 and at 00:29: 502,991 (unchanged).

## Follow-ups

1. Stale republish / "kept" edit overwritten (section 4): a replica bug or a revert on g1-m11/g1-m07. Needs its own ticket.
2. Temp loose leftovers such as `b7/…tmp-7ad572b369` from packgate `writeLoose` do not start with `tmp_`, so they are shared. The temp name should use git's `tmp_obj_` pattern.
3. Git freshens the `.pack` mtime (8.5 GB `pack-7f7b76c2….pack`, last at 00:16:13), which can trigger publish rehash/touch churn.
4. The archivist writes about 20k stage trees per day into the shared objects dir. Writing them to a local alternate, or packing them per stage, would remove the main source of loose objects.
5. `🌿️git.ts` polling-worker test fails without this change (stage apply detached in run mode races `watchGit`).
6. Proof on g1-server: once the daemon runs the drain, sample `git count-objects -v` every 15 min and count `loose-drain` progress per minute (≤ 2,000).

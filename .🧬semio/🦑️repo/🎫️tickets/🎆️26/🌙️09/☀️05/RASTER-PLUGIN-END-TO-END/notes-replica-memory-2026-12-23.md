# Replica daemon memory on g1-m18 (2026-12-23, 18:56–19:18)

Read-only: `ps`, `footprint`, `vmmap --summary`, `sample`, `.cache/f` records, a copy of `state.ckp`. Nothing was restarted, signalled (only my own samplers), built or changed in the replica.
Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`.

## Result

1. **Main cause (proven): one in-memory row for every path ever seen, deleted ones included.** `state.ckp` holds 1,305,880 rows: 793,685 deletes, of which 711,734 are deleted loose git objects (54.5 % of all rows).
2. **The same rows are held several times (read from code).** Two `String`-keyed maps live as long as the process (`🔁️replica/⚙️engine/🦀️.rs:53` `files`, `:54` `manifest`). Every save copies all rows (`⚙️engine/💽️persist/🦀️.rs:21-24`) and builds the columnar tables and the part bytes on top (`💽️engine-persist/🦀️.rs:101-129`). Saves run every 60 s or more (`🏃️daemon/🦀️.rs:609`, `persistMilliseconds`).
3. **Not the backlog (proven).** The queue was 815–852 rows, not 12,700, and the footprint was still 2.4–3.9 GB.
4. **Second problem (proven): the running binary starts a whole-history `git log` again and again, and it is killed every time.** It lived 9.4–9.7 s in 4 of 4 timed runs; the limit is 10 s (`🎣️tiers/🧬️schema/🔣️.json:1696`).

Both are already filed: `g1-server-1338` / `g1-m22-123` (rows, accepted p1) and `g1-m02-317` (git log). No new blocker.

## Samples

`footprint` every 60 s, 20 samples, pid 38023, 27 h old:

| time | footprint | Malloc Small | Malloc Large | queue |
| --- | --- | --- | --- | --- |
| 18:58 | 3802 MB | 2271 | 1512 | |
| 18:59 | 2395 MB | 1700 | 678 | |
| 19:02 | 3118 MB | 2158 | 942 | 815 |
| 19:05 | 3937 MB | 2311 | 1606 | |
| 19:11 | 2831 MB | 1877 | 935 | |
| 19:14 | 3835 MB | 2284 | 1532 | 815 |
| 19:15 | 2466 MB | 1779 | 669 | |
| 19:16 | 3282 MB | 1976 | 1289 | 852 (19:17) |

Minimum 2395, maximum 3946, mean 3457, process peak 4820. It swings by about 1.5 GB within a minute; no rising minimum is visible in 19 minutes (too short to exclude a slow leak; `g1-server-1338` reports no growth with uptime on other machines).

`vmmap` at 18:56: 17.0 M allocations, 3.1 GB allocated, 1 % fragmentation. At 19:17: 13.3 M, 2.1 GB, 15 %. "Malloc Large (empty)" held about 0.8 GB swapped at 18:56 and 0.5 GB resident plus swapped at 19:17: freed blocks that still count.

## Structures and estimated bytes

Rows: 593,334 live or other (mean path class 167 B), 711,734 dead objects (path class 64 B), 133 MB of path bytes. **Estimates from type layout; nothing was measured per structure.**

| structure | where | bound | entries here | estimate |
| --- | --- | --- | --- | --- |
| `files: BTreeMap<String, Known>` | engine `:53` | every path ever seen | 1.31 M | ~0.39 GB |
| `manifest: HashMap<String, Entry>` | engine `:54` | same; table has 2²¹ slots | 1.31 M | ~0.41 GB |
| save: row copy (`Vec<(String, StateEntry)>`) | persist `:21` | per save | 1.31 M | ~0.37 GB, temporary |
| save: tables + checkpoint parts | engine-persist `:101-129` | per save | 1.31 M | 0.3–0.6 GB, temporary (`state.ckp` is 269 MB) |
| journal index of a publish round | `🔁️replica/📜️engine-history/🦀️.rs:56-68` | all retained segments of all origins | 246 MB, 752,839 lines, 186 files | ~0.2 GB, per round |
| `twin_index` (folded path → path) | `🔁️replica/🛬️engine-follow/🦀️.rs:603-609` | live paths, rebuilt after a fold | ~0.5 M | ~0.15 GB |
| `verdicts` (row verdict per path) | engine `:153` | live shared paths | ≤0.6 M | ~0.1 GB |
| `shas_cache` (every put hash of the journals) | engine `:66`, `:640` | journal size | unknown | tens of MB |
| `lineage`, `held_lines`, rings, `recent.hashes` memo (6.6 MB) | engine `:57-96` | per path / capped | small here | tens of MB |
| cursors, per-peer state | engine `:55` | 24 origins | 24 | negligible |

The two maps need about 6 allocations per put row and 4 per delete row (~6 M). A save adds ~4 M, the journal index ~2 M, `twin_index` ~1 M. That covers most of the 13–17 M seen.

## Git processes

- **What:** `git … log --format= --name-only --no-renames --no-color -z efdf149e…`, parent 38023, no pathspec. 37 starts seen in 18 minutes (5 s polling), about one every 30 s, each about 9.5 s.
- **Why:** the daemon runs `fleet/entry/native/repo` of 12-22 15:49, which behaves like commit `d9a463a0` (`committed_paths` over the whole history, and `Err(_) => retry` for the path). Every round with a new path without a head asks again; the run is killed at 10 s; the path is retried. `g1-m02-317` measured 285 MB of output, 6 s warm and 14–24 s cold.
- **Correction:** I had inferred that new files of g1-m18 are held back. They are not, as far as sampled: the coordinator compared 433 files and 432 were identical on g1-server. The killed runs are proven; an effect on publication is not.
- **Size (measured, corrects the 0.6–0.7 GB):** RSS 0.4–1.7 GB, but footprint only 12–100 MB. The rest is clean mapped pack pages (the large pack is 8.5 GB). They push file cache out, but the system can drop them. The output the daemon buffers and discards is its own memory (`🌿️git/🏃️runner/🦀️.rs`).
- **Avoid:** already fixed in the live source since `fc3819f4` (`🌿️git/📚️committed/🦀️.rs:26-57` passes the asked paths). It only needs a released binary.
- **Share (not implemented):** history below a commit never changes, so keep `tip → {path: touched}` in the replica and ask git only for new paths. Keep only complete answers, drop the map when the tip moves. TypeScript twin: `committedPathsV1`, `🌿️git/🟦️.ts:1598`.
- Also seen: a `git maintenance run --auto` with `repack --cruft` over all objects, running for minutes (parent 1, not the daemon, about 100 MB).

## Fix design

| step | change | saving (estimate) | state |
| --- | --- | --- | --- |
| 0 | Release a sealed binary from current source | ends the git loop | process; `g1-m02-317` |
| 1 | Do not load rows of deleted loose objects | ~0.35 GB steady, ~0.7 GB at a save | **patch next to this file** |
| 2 | Keep the columnar tables as the live state instead of the two maps; write the checkpoint from them without a row copy | from ~0.8 GB maps + ~0.7 GB save copies to roughly 0.3–0.4 GB | design only, engine rewrite |
| 3 | Journal index kept across rounds, read by appended bytes only | removes the per-round build; costs 0.1–0.15 GB steady | claimed (`fleet-recovery`), plan in ticket SATURATE-WORK-FLEET |
| 4 | Key `twin_index` and `verdicts` by path id | ~0.2 GB | follows from 2 |

With 1, 2 and 4 I expect well under 1 GB. That is a target, not a result. A memory budget with restart is at most a guard.

## Patch: `replica-spent-object-rows-2026-12-23.patch`

NOT applied. `git apply --check` passes on the tree of 19:09. **Not compiled, no Rust or TypeScript test run.** The Python oracle ran: `ok 10003 -> 3`.

- Rule: at load, drop a row when register and manifest are both a delete, the path is below `.git/objects/`, and the queue does not hold it. Rust `💽️engine-persist/🦀️.rs` and TypeScript twin `expireSpentObjectsV1` in `🔁️replica/🟦️.ts`.
- Tests: shared cases `💽️engine-persist/🧪️tests/🔣️.json` and oracle `🐍️.py` (both from g1-m20, ticket DEV-WFC), plus `🦀️.rs` and `🟦️.ts`.
- Takes effect at the next daemon start after a release. Local state only; no protocol change. `proof_row` already leaves `.git/objects` out of the digest (`🧾️manifest-proof/🧮️digest/🦀️.rs:36`).
- **Open for the owner** (`938be06a`; triage `g1-server-1340`):
  - A replayed old put (refold, snapshot seed, returning machine) is no longer refused by a tombstone. Objects are named by content, so it can bring back a loose object but not wrong bytes; `loose_held` and the drain remove packed ones. Argued, not tested.
  - New delete rows collect until the next start.
  - Existing engine scenarios that expect such a row after a reopen were not searched or run.
  - An unwired `🪦️expiry` module with the same aim is said to exist on m03 (`replica-engine-plan-2026-12-23.md`). Keep one.
- Holds `g1-server-1296/1301` (no parallel edits of engine, daemon, publish) have no resolve event. Claims seen: `🏃️daemon/` (`c843bb53`), `📜️engine-history/` (`fleet-recovery`). The patch touches neither.

## Who worked on these files

Git has one author for everything (archivist). Last commits of engine and engine-persist: `efdf149e` (12-23 14:40). Agents on the problem: `bab75078` (measured rows), `938be06a` (engine owner, fixture), `e357b3d8` (first report), `b02d04b5` (git loop).

## Would a restart help?

**Barely, and not for long.** A fresh daemon loads the same rows. Elsewhere it was at 1.9 GB after two minutes and up to 2.8 GB within eight (`replica-memory-growth.md`), against 2.4–3.9 GB here. Expect well below 1 GB back, mostly the retained empty blocks, then the same swings.

- **Owned command:** `repo fleet mesh call g1-m18 restart-replica` runs `launchctl kickstart -k` for the replica agent (`🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`, `meshRestartReplicaV1`). `--handover` is how a new daemon takes the lock: it asks the holder once to stop (`🔒️lock/🦀️.rs:133`); it is not a separate user command.
- **Clean stop (read from code):** the daemon leaves the loop, saves its state and releases the lock (`🏃️daemon/🦀️.rs` end of `run`).
- **Other machines:** unaffected; they read the shared store. Incoming changes stay queued in the checkpoint; local edits stay on disk and are published by the next walk. Publishing and applying on g1-m18 pause while it loads.
- **Before:** check that `.cache/f/boot/rebaseline.json` is absent (it was) and keep a copy of `state.ckp`.
- **Risk:** the binary checks its seal only once at start; machines on this code became `unsealed` (no publishing) when that look failed (`replica-engine-plan-2026-12-23.md`, m06/m13).
- A restart does **not** install the git or memory fix; it starts the same binary.

## Unproven

- All per-structure byte figures and savings.
- Which structure causes which part of the swing (needs an allocation counter in a new build).
- Slow leak over days.
- That git never succeeds on this Mac (4 of 4 timed runs ended at the limit), and what a killed run holds back.
- What the 12,700 waiting files of last night did to memory then.

## Build needed

Compile and test `semio-framework-replica-engine-persist` and the engine scenarios, run the TypeScript test of the patch, then a sealed release.

## Checked by the coordinator, 19:27

The inference that new files of g1-m18 are not published is refuted. 433 sampled files changed here between 07:00 and 19:19 were compared by content: 432 identical on g1-server, 429 on g1-m14. The timed out `git log` costs time and memory but does not stop publishing.

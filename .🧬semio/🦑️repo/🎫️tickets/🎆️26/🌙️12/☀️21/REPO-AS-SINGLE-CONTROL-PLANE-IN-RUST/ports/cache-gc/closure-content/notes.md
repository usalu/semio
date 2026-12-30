# 🧹️ Bounding `.cache/f/closure-content` (aff713, 22 Dec, for turn 14)

## Who writes, who reads
- Writer: `writeClosureContentV1` in `🧭️script-inputs/🟨️.mjs`, from `closureGraphAnswerV1`. One file per (segments, digest, answer), temp file and rename, never rewritten.
- Reader: `closureContentHoldsV1`, from `closureGraphFactHoldsV1`: judges a stored `closure-graph` row when the machine's graph cannot. One synchronous read of one file.
- Nothing removed records. 22 Dec: 2628 files, 2.8 GiB.

## What makes a record superfluous
A removed record only makes its row not hold (recompute), never hold wrongly. So no list of current closures is needed: last use decides. "Longest-running reader" is one `readFileSync`; the area's quiet time (1 h) is far above it.
Access times do not advance on this volume, so reader and writer renew the modification time (at most every 10 min).

## Rollout (`port.py`, `--check` is the default)
Coordinator's decision, 22 Dec: one stage. These records are pure recomputation and the user was told about them. `--write` (inside a turn, the ledger is embedded by Rust) adds the area at 1 GiB and 7 days. The native root maximum stays; `run-records` gives up the GiB (8 to 7 GiB; `.cache/f/runs` holds 0.21 GiB).

## Evidence before the first enforcing run
`port.py --report`, read-only, 22 Dec, on the live directory:

    2628 records, 2998378008 bytes; the first run would remove 1600 records, 1925400626 bytes, and keep 1072977382 bytes

Run it again directly before turn 14 applies the area and add the line here.

## Per-run cap (`../run-cap/run-cap.patch`, turn 14, after `adopted-booking.patch`)
Written by aff713 (ab80760a0d249442b closed out). One run removes at most `removalsPerTarget` 512 units of a target; the rest is reported (en/de) and taken next run; a requested reclaim or inode pressure is not limited; a dry run still lists everything and says how much one run takes. It needs `windows-short-root.patch` and `claim-helper.patch` first. So the first enforcing run on this area takes 512 of the 1,600 records, four runs in all.

## Rust reader
No Rust source names `closure-content` or judges `closure-graph` rows, and no patch under `ports/` does (searched 22 Dec). So nothing Rust uses is pruned as unused. A Rust reader added later must renew the modification time on a successful read.

## Checked, on a scratch clone
New cases 2 pass (ledger planner against a Python oracle; running reader, interrupted writer and collection; reader and writer renew; removed record stale), ledger tests 18 pass, `content-key` 1 pass. In the clone `📦️parsers/node_modules/typescript` had to be linked by hand.

## Not done
- No per-run cap: the collector is cancellable but not capped; a cap belongs into the runner.
- `cache status` and `cache gc --dry-run` showing the area follows from the generic tree-area path; not run.
- The Rust collector (`🔭️cache-gc-reader`, `areas` and `names`) takes every child of a tree area as a unit, files included, like TypeScript (read, not run).

## `state.ckp` and `state.ckp.prev`
Intended: `.prev` is the last good checkpoint, read with `state.wal.prev` and `state.wal` when the newest is corrupt or missing (`💽️engine-persist/🦀️.rs`, `replay_previous`; TypeScript twin). Not a cache, do not prune. The open question is why one checkpoint is 264 MB; not examined.

Checked on a scratch clone with the turn 14 patches applied: run-cap cases 4 pass (schedule against a Python oracle, three runs, dry run, requested reclaim); the other 56 collector test files give the same results with and without the cap (4 of them red in both).

22 Dec, 21:03: applied once by hand while the third install attempt waited for disk space (newest 1 GiB kept, `[0-9a-f]{64}.json` only). Turn 14 still adds the area.

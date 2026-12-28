# Blocker ledgers in bounded segments

Stage (not landed): `~/.local/share/semio/blocker-segments-stage`. Tests: `blocker-segments-tests.sh` (not started).

**Do not land before a new native `repo` binary is ready** (see Mixed operation).

## Layout
`.🧬semio/🦑️repo/🚧️blockers/<origin>/<first sequence, 8 digits>.jsonl`, records unchanged (`semio.event/1`, same ids, sequences, checksums). A record that would push the newest segment over 65,536 bytes starts the next; a segment with a successor never changes. One lock per origin, `<origin>.jsonl.lock` (the file the old code locks, already ignored by git). An append reads only the newest segment.

## Choice: segments, not one file per event
Real ledgers, 27 December: 13,913 events, 44.5 MB, 20 origins, line mean 3.2 KB, median 3.0 KB, max 13.8 KB. Replayed per day (all origins):

| Variant | new paths, 27 Dec | new paths, peak 18 Dec | MB sent, 27 Dec | MB sent, peak | mean per report |
|---|---|---|---|---|---|
| file per event | 1160 | 4674 | 2.2 | 15 | 3 KB |
| 16 KB segments | 161 | 1108 | 10 | 42 | 9 KB |
| **64 KB segments** | **40** | **249** | **36** | **154** | **31 KB** |
| 256 KB segments | 15 | 67 | 114 | 582 | 99 KB |
| today (whole file) | 0 | 0 | about 1,600 (journal) | not measured | about 2.9 MB (journal) |

64 KB removes about 98 % of today's ledger bytes and creates 19 to 29 times fewer paths than one file per event. Paths are what the slow workers cannot keep up with. Readers parse the same bytes either way; one file per event would add 13,913 files to every full query. Measured once, TypeScript, full list: 1.14 s old, 1.26 s new.

## How existing entries move (one hand step at landing, on the hub)
For each of the 20 origins, on the **live** file at that moment (not on a copy):
`mkdir <origin> && mv <origin>.jsonl <origin>/00000001.jsonl`

That is 20 files added and 20 deleted, byte for byte identical, about 44.5 MB (the content is already in the blob store if unchanged; upload behaviour not verified). The history stays one closed segment per origin (over the bound, never written or resent again). Recutting it at 64 KB instead gives 712 files, more than one 256-file replica set, for no gain. The next report of an origin starts its second segment. `*.jsonl.lock` files stay. The stage holds no ledger, so its bases cannot go stale.

Counts at about the time of staging (events / bytes): m01 39/45101, m02 322/1011858, m03 518/1442660, m04 105/297936, m06 218/753095, m07 916/3085961, m08 253/775057, m10 943/4023208, m11 937/3505970, m12 1253/3907842, m13 620/2879317, m14 882/2646198, m15 622/1883520, m16 1120/4965292, m17 369/1853474, m18 1194/4061152, m20 799/3224054, m21 639/2308839, m22 209/511568, server 1955/1328233.

**Rows written between now and the landing** are in the live file and move with it. **Rows that another machine publishes after the move** come in as a change to a deleted path (what the replica does then is not verified) or as a reappearing `<origin>.jsonl`. The new code warns `unsegmented-ledger` for it. Hand step: the lines after the last sequence of `00000001.jsonl` go verbatim into `<origin>/<that sequence + 1>.jsonl`; sequences and checksums already fit, because nothing is appended beside a flat file.

## Mixed operation: not possible without a compatibility layer
- **Old code, flat files already gone** (installed native binary `~/.local/share/semio/repo/g/f13dd8e5…/repo`: `repo blocker`, MCP `blocker_report`, `repo://blockers`; and long-running TypeScript processes): it does not see the segment folders, lists 0 rows (checked with today's TypeScript; for Rust read from the source), and its next report creates `<origin>.jsonl` starting at sequence 1, reusing the id `<origin>-1`.
- **New code, a flat file present:** it does not read its lines; every listing warns `unsegmented-ledger` with the count, and the writer of that origin refuses to append. Nothing is dropped silently, but those rows are not ranked. Rows restarted at 1 cannot be moved as they are; report them again (or renumber by hand).
- **Old code, flat file still there:** it keeps appending at N+1; recovery is the verbatim move above.

The installed native binary reads and writes these files, so **this is where a new binary is needed**. Proposed order:
1. Build a native binary from live plus this stage; publish it, do not promote it yet.
2. Wait until the worker queues are small and the binary is on every machine.
3. Land the stage and the move as one set (22 code files + 40 ledger paths, under 256), and promote the binary at once.
4. For an hour, check `repo blocker list` for `unsegmented-ledger` and apply the hand steps.

There is still a window per machine between code, ledgers and binary; no order without a freeze removes it. In it, reports either fail loudly or land in a flat file that is warned about. Automatic watchdog reports that swallow a failed report would lose it; not checked.

## Also to know
- New warning `missing-segment`: the replica applies newest first, so a later segment can arrive before an earlier one. It resolves itself.
- `ready-true-cause-stage` changes the same `📣️blocker-report/🧪️tests/🟦️.test.ts` (here: one path, `g1-m02.jsonl` to `g1-m02/00000001.jsonl`). Whichever lands second must take the base again. The two cargo-probe and ready-true-cause test compositions also hold that file.
- `check-b7-2-rebased-stage` holds no blockers file.

## Verified
- Python: fold of today's ledgers (2,897 rows: 1249 open, 122 accepted, 288 deferred, 817 duplicate, 2 rejected, 419 resolved, 0 warnings) is identical for the landing layout, for the landing layout with the last 200 rows per origin appended under the bound, and for a full 64 KB recut.
- Python oracle of the module passes against the staged schema; the independent segment model equals the vectors.
- Outside the test harness (`repo <script>` on a scratch copy of the staged module): old and new TypeScript give the same full listing on the real ledgers; a new report gets the same id and state as with old code; the segment tests and the unit tests pass (native-binary cases skipped), the text tests pass, six processes appending at once lose and double nothing.

## Not verified
- **The Rust twin was never compiled or run** (events store, blockers store and replay, Rust tests).
- `repo stage test`, typecheck, the `📣️blocker-report` test.
- Replica behaviour for a change against a deleted ledger.
- The `.venv` Python on this machine lacks `mpmath`, so `requireTestToolV1("python")` refuses it (`repo dependencies sync --all`); the two vector tests were run with that interpreter named directly.

## Open decisions
1. Land only with the new binary (recommended), or accept the window now with the TypeScript entry only.
2. History as 20 closed segments (recommended) or recut (712 files).

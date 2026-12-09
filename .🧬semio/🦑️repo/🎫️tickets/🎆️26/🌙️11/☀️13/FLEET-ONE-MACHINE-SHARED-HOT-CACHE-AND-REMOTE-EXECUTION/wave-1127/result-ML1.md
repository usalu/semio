ready to land: /Users/ueli/semio-wave-sp/1207/ML1/a (ML1a, precheck OK, queued at line 4 after TP1c, TH2a, LR1q, no deps)

# ML1: the 16-21 GB `bun-eval` kills are the whole-graph read resuming a huge build journal

## Which workload
- Not a land batch and not a test: the detached graph-server refresh `repo show projects` (ancestors of the killed pid 45554 = runner 45503 / 45497 / init; read log `.cache/f/graph-server/read.log`; warden record `~/Library/Caches/semio/host-capacity/warden/cancelled/45554.34261010.json` names `loader.js <seal> show projects`). Grant 2282-4096 MB, killed at 21.5 GB (17:05:59, `swap-churn`, 1.4 GB/s swap).
- The per-process footprint traces `$TMPDIR/semio-footprint/<pid>.log` exist for the other kills too: 45554, 43921 (14:09), 92408 (14:26), 22508 (14:37), 48348 (14:47), 1630 (13:48), 39001 (00:07 today). Every one ends in the same step `graph.build.collect` right after `Verifying graph facts: N of N`; none got further. The land batches (B134904, B125132, B144935) died as collateral when the warden hit swap churn.
- Growth curve of 45554 (step `graph.build.collect`, 100 s): objects 4.6 M -> 79 M, strings 2.2 M -> 44 M, Objects 0.6 M -> 36 M, Arrays flat at ~1 M, heap 1.0 GB -> 13 GB managed, footprint 22.7 GB. The read is a loop: it is started, resumes the same journal, is killed, and starts again (6 kills in 3 h).

## Root cause
`graph.build.collect` is only the label of the last started profile phase: `createBuildJournalV1().resume` starts with `collect` and then reads the journal back. The store holds one resumable journal for the current build key, `.cache/b/g/m/generations/j/85c3d22d....json` (state `waves`, 1319 rows files, 1.07 GB brotli, 5645 owners). `resume` decodes every rows file and keeps the rows of each owner with `known.concat(entry.rows)`; `RowLogList.concat` keeps the later batches of an owner as plain row objects (`tails`), only the first batch goes to the disk row log. The journal holds 48.3 M row entries (measured), so the tails are tens of millions of `{kind,path,fact}` objects. The same pattern sat in `reconcileWaves` (rewrite loop). Also `resume` read and interned the whole journal before checking whether it would be used at all (membership mismatch discards it).

## Fix (stage ML1a, 4 files)
- `🗃️row-log/🟨️.mjs` (+ `.d.mts`): new `createOwnerListsV1(log)`: `add(name,rows)` writes a batch into the log and keeps only its ids, `lists()` answers one deduplicated list per owner in first-batch order (shared bitmap, 4 bytes per row).
- `🔖️journal/🟨️.mjs`: `resume` and the rewrite loop of `reconcileWaves` use it (no `concat` of row objects); `resume` decides on membership/names first and reads the rows files only when the journal is taken over.

## Proof
- Red (stage `1207/ML1/a0`, tests only, live code): new test in `🔖️journal-memory/🟦️.ts` fails: `rows held outside the log: expected 0, received 4`; with that assertion removed the growth assertion fails: 137 515 objects added by resuming 432 000 rows (32 %, bound 5 %).
- Green (stage `1207/ML1/a`): journal-memory 2 pass, row-log 9 pass, journal 9 pass (incl. the three resume tests of the real store world); the new test asserts `tails === 0`, exact row counts and first/last rows per owner, and heap-object growth < 5 % of the rows and < 4 % for 24 further owners. Independent oracle: the expected counts come from plain `node:zlib` brotli + per-line `JSON.parse` of the rows files, not from `decodeJournalRowsV1`.
- Real data: the new loading path over the real 1319-file journal (read-only, under `repo capacity run --memory=3584`): 48 282 943 entries, 17 627 lines, 5 894 owner lists, 86 250 distinct rows, 227 s, peak RSS 1 640 MB (old code: > 21 GB). Script: `/Users/ueli/semio-wave-sp/1207/ML1/work/real-resume.mjs`.
- Unrelated flake seen in the full generations suite under load: `the reference lease is exclusive ...` timed out at 30 s (not touched by this stage).

## After landing
The next graph refresh resumes the 1 GB journal in ~4 min with ~1.6 GB RSS instead of dying; it then finishes the 5286 remaining names or, if it still fails, keeps its progress. Open: the journal file itself is large because owners list the files of their whole closure (48 M entries, 86 k distinct): a wave journal that stores row ids against a shared row table would be ~100x smaller; not done here.

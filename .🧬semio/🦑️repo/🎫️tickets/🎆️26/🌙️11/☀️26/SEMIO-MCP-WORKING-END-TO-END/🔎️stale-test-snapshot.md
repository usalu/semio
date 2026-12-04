# 🔎️ Stale Test Snapshot

## Symptom

`repo test-file …/🏡️resident/🧪️tests/🧷️grant-floor/🟦️.ts` failed 3 of 6 tests on `/Users/ueli/.l/3f08/s/repo-3` while direct bun passed. The run's own footer said "The 1 files this command used are unchanged on the live tree: the result holds for it." The copy held the old `🐍️oracle.py`, `📋️cases.json` and `🧬️schema/🔣️.json`; `touch` changed nothing.

## Findings

- `repo-3` was not the stale layer. It was byte-identical to `main` (the persistent base, generation 284) for the three files; both held the 16:02 versions, live had 16:56. Slot reuse and lane refresh (`snapshotRefreshLaneV1`) worked as designed: a lane is the base at a generation.
- The base is advanced from the replica change journal (`snapshotAdvanceV1`). The journal is a shortcut, fully verified only every `incremental.fullVerifySeconds` (1800 s). Between verifications it cannot prove that nothing changed: a journal that lags or has not published an edit leaves the base stale. A listing of the live tree against the `main` manifest showed 70 live files differing from the base (edits not yet in the journal). `touch` could not help because nothing stat-compares those paths.
- The only guard against that is `extraPaths`, the files named on the command line. For `repo test-file` that is the test `🟦️.ts` alone, not what it reads: the oracle, cases, schema. Hence the receipt "via journal, copied 0, consistent".
- The post-run verdict was blind for the same reason. `snapshotUsedOfOperationV1` took the used set from `verdictReuseKeyV1`, which returns `ineligible` when the import closure exceeds 512 files (here it does), leaving only the test file. The verdict then judged 1 file and reported "unchanged".

## Root cause

The snapshot trusted the journal for every file the command did not name, and the "known used" set that should have named them depended on verdict-reuse eligibility, so for large closures it silently shrank to the test file. Non-TS files were not excluded from the closure; they were never verified individually.

## Fix

- `🧊️frozen/📋️used/🟦️.ts`: new `snapshotScopeOfOperationV1` returns the files (test, full unbounded import closure) and member directories (the parent of the first `🧪️tests` folder, where run-time data, oracles and schemas live) of `test-file`/`test`, independent of reuse-key eligibility. `snapshotUsedOfOperationV1` is that scope expanded, so the verdict judges the whole closure.
- `🚪️door/🟦️.ts`: the request names those files as `extraPaths` and the directories as `extraDirectories`.
- `⏩️advance/🟦️.ts` and `🟦️.ts`: `extraDirectory` (Cargo only) became `extraDirectories`; every closure file below such a directory, in the live tree and in the base, is stat-compared with the manifest and copied or removed whatever the journal says. No compat field remains.
- A lane acquired for a run therefore matches the live tree for the test's closure at capture time (fingerprint size, mtime, inode against the sealed manifest; digest recomputed from content hashes). Files outside the scope still follow the journal and the 30 minute full verification.

## Tests

- `⏩️advance/🧪️tests/🟦️.ts` plus the language-agnostic fixture `⏩️advance/🧪️tests/🔣️stale-inputs.json`: editing `.py`, `.json` and schema inputs, adding one and removing one with a silent journal leaves the base stale without scope, and `snapshotDoorRequestV1` scope makes a rerun see the new content; an unrelated file stays as the journal left it. Content is checked against independent SHA-256 of the live files.
- `🧊️frozen/🧪️tests/🟦️.ts`: used files stay complete, equal to an independent Python walk, when the member directory has more than 600 files.
- Repro: before the fix grant-floor failed 3 of 6 on the snapshot; after, `repo test-file` on it passes 6 of 6.

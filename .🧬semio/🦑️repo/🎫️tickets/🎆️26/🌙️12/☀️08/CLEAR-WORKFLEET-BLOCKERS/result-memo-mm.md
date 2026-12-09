# Result lane MM: digest memo read counts

Cause: the implementation regressed, the tests are not stale. Auto-commit 96fec9c850d (2026-12-07) removed the memo wiring from
`🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts` (the file in the worktree matched that older, memo-less copy, mtime Dec 6 10:45).
Removed: the `./🧠️memo/🟦️.ts` import, `CurrentPhysicalFilesV1(memo?)` and `.memo`, the memo hit and `remember` in `hashed`, the memo-aware
`recheck`, `commit(..., read=false)`, `subset` sharing the memo, and `memoizedPhysicalFilesV1`. `new CurrentPhysicalFilesV1(memo)` was therefore
ignored: the second owner re-read all 3 files (a) and recheck re-read the remembered file (b). The memo module itself (`🧠️memo/🟦️.ts`), its schema,
oracle (`🧪️tests/🐍️.py`) and fixture were unchanged since Nov 18 and are correct.

Fix: restored `current/🟦️.ts` from 3093924cda3 (the diff between that and HEAD was only the memo wiring, 26 lines). No test was changed.
No Rust memo exists (no `.rs` mentions `digests.json`/`racyMilliseconds`), so there is no twin to fix.

Tests (`bun test`): memo suite 5 tests plus `🧪️tests/🧊️sealed-subset` suite: 15 pass, 0 fail.

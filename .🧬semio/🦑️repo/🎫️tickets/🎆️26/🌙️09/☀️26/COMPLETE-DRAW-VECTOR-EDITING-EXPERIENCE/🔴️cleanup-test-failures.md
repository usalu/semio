# 🔴️ Red cleanup tests (24 Dec, wider run: 28 fail, 4 load errors)

None comes from today's changes (compared with a copy without them), except the two probe tests, broken by the morning's census change.

| tests | cause | kind | state |
|---|---|---|---|
| backing-probe (2) | census diagnostics not injected into the extracted source | stale test (mine) | **fixed** |
| funded completion, resume, finish (6) | code loads lazily (`loadFundedRetirementV1`), test ports lack it | stale test | **fixed** |
| funded settled (3) | refusal reworded by g1-m20; still refuses | stale test | **fixed** |
| `attached-inactive` (load error) | **g1-m17's put of 22 Dec 06:36 carried no base and dropped g1-m15/g1-m20's `nativeAttachedImageInactiveV1` and `recoverUnpublishedNativeAttachmentV1`** from `🧹️cleanup/🎛️command/🟦️.ts` (g1-m20's version: blob `582291a3…`; dropped version's common base `d8f123e4…`) | **real fault: lost code in deletion logic** | open, owners |
| intent (1, old file) | old pending-file name (fixed) and an old contract (`null`, throw without directory); the newer `📓️intent/🧪️tests/` covers the module | stale duplicate | open, propose removing |
| successful-mounted-child (1), wiring (1), continuation + `🟦️.test` (2 load errors) | name functions or an operation that no published version has (`captureFixedMountedSuccessfulChildV1`, `resumeFundedChildRetirement`, `classifyPersistentFundedRetirementContinuationV1`) | test without its code | open, authors g1-m04, g1-m18, g1-m12 |
| replay (1) | roster refused after g1-m20's rework of the module | not analysed | open, g1-m20 |
| bundle (1) | URL-relative import rule in the relocated bundle | not analysed | open, g1-m20 |
| `remount` (load error) | loads and passes alone; fails only in the combined run | test isolation | open |
| shard capacity, selection, commitment, refusal (4) | host floor is now up to 64 GiB, corpus and cases assume 32 GiB | stale corpus or regressed rule; not deletion | open |
| attach asif (2) | one reads a source text that moved, one expects another backing format | stale or host | open |
| lane peak, full lane (2) | not analysed | not deletion | open |

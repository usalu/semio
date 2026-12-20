# Readiness first-run amnesia after a boot restart

## Where the passed-stage record lives
`<worktree>/.cache/f/ready/state.json` (`Policy.directory` + `stateName`), written atomically (temp + rename) by `writeReadyLocalRecordV1`; `stages[name] = {digest, doneMs, generation?}`. Nothing in the boot entry (`🥾️entry/🟨️.mjs`) touches that folder (it only cleans `.cache/f/boot`, `tmp`, `runs`); the file is keyed by stage name, the digest is inside the row, so a boot version raise (55 to 56) does not relocate it. The boot program version is not an input of any stage digest. The state file is not wiped by the restart (attempt counters in `ready-timings.json` continue across it: g1-m10 35, g1-m17 63).

## Root cause: the loop deleted the rows itself
`first-run` is claimed when `stored.stages[stage]` is undefined. The supervisor removed rows of stages that had passed, and `readyRecentStaleV1` needed both `done[stage]` and a recent `doneMs`, so a removed row meant "never verified here": not first-ready, not kept ready, `ready:false`.
1. `readyBinaryStaleV1` (installed `repo` generation differs from the one recorded for `repo-mcp`, or none recorded): the row of `repo-mcp` was deleted. A boot reinstall or native takeover changes the installed generation, so every worker lost `repo-mcp` at once: "First run of stage repo-mcp" (g1-m02, g1-m10, g1-m15).
2. `readyProviderRerunV1` / `readyBootstrapRerunV1` (tools found a package missing / bootstrap-owned tool refused): the rows of `dependencies` / `native` were deleted. g1-m17 cycled tools (fail, provider-missing), dependencies "first run", repo-mcp, dependencies, tools again; each cycle was `ready:false`, including the 11:50 to 11:51 flip.
3. A changed digest was already refresh-capable, but only while the row existed.
Deliberately unchanged (a failing check, not amnesia): `tooling-compiler` drop of `dependencies` and `stale-launcher` drop of `native`; both set a failure code that blocks readiness.
Evidence: `ready-timings.json` of g1-m02/m10/m15/m17 (repo-mcp / dependencies re-run with a new digest after each tools failure, `attempts` continuing), `ready.json` reasons `first-run`, `ready-log-tools*.txt` (provider-missing `@semio-tech/print`). Not observed: the live `state.json` of a worker (not in the store).

## Fix (`🚦️ready/🟦️.ts`)
- `ReadyStageRecordV1` gains `invalidated?: true`; `readyDoneV1` (rows that count as passed) and `readyInvalidateV1` (mark, never delete).
- The generation check and the two rerun paths now invalidate: the row keeps `digest` and `doneMs`, `done` no longer holds it, the stage is stale with recent evidence, so `readyFirstV1`/`readyRefreshV1` keep the worker ready and the stage re-verifies as `refreshing` (reason `refreshing`/`inputs-changed`, never `first-run`).
- `readyRecentStaleV1` judges evidence by `doneMs` only (a stage without a row is still "never passed").
- `launchProof` and the completion applier treat an invalidated prerequisite as not completed; a finished run writes a fresh row without the flag.
- Only failing checks (failure code outside `refreshKeepingFailureCodes`, e.g. `tooling-compiler`, `stale-launcher`) or evidence older than 7 days end readiness.

## Test
New `🚦️ready/🧪️tests/🧠️amnesia/` (`🔣️.json` 7 vectors, `🐍️.py` independent oracle, `🟦️.ts` 5 tests): vectors vs TS vs Python for done set, surviving rows and refresh set; loop tests: intact record restart runs nothing and stays ready, new generation keeps ready with `repo-mcp` refreshing and no `first-run`, changed digest stays ready and refreshes.

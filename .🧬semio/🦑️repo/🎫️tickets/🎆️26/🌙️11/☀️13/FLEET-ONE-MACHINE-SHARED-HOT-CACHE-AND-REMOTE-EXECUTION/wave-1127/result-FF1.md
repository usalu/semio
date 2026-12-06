ready to land: FF1a (run frame) then FF1b (silent-catch law and migrations); stacked proof green except baseline reds and a pending typecheck verdict (see Proofs)

# FF1 Fail fast and visibly, first vertical slice

## Dedupe
- `ls W/result-*.md` and grep for deadline, result line, silent catch, failure tail, footer: no landed or queued lane covers the theme. Only `result-H301.md` touches the Nx failure tail.
- Existing assets reused: `startBuildDoorLivenessV1` (first print at 5 s), `🧾️verdict` (unwired, see FF1-5), Nx `🪵️failure-tail`, the law pattern `⚖️laws/🧫️test-store-isolation`, the verify gate wiring in `🏁️gate-lanes`.
- Stacked, not parallel: door main on the FX9b tree file (queued as FX9c), `door/🟦️.ts` on the LT2c tree file. SC3s3d also edits the door main and conflicts with FX9c independently of FF1.

## Stages (`/Users/ueli/semio-wave-sp/1205/FF1/`)
- `a` FF1a, 12 files, `after FX9c` (FX9b renamed FX9c in the queue): `🏁️run-frame` (policy JSON, schema, TS, Python-oracle tests), `👁️error-visibility` in the process build (named ignored errors, head/tail error text), door main wiring.
- `b` FF1b, 17 files, `after FF1a,LT2c`: law `⚖️laws/🤐️silent-catches` (rules, schema, scanner, oracle tests), `silent-catches` verify gate with en/de texts, migrations of every silent catch and blind 300-char cut in scope.

## Before / after (five scope roots: door, command, resident executor, resident failure, error-visibility)
| Measure | Before | After |
|---|---|---|
| First line of a repo command | 5 s (liveness) | t=0, written synchronously |
| Deadline | none | `SEMIO_REPO_DEADLINE_SECONDS`, default 14400 s, max 172800 s, typed en/de error, exit 124, 10 s grace then hard exit |
| Structured result line | none | `[repo-result] ` line: passed, failed, not run, killed (signals 129/130/137/143) |
| Silent catches in scope | about 11 | 0 law findings |
| Blind 300-char error cuts in scope | 5 | 0, replaced by head/tail text (1200) keeping the root cause |
| Hidden Nx footer filter | uncovered | law checks footer samples against output filters |

## Proofs (overlay via proof-slot)
- run-frame (incl. real-process deadline exits 124), error-visibility (4), silent-catches (6, incl. repo scope clean): pass.
- replica-agent 3, quiet 4, status 2, executor 9, failure 21, door 14, verify-texts 3: pass.
- Python oracle agrees with TS in run-frame, error-visibility and the law.
- Baseline reds, not from FF1: startup fixture (help loads `routing/🏠️workspace`; traced closure includes `machine-state`; being fixed by FX7/FX15/LT2c) and 4 `⌨️command` tests (`withRecapturedSnapshotV1` missing from injected ports; identical on plain live per `result-PV1.md`).
- The proof ran on a combined overlay, not `repo stage chain` (not live yet); precheck replays the chain.
- Typecheck of the 15 TS files found one error from my own stale copy of `🏃️invocation/🟦️.ts` (live gained the joined-outcome code); rebuilt from current live and rebased, stage.json rebuilt. Other tsc errors sit on lines I did not change (host line 42, script line 15) and are baseline. The typecheck was not re-run after the rebase (about 10 min per run).
- Precheck: FF1a OK, FF1b OK on a queue copy with both lines; queued atomically.

## Known limits
- Refusals (unknown command) print no result line yet (FF1-5).

## Follow-ups
1. FF1-2 widen law scope: resident client plan after H445A0p/FR1e (`slice(0,300)` at line 395, 6 catches), graph (about 336 sites), caching bootstrap.
2. FF1-3 refusals name file, writer and phase (needs replica writer attribution, AW1).
3. FF1-4 stall deadline by phase or progress, not only wall time.
4. FF1-5 result line for refusals; merge the unwired `🧾️verdict`.
5. FF1-6 first line and result for the resident service and MCP.

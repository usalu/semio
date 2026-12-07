ready to land: SK1a (/Users/ueli/semio-wave-sp/1206/SK1/a, 20 files, after FV1a2,FV2a3,FV2b3) and SK1b (/Users/ueli/semio-wave-sp/1206/SK1/b, 7 files, after SK1a); proven on a private overlay (live clone + FV1a2 + FV2a3 + FV2b3 + SK1a + SK1b), not on `repo stage chain`; precheck OK for SK1a and SK1b (queued at the end of queue.txt, FV1a2/FV2a3/FV2b3 OK). Follow-up stages (coordinator 12/06): SK1c (/Users/ueli/semio-wave-sp/1206/SK1/c, 19 files, after SK1b) and SK1d (/Users/ueli/semio-wave-sp/1206/SK1/d, 6 files, after SK1a); see the last sections.

# SK1 (12/06): one total action status, skipped is never passed

## Dedupe (first section)
- FV1a2, FV2a3, FV2b3 are still queued (queue.txt), none landed (not in landings.md, no START in train.log). They cover only part of the path: a remote row that is skipped or unproven fails the run (FV1a2), a local skip for an unmet need is `incomplete` (FV2a3), one status line per remote file (FV2b3).
- They do not cover: a local row skipped because its route does not run on this host (`run/🟦️.ts:183`, non-remote-only) plus passed rows still aggregates `passed`; an all-skipped run; a Cargo or case row that passed having executed no case locally; an empty run (`testFileResultV1([])`, exit 0); the verdict (`buildVerdictV1` = failed or passed); the landing gate (a non-passed document whose rows explain nothing was green). Also `incomplete` was a sixth status outside any closed model.
- This is the "skipped remote targets were aggregated as passed" row of worker feedback wave 14 (GIS lost about 1 h per Rust target): FQ1 closed the remote-answered path through the FV stages; the audit A42 found the local path still open. SK1 closes the whole aggregate.

## The model (schema first)
`⚖️action-status` (new member of `🏗️build`): `🧬️schema/🔣️.json` (Status enum `passed|failed|skipped|not-run|killed`, Part, Vectors), `🟦️.ts` (`actionStatusV1`, `actionPartStatusV1`, `actionExitCodeV1`).
- Worst part decides: failed > killed > not-run > skipped > passed. A part that passed having executed 0 cases is skipped. No parts is not-run. Exit code: passed 0, failed 1, everything else 3 (proved nothing, retry later).
- Texts: no new catalogue; the names live where they are shown (test-file totals, verdict status), en/de.

## Wired call sites
- test-file: `TestFileResultV1.status` is now the action status (the sixth value `incomplete` is gone: a capacity wait is `not-run`, an unmet-need or route-not-runnable skip is `skipped`); `testFileRowPartV1` keeps FV's rule (a remote unproven row fails) and adds the local zero-case rule for cargo and case rows; `repo test-file` exit code via `actionExitCodeV1`; totals line has one key per status (`totals.skipped|not-run|killed`, en/de); result schema enum.
- verdict: `VerdictStatusV1 = ActionStatusV1 | cancelled | refused`; a verdict derived from its rows is passed only when every row passed; schema enum and en/de status names.
- landing gate: `landTestRowsV1` turns a non-passed document that its rows do not explain (all-skipped, zero-case, empty) into one typed failure `status <x>`, never a pass; unverified and capacity rows stay as they were.

## Tests (TDD)
- `⚖️action-status/🧪️tests`: 11 JSON vectors, Ajv schema check against the code's enum, independent Python oracle with 500 seeded actions.
- `remote-truth/🧪️tests/📊️aggregate` (FV2a3's): vectors renamed and 4 added (all-skipped, local cargo zero cases, skipped beside a pass, plain pass counting nothing), the Python oracle rewritten for the new model, 400 seeded runs.
- `running-budget` vectors and oracle: `skipped-for-this-host-passes` became `…-is-skipped-never-passed`; all-skipped and no-files vectors added. Fleet route case, FV2a3 remote and overlay-policy tests, land gate-queue and capacity-not-run stubs updated to the new names.
- New: `🚉️land/🧪️tests/🚥️action-status` (gate), a verdict test for derived statuses (en and de rendering).

## Proof (overlay `/Users/ueli/semio-wave-sp/1206/SK1/o`: APFS clone of live `🧰️framework` + the three FV stages + SK1a + SK1b; nice 15 via proof-slot SK1; direct bun)
| Run | Result |
| --- | --- |
| action-status, aggregate, remote-truth, verdict, land action-status tests | 20 pass, 0 fail |
| running-budget, remote, overlay-policy, fleet route, land capacity-not-run (one slow-load flake, then pass) | all pass except 3 environmental: "cargo waits for the scheduler" (budgetMs 14400000 vs 36000000; the overlay carries FV2b3's older `run/🟦️.ts`, passes on live), "real scheduler holds Cargo" and "real suite child receives preparation time" (both fail the same on live without my change: need artifact dir and scheduler) |
| before (live) | `testFileResultV1([skipped,passed])`, `[skipped,skipped]` and `[]` all `passed`, exit 0 |
| after | `skipped`, `skipped`, `not-run`, exit 3 |
Not run: tsc over the stage files, `repo stage chain`, `repo land check` (load).

## SK1c (after SK1b): killed, remote-operation, nothing-to-run, callers
- **Killed is typed.** `actionKillOfFailureV1` reads the signal of a failure (`signal`, `status.signal`, or the `signal SIGTERM|SIGKILL` an owned command failure prints) and the bracketed origin it already names (`ended by this process: its signal was aborted (<reason>)`, or `sent from outside this process`). The test-file row gets `kill:{signal,by}` (row schema, en/de line `KILLED (not passed)`), the row part is `killed`, so the run status is `killed` (exit 3) unless a file failed. The land gate names it (`killed by SIGKILL [ended by this process…]`).
- **Kill record (wave 15, "one lost rebuild could not be explained").** The ready stage runner and owned executions already wrote `kills.log` through `ownedKillRecorderV1`; the job runner did not. `killJobTreeV1` (memory breach and caller cancel in `runLimitedJobV1`) now writes the record first (victim pid, signal, killing process, job label, reason with limit and peak, English and German) to stderr and to the ledger `SEMIO_KILL_LEDGER` names, and a writer that throws never stops the signal. Not yet wired (follow-up 1): the sidecar read/graph runners, the rust-change gate stop, the watchdog port `ports.kill`.
- **remote-operation.** `remoteTruthStatusV1` maps the kinds of a remote result onto the action status (verified only passes; skipped, unverified, zero-case and missing are skipped; not-run; failed). `repo fleet run test-file` exits 0 passed, 1 failed (or receipt not verified), 3 for skipped and not-run, with the typed line FV2a3 prints.
- **Nothing to run.** `repo test-file --affected` with no affected test answers `{status:"not-run", nothing:"affected"}`, prints `NOTHING TO RUN` (de `NICHTS ZU TUN`) and exits 0: nothing could fail, and no reader mistakes it for a pass. `nothing` is a closed enum in the result schema; `actionExitCodeV1(status, nothing)` is the one place that decides it. An explicit file list never gets `nothing`.
- **Caller audit of `repo test-file` exit codes** (0 passed, 1 failed, 2 refused, 3 proved nothing, 130 cancelled):
| Caller | Reads | Decision |
| --- | --- | --- |
| land gate `landTestFilesV1` and `repo stage test` (`🚉️land/🔬️gates`) | code and JSON rows | 3 is never red by itself; rows decide; a non-passed document its rows do not explain is a failure (SK1b); `nothing` is exempt and a killed row is named (SK1c) |
| suite remote (`🌐️remote/🗂️suite`), fleet receipt (`🧾️fleet`) | `result.status==="passed"` | strict already: skipped, not-run, killed never count as a pass; the file runs locally or the receipt is refused |
| `repo fleet run test-file` / remote-operation CLI | remote truth | mapped onto the action status (above) |
| journeys (`os/…/🧭️journeys`) | JSON from stdout, also on non-zero (`catch` takes `error.stdout`) | no change: reads per-file statuses, which keep their four values; exit 3 does not lose the verdict |
| play matrix (`semio-tech/🎡️play/…/🧪️e2e`) | `runOwnedCommand` throws on non-zero | deliberate: a matrix with skipped or unrun rows must fail loudly, now with a typed non-zero instead of a silent pass |
| nx/`📋️project.json` targets `test-file` and `fleet run --on` | exit code | pass-through; 3 fails the target, which is right for skipped; `--affected` has no target |
| MCP build runner (`🔌️mcp/🔨️build-runner`) | `ok = exit 0` | exit 3 shows as FAILED with `exitCode` 3 and the JSON in `data` (status skipped, not-run or killed); the nothing answer is OK with `data.nothing` |
| `proof-slot.sh`, `T/🧰️scripts/H403` train scripts | rc of `repo test-file --remote-only` (proof-slot) and of `repo land` (train) | proof-slot returns the rc verbatim (only 99 means its own fleet fallback); the train never calls `test-file`, it reads `repo land` (exit 3 there is already "retry later") |
| CI workflows | none in the repository call `repo test-file` | no change |

## SK1d (after SK1a): suites of the sweep
- `ciOutcomeStatusV1`: timeout, failed, skipped (declared for other hosts), and an exit 0 that counted no `pass` and no `fail` is `skipped` with `zeroCount:true`, never `passed`; the enforced sweep names it `no-tests` (schema enum, text en/de). Counting now reads bun, Cargo (`test result: ok. N passed; N failed; N ignored;`, summed per binary) and Vitest (`Tests  N failed | N passed | N skipped`) lines.
- Risk (follow-up 3): a suite whose runner prints none of these three formats (Go, Python, a custom script) is now `skipped` with `zeroCount`, which an enforced sweep reports as `no-tests`; the report names the suite, so it is fixed by teaching the counter its format, never by relaxing the rule.

## Follow-ups
1. Kill record for the remaining senders: sidecar graph read and runner (`🛰️sidecar/🕸️graph`), rust-change gate stop, watchdog `ports.kill`, read-oracle (`📥️inputs`), incremental benches. Each needs `ownedKillRecorderV1` with its reason. (The warden, lease yield, proof-slot and land driver are done in SK1e.)
3. MCP: expose `status` of the data document in the tool's text header (`OK|FAILED` hides skipped versus failed); Rust change in `🔌️mcp/🔨️build-runner`.

## SK1c/SK1d proof (overlay + SK1c + SK1d; `bun test --config=<empty>` because the runtime-pin guard re-execs into a pruned boot copy `boot-LP1`; nice 15 via proof-slot SK1)
| Run | Result |
| --- | --- |
| action-status (incl. `☠️kill` vectors + Python oracle), remote-truth (`🚥️status`, `📊️aggregate`), job-limits (`☠️kill-record`), land `🚥️action-status`, verdict, ci-report `🚥️zero-count` (vectors + oracle) | 29 pass, 0 fail in the combined run; the 2 failures there were (a) the remote-operation CLI test, whose two rows "zero executed cases" and "cargo without an executed case count" now rightly exit 3 (skipped) instead of 1: expectations changed in the SK1c copy of FV2a3's test (now 20 files), re-run 4 pass; (b) `refusal-details.test.ts` (worker selection, `no-idle-machine`), a file SK1 does not touch |
| ci-report zero-count, action kill | 7 pass |
| precheck | SK1a, SK1b, SK1c, SK1d OK |
Fixed on the way: `totals.nothing` rendered with count placeholders it does not declare; the zero-count test import depth.

## SK1e (after CM4a, SK1c): one kill record for every sender
- **Reuses CM4a's record, no fork.** The reclaim record (`version, atMs, sender, target{kind,id,pid}, reason, action, signal, detail`) is extended in its own schema: `TargetKind` (the three kinds plus `process`), `KillReason` (`warden-stop`, `lease-yield`, `fleet-deadline`, `land-interrupt`) and en/de `killed` and `killReasons` texts. `Kind` and `Reason` stay as CM4a's tests pin them; `Record` accepts either reason. TS: `recordKillV1` (never throws, writes before the signal, ignores `SIGSTOP`, `SIGCONT` and `0`) and `killRecordDirectoryV1` (`SEMIO_KILL_RECORD_DIR`, else the directory of `SEMIO_KILL_LEDGER`, else a `semio-kills` temp dir) in `reclaim/📓️record`.
- **Senders wired.** Warden (`🛡️warden/🔁️loop` signal port: `host-warden`, `warden-stop`), lease reclaim (`🤝️yield` real ports: `lease-yield`), proof-slot (`proof-slot.sh`: fleet deadline kill, `fleet-deadline`, record in the slot directory), land driver (`land1b.sh`, `land-batch2.sh` interrupt: `land-driver`, `land-interrupt`, record in the train log directory). The two shell senders call `reclaim/📓️record/🐍️.py`, which validates the reason against the same schema file and writes the same line.
- **Tests.** `reclaim/🧪️tests/☠️kill-record`: 7 vectors (4 senders, 3 non-stop signals), an independent Python oracle for the line and the en/de words, Ajv on the schema, unknown reason refused, unwritable directory never throws, and the shell writer must write the same line as TS. CM4a's own reclaim tests still pass (20 pass over the three files).
- Not wired: the job runner keeps its `kills.log` ledger (SK1c); the senders in follow-up 1.

## SK1f (after SK1d): Go, pytest and unittest counts
`addCiCountsV1` reads Go (`--- PASS|FAIL|SKIP:` at line start, and one `ok`/`FAIL` package line when the run is not `-v`; `[no tests to run]` counts nothing), pytest (`N passed, N failed, N skipped in T s`, also quiet) and unittest (`Ran N tests`, then `OK (skipped=K)`). 10 vectors added to the zero-count file with the Python model extended and the seeded lines widened; ci-report suite tests 16 pass, 0 fail. The same stage fixes `a plan names the table…` (red on live too: the platform-tagged suite now falls into the third shard, the test only read two).

## `refusal-details.test.ts` on live
Green on live (1 pass, both before and after a peer rewrote the file at 04:24). It only failed in my overlay because the overlay laid stale FV stage trees over the newer live code; with SK1 changes removed it failed the same, so it is not red on live and not SK1's. No fix needed.

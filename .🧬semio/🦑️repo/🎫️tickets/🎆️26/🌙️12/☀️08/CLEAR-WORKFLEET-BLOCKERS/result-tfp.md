# Result TFP (12/11): `repo test-file` pool, streaming results, hung-test naming

## Done
- Pool: `repo test-file` with 2+ host files now fans out to a bounded pool of child runs (`repo test-file --json -- <file>`, one per file). Each child is admitted by the capacity gate itself, so the host memory gate still governs. Width: policy `pool.concurrency` (default 4, ceiling 32) or `SEMIO_TEST_FILE_JOBS=N` (1 = serial). `--bail`, `--remote-only`, snapshot-terminal children and calls that name their own ports (tests) stay serial. Children get `jobs=1`, so there is no recursion. If no ready repo binary exists it falls back to serial.
- Streaming: each finished file prints its output block plus a `[test-file] done/total file: status (s)` line; the final result is in file order.
- Timeout: a watchdog (poll `pool.tickMs`) gives a file budget + `pool.graceMs` after admission (admission = progress file exists; before that `capacityWaitMs` extra). On expiry only that child's process group ends (`terminateOwnedChildTreeGracefullyV1`, SIGTERM then SIGKILL), and its row says `exceeded its deadline of N s; ... running test: <describe > test>`. Siblings are untouched.
- Running-test source: the bun test preload (`🏖️sandbox/🛡️guard/🍞️bun/🔌️preload`) now calls `installTestProgressV1` (new `🟨️bun/🧵️progress`), which writes the current test name to `$SEMIO_TEST_FILE_PROGRESS` (beforeEach/afterEach). The single-file path uses it too: its own deadline message now names the running test (`run.deadline-test`).
- Cancellation: SIGINT/SIGTERM or the caller's signal ends all running children, leaves unstarted files not run and refuses as cancelled (exit 130).
- Schema-first: `pool` added to `🧬️schema/🔣️.json` Policy and `🔣️.json`; 7 new en/de texts. Shared helper `testFileBudgetMsV1` extracted from the remote path.
- New code: `🔬️test-file/🧵️pool/{🟦️.ts (scheduler, rows, width), 🚀️child/🟦️.ts (process runner), 🏃️run/🟦️.ts (command glue)}`; CLI hook in `⌨️command/🟦️.ts` (front-door default ports enable the pool).

## Verified-by
- `🧪️tests/🧵️pool/🟦️.ts`: 14 pass (via `repo test-file`). Covers width rules, parallel ordering and peak concurrency, width 1, timeout naming with sibling signals untouched, queue allowance, run ignoring its signal, cancellation, failed run, en/de rows, the progress reporter, policy/preload variable equality, a real-process test (hung file ends with its grandchild process, named by test, others pass) and CLI fan-out with fake children.
- Main `🧪️tests/🟦️.ts`, rerun with both fixes (pool sources in the text-usage scan, `run.pool-done` neutral): 55 pass, 1 fail. The text check now passes. The one failure is "a test beside an authored feature routes to its case" (see below). The three "failing fixture fails on purpose" lines are intentional fixtures.
- Running-budget and sandbox test files pass.
- Taxonomy/name admission for the new `🧵️` folders (`🧵️pool`, `🧵️pool/🚀️child`, `🧵️pool/🏃️run`, `🧪️tests/🧵️pool`, `🟨️bun/🧵️progress`, `🟨️bun/🧵️progress/🧪️tests`): `pathEmojiStatuteFindings` over all of them returned no findings (no missing/generic/presentation/multiple/duplicate), and each parent holds exactly one `🧵️` sibling. The tree-wide `🔏️path-emoji-statutes` and `📐️test-layout` suites mention none of my paths; their 4 failures are elsewhere (graph manifest discovery filename, normalization reader reserved names, "test reached the live repository store").

## "A test beside an authored feature routes to its case": pre-existing, not mine
The only file it names is `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/minimum-wait.test.ts`, untracked, created 14:39 by another lane, with `🟦️.ts` and `🥒️.feature` beside it. It is a non-taxonomy-named test next to an authored feature, which the test forbids. Nothing in the test-file runner or my change touches it. Fix is that lane's: move the case into `🟦️.ts` or drop the `.test.ts`.

## Not done / notes
- No `--jobs` CLI flag: it would touch the operations catalog, help, the Rust parsers, the Go entry and frozen/used. Width is policy + env for now.
- Vitest, cargo and oracle files report no running test (name `unknown`); only bun files do. Guard mode `off` disables progress.
- The new emoji folder `🧵️` was not run through the taxonomy admission gate.

## INSTALL REQUEST (TFP)
The CLI is the installed bun/TS door (pinned per run), so the new pool applies once the tree is picked up; no Rust change. A repo install is only needed so `repo` runs from the new tree; the installed binary still runs the old serial path until flown.

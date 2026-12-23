# ⏱️ Where a landing spends its time (hub, 2026-12-23)

Source: the `land-*.log` files of this ticket, total = last write of the log − start of the run. Seconds.

| landing | total | overlay | type check | suite-law | tests | rest |
| --- | --- | --- | --- | --- | --- | --- |
| landfix | 635 | 168 | 123 | 161 | 126 | 57 |
| overlaypin | 1357 | 239 | 144 | 238 | 132 | 604 |
| sidecar-lease | 886 | 147 | 157 | 179 | 367 | 36 |
| hublink | 1221 | 186 | 29 | 573 | 361 | 72 |
| heldproof | 764 | 163 | 168 | 193 | 195 | 45 |
| missingtool | 744 | 176 | 190 | 154 | 154 | 70 |
| compress (+ rust 418) | 1397 | 174 | 205 | 216 | 176 | 208 |
| lockdependents | 708 | 184 | 155 | 177 | 147 | 45 |
| journalport | 966 | 323 | 112 | 154 | 21 | 356 |
| plainaction | 474 | 172 | 72 | 155 | 37 | 38 |

`rest`: re-checks after live files changed, capacity queue, lock and apply. Waiting for workers is at most 60 s per landing (19 to 55 s seen); no calm wait appeared in these logs.

## 🔧 Proposed order, by effect

| # | change | effect | gate weakened | state |
| --- | --- | --- | --- | --- |
| 1 | change journal answers again | −140 to −300 s per landing and per re-check | no | done: journal process restarted; self-heal staged |
| 2 | quick check of staged files before the queue | saves a whole failed landing (5 to 50 min) | no, it is an extra gate | prototype in `offload-saturation-quick-check.ts` |
| 3 | suite-law keyed by its inputs, only affected suites | −150 to −300 s | no, if the key covers every input | open |
| 4 | type check, suite-law and tests side by side | total = longest gate instead of the sum, about −200 to −300 s; needs 8 to 10 GB | no | open |
| 5 | no wait for workers that cannot qualify | −20 to −60 s | no | open |
| 6 | warm incremental type check state per overlay slot | part of 70 to 200 s | no | open |

## 🕳️ Item 1: the journal

All 21 overlay builds of today said `the overlay has no valid sync record` and walked the whole tree. The journal service (pid 41800, alive since 22 Dec 23:50) had appended nothing since 03:51: its watcher was deaf, every `cursor()` ended in `fence-timeout` after 15 s, so no sync record was written. After a restart `cursor()` answers in 95 ms. The next landing walks once and writes the record; the saving shows from the one after. Not yet observed in a landing.

Stage `~/.local/share/semio/journal-deaf-watcher-stage`: the service writes a probe file every 60 s and stops after two unanswered probes. Journal tests 12 of 12.

## ⚡️ Item 2: quick check

`bun offload-saturation-quick-check.ts <stage>`: no overlay; a compiler host reads staged files over the live tree; only the staged files are checked; errors that live has too are hidden. Importers are not checked (the gate does that).

| stage | time | memory | errors |
| --- | --- | --- | --- |
| plain-action-serving (as refused) | 17 s | 2.6 GB | 1: line 34, the error that refused the landing |
| plain-action-serving (fixed copy) | 18 s | 2.4 GB | 0 |
| implementation-digest-1 | 19 s | 2.7 GB | 0 |
| scheduler-failure-causes | 4 s | 0.7 GB | 0 |
| journal-deaf-watcher | 3 s | 0.5 GB | 0 |

`repo stage typecheck` on the same refused stage: 640 s (550 s cold overlay), 4 GB. It also listed two errors at lines 112 and 117 of the test file, which live has too.

Above 2 GB when a staged file reaches the large program (about 4700 files). The verdict and the hash of the stage go to `~/.local/share/semio/quick-check/<stage>.json`, for the land queue to require. Not yet done: a `repo stage typecheck --quick` command with its test, and the queue rule.

## 🧹️ Added: leftover stage overlays

Each stage folder gets one overlay `~/.l/<checkout>/st-<lane>-<hash>`. The hash is of the folder path, so the same stage reuses it, and every new folder pays a cold build (550 s measured) and leaves it behind: 41 `st-agent-*` on the hub, `du` 7.9 GiB for one of them (copy-on-write clones, so less is really used). `🚉️land/🎭️stage-run/🧹️retention` already decides what holds an overlay (the writer lock); nothing removes an overlay because its stage landed.

| step | what |
| --- | --- |
| 1 | `repo land` removes the overlay of the stage it landed, when its writer lock is free |
| 2 | every `repo stage` run removes unlocked stage overlays not used for some hours |
| 3 | a small pool of warm stage slots (like `warm-0…3`) instead of one overlay per folder, so a new stage starts warm |

Step 3 also removes the 550 s cold build. Do it with item 6 (warm type check state per slot). Open; a retention change by another agent was landing at 17:40 and comes first.

## ⚡️ Item 2 update: now a command

Stage `~/.local/share/semio/stage-quickcheck-stage`: `repo stage quickcheck <stage>` (verdict says "own files only"). About 16 s and 2.8 GB with the large program. Tests: 6 fixture cases agreeing with `tsc`, 3 command verdicts in both languages, stage-run tests (20 of 20). Operations tests: 26 pass, 6 fail that also fail without the change. The land queue runs it before taking a stage; exit code 1 refuses.

## 👁️ Watchers on the hub after the fseventsd restart (03:56)

Only the build change journal was deaf. The replica daemon (since 22 Dec) reports its source `native`, has a canary that resubscribes a dead watcher, and delivered two probes to g1-m16 (30 to 80 s, hub load). The git file monitor started at 04:00. The scheduler and agent sidecars reacted to code edits after 03:56.

## 🎲️ Repeated landings (23 Dec evening)

Cause of the refusing remote-execution test: `GetActionResult` read the store directly while the result write was still in flight. Fixed in `actioncache-read-stage` (the new test holds the write open: red without the fix, 18 of 18 with it).

| stage | what | checked |
| --- | --- | --- |
| `actioncache-read-stage` | `GetActionResult` reads through the scheduler | 18/18, own files type check |
| `flaky-rerun-stage` | a red file that is green on live runs alone up to 2 more times; green then: flaky, reported, recorded under `flaky` in `live-reds.json` | 81/82 in one run, the one timeout green on its rerun at load 47; own files type check |
| `kept-verdicts-stage` | green test files are kept by their inputs (suite-law files also by the tree the laws read), 24 h | 107/109, the 2 reds are also red without it; type check together with flaky-rerun: 0 errors |

Order of landing: as listed. Not covered: the type check and Rust gates are not kept (Rust has its unit cache). A kept verdict rests on the verdict-reuse key (file, import closure, member folder, toolchain), as the live baseline does: a test that reads a file outside these would be skipped wrongly. Then: gates side by side.

## 🚫️ Kept verdicts withdrawn

Condition: keep a verdict only where the inputs of the test are completely known. No test file qualifies today, so `kept-verdicts-stage` is withdrawn (renamed to `kept-verdicts-WITHDRAWN-do-not-land`).

| tried | result |
| --- | --- |
| suites table | has no hermetic marking for test files (the hermetic classes select build targets) |
| seatbelt, `allow file-read-data (with report)` | logs reads, listings and child processes, but drops lines: 2330 and 917 of 3000 files |
| seatbelt, `deny file-read*` and the log | in 3 of 3 runs bun was refused a listing and a read and the log held neither; `existsSync` was not refused at all |

Open ways: record on Linux (strace sees opens, stats and listings; `📥️inputs/🔭️read-oracle/🐧️linux` exists), or a declared hermetic list per test file that someone owns.

Found on the way: `detectVerdictToolchainV1` hashes the runtime, its version and `bun.lock` only. The `bunfig.toml` preloads are not in the verdict-reuse key, which the live baseline uses, so it keeps a live verdict after a preload changed.

## ⚙️ Setup files in the verdict key, and gates side by side

`verdict-setup-stage`: the key gains `setup` (root `bunfig.toml` and `.env` files, the bunfig preloads with their imports, every `tsconfig.json` with `extends` and `package.json` above the sources). Before, it held only the runtime, its version and `bun.lock` of these. Python oracle agrees; 8 of 9 tests, the ninth is red on live too. A key of the standing test now holds 270 setup files and takes about 0.7 to 1.2 s; the same test files stay ineligible as before. Not covered: `.env` files bun does not load, user-level `~/.bunfig.toml`, environment variables.

`gates-side-by-side-stage` (after `flaky-rerun-stage`): type check, Rust, suite-law and tests start together; rows keep their order; a fail-fast batch run stays sequential; red files are still judged one gate at a time. 100 of 102 land tests, the 2 reds are red without it. Fleet requests already overlapped before, so the gain is in the local parts. From the measured landings (suite-law 197 s, tests 88 s, typecheck 86 s) the gates would take about the longest one instead of the sum; not yet measured on a real landing.

## Gates side by side: memory admission per gate

Replaces the all-or-nothing 16384 MB rule, which would never have applied on the hub (about 12 GB available). `gates.sideBySide` declares a reserve (4096 MB) and a need per gate: type check 10240, Rust 8192, suite-law 2048, tests 2048. A gate starts when none runs, or when its need fits both the memory available at the first start (less the reserve, beside the running gates' needs) and the memory available now; else it waits for a running gate and says so. With nothing running a gate always starts, so memory never stops a landing. At 12 GB: type check alone, then suite-law and tests together (about 150 to 360 s saved per landing, by the table above); three or four together from about 20 GB. All started gates are awaited, also on a fault or a cancel.

Open finding, not changed here: the full type check books **4096 MB** (default 2048 MB scaled by ratio, capped at 200 %) while its 16 recorded peaks are 4877 to 9784 MB (median 6768). Sizing it by measured peak would book about 12 GB and serialize more type checks on the hub. The per-gate need covers the side-by-side case only.

Failure handling: a throwing gate is a failed row, the others finish (`Promise.allSettled`), every gate keeps its own row; a cancelled run returns only after all started gates ended.

Land tests on the stacked stages: 103 pass, 2 fail (the two JSON tests that are red on live, fixed in `known-reds-stage`).

## Verdict key: personal bunfig

`~/.bunfig.toml` (or `$XDG_CONFIG_HOME/.bunfig.toml`) is in the key as digest, or zeros when absent (absent on the hub today).

## Reds on live, cause and fix (`known-reds-stage`)

| Test | Cause |
| --- | --- |
| land: exact JSON files against the Python oracle; deleted reached JSON file | missing JSON files got their own function and message (`landMissingJsonFilesV1`, `dangling.json-file`); tests not updated |
| operations: catalogue schema, flags both directions, usage of every command | `run-record` added without schema enum and `--json` flag (Rust control plane work) |
| operations: subcommand options, help snapshot | `cache gc --within` and `capacity status --charges` added without operation flag / fixture row |
| verdict reuse: key test | refusals became catalogue keys; assert still expected bilingual message text (fixed in `verdict-setup-stage`) |

`real CLI prints the own help` fails only in the scratch mirror and passes on live.

## Reds on live, second round (`fleet-status-reds-stage`)

All are stale tests or oracle faults; no product code changes. Owner is the area of the change that made them stale.

| Test (file) | Cause | Area |
| --- | --- | --- |
| golden corpus and Python oracle (fleet-status) | the oracle reused the name `shown` for lease queues and the crash-loop refusal | fleet-status oracle |
| retired cache refusal; every finding text produced (fleet-status) | the seeded generator never gave a worker a tree verdict | fleet-status oracle |
| heal audit tail (fleet-status) | the read window grew to 1 MiB past the fixed filler | heal audit |
| replica backlog (fleet-status) | origins with a stale attestation have no backlog now; the test wrote `wallMs: 1` | shared worktree backlog |
| command summary (fleet-status) | the host summary line follows the `--detail` hint | fleet hosts |
| plain-file readers (fleet-status, on a worker only) | the test hard-coded the cache partition path | test sandbox |
| named Windows action; named dashboard argv (target-platform) | named targets ask `namedSetup`, the fake replica only had `peers` | remote operation |
| nonresponsive scheduler (target-platform) | the status bound grows with load, the test expected 4.5 s | remote operation |

## Narrow re-check (`narrow-recheck-stage`)

Scoped re-checks existed; three gaps made them either too broad or too narrow.

| Gate | Before | Now |
|---|---|---|
| rust | any live change repeats it | a change below the folders and mounted roots of the touched crates, their dependents and what those need, or in a workspace file |
| tests | import closure of the declared tests only; a fixture change repeats nothing; tests picked by import impact are never repeated | closure plus the data of the test folder and member; impact-picked tests recorded too |
| suite-law | import closure only | closure plus suite tables, project files and any test source (what the laws scan) |
| typecheck, lock-sync | import closure, lock files | unchanged |

New files and edits are told by the change journal, not by hashing trees. Without a journal the rust gate depends on every recorded file, as before.

Unlisted means repeat. Rust: `include_str!`, `include_bytes!`, `include!` and `#[path]` with literal paths (also `concat!` with `CARGO_MANIFEST_DIR`) are inputs wherever they point; any other argument, or a build script that opens files or runs programs, makes every changed file an input. TypeScript: a test is listed only if every source of its import closure reaches the checkout through literal `join`, `resolve` or `new URL`. Measured: the closure of a large test holds about 2600 files of which about 180 are unlisted, so such a test now repeats on any change; small self-contained tests still narrow. Changes below tickets, blockers and `.cache` count for nothing.

Report line: `recheck.kept-report` names the number of changed files and every gate and test not repeated. Safety net: for the first 10 landings the kept tests and suite-law files run once on workers after "Landed" (`🪞️shadow`); a failure reported by a worker writes `recheck-shadow/finding.json` in the land cache, which switches narrow mode off (also `recheck.narrow` in the policy). Kept type check and rust gates are recorded as not-checked: no worker operation judges them yet.

Test: `🔁️recheck/🧪️tests` (vectors, Python oracle, journal case): 2 pass. Land flow tests for closure, re-check and drift: 5 pass. Type check and full land tests: queued behind the running landing.

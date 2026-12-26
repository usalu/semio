# ✋️ Land hold and release; why stored verdicts were dropped (2026-12-26)

Current stages: `~/.local/share/semio/land-hold-stage` and `~/.local/share/semio/steady-tests-stage` (both `after: common-batch-4-stage`; batch 4 carries the same land files as batch 3, so the bases held). `~/.local/share/semio/land-verdicts-stage` is kept unlanded as a record. Nothing landed. No test, typecheck, gate or cargo run.

## What the stage does

- `repo land <stage> --hold`, `repo land batch … --hold`: every gate, no admission, lock or apply; status `held`, exit 4. Verdicts end with the run.
- `repo land batch --dry-run`: status `checked`, exit 0, nothing applied. Today it **applies** (live and common-batch-3): do not use it until this lands. Blocker `g1-m11-669`.
- `repo land <stage> --await-release`: the gates, then the process waits (at most `hold.maximumMinutes` = 60; no landing lock, no overlay slot; progress every 5 min; cancellable) for `repo land release <id>` (`<id>` = stage folder name). Expiry: `held`, exit 4. Release: the existing `🔁️recheck` runs **before** admission, so it does not consume the window, then admission, the usual second look, lock, apply. If the change journal cannot vouch for the held time (none, store silent, a segment at the cursor pruned) every gate runs again. Refused with `batch`, `check`, `verify`, `--hold`, `--dry-run`, `--no-wait`.

**Limit of release:** it repeats no gate only when nothing a gate depends on changed. The typecheck depends on its import closure plus every `tsconfig`, `package.json` and `*.d.ts`; most tests are unlisted and depend on every changed file. After a busy hold most gates will run again. It saves the run when the tree stayed still, and it saves restarting the parts that did not move; it does not guarantee the 35 minutes.

No release for batch: `landBatchV1` has no recheck at all, so a released batch would apply old verdicts.

Files (under `…/📚️library/🏗️build/`): new `🚉️land/✋️hold/{🟦️.ts,🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}}`; changed `🚉️land/{🟦️.ts,🔣️.json,🧭️flow,⌨️command,🧺️batch,📖️texts,🧬️schema}`, `⚙️operations/{🔣️catalog.json,🗜️runtime,📖️help/🗜️runtime}`. Overlap with common-batch-4: `🔣️.json`, `🧭️flow`, `⌨️command`, `🧺️batch`, `📖️texts`, `🧬️schema`; bases are the batch output, so land the batch first.

`fast-claims` (the other dry-run fix) is outside g1-m11's worktree: `fleet mesh call g1-m11 listing` answers `traversal`, so it was not compared. Expect a conflict in `🧺️batch` with whichever lands second.

Checked (exit 0, light scripts only): the staged files parse, relative and named imports resolve, the oracle parses, both catalogue mirrors regenerated.

Still to run: `🚉️land/✋️hold/🧪️tests/🟦️.ts` (never run, so never seen red or green), `🚉️land/🧪️tests/🟦️.ts`, `🔁️recheck`, `🛑️fleet-circuit`, `📒️baseline`, operations catalogue and mirror tests, then `repo land check ~/.local/share/semio/land-hold-stage` once the hub is free and the batch is in. Not verified: all behaviour; the resident memory of a waiting process; that 60 min stays inside journal retention (a pruned segment at the cursor is detected, pruning of later unread segments is not).

## One repeat for an unsteady test (in land-hold-stage)

**Cause of tonight's two refusals** (`🗑️generated/landings/common-batch-3c-land.log`, `common-batch-4-land.log`): a repeat already existed (`flakyReruns: 2`), but only for a file that passed **as a whole** on the live tree. Neither did: the stored live verdict of the observation file was red on `stop closes new admission while draining an accepted registration`, and the live unit-cache file is red on `cache hits are reported to the build broker…`. So nothing was repeated, and "green on the live tree" spoke of the one test. Both other tests are failing on live and deserve a look of their own.

Now, tests gate only: a file whose stage-caused failing tests are green on live (the file may have other live reds) runs **once** more, locally, after the gate's files ended (other gates may still run). Red again: refused. Green (only live reds left): passes, named on the gate row (`unsteady`), in the landings entry, in the ledger (`unsteady`: file, tests, both results, load, CPUs, stage, times; 256 rows) and in `repo land baseline --list`. Policy (baseline schema): 2 files per landing (more: none repeats), no file twice in one landing including recheck rounds and batch judging, red after 3 unsteady passes in 7 days. Never typecheck, Rust, the suite-law gate or a law file. A load timeout is one of these repeats and no longer gets two runs, or a pass without a live verdict. Files: `🚉️land/{🔬️gates,📒️baseline/{🟦️.ts,⌨️command,🧬️schema,🧪️tests/{🎲️flaky (+🐍️.py),⏱️load-timeout,🩹️retry}},🧭️flow,🧺️batch,⌨️command,📖️texts,🧬️schema}`.

Risk to weigh: a real race that fails one run in two now lands 3 times in 4. Today it lands 7 times in 8 when its whole file is green on live (two repeats), and 1 time in 2 when the file has another live red (no repeat). So the change is stricter for the first case and looser for the second, bounded to three unsteady passes per week and file.

To run: `📒️baseline/🧪️tests/{🎲️flaky,⏱️load-timeout,🩹️retry}`, `🛟️unverified`, `♻️reuse`, `🚉️land/🧪️tests/🟦️.ts`. None has run.

## The two tests (steady-tests-stage)

- Compile slots: the test holds both slots, queues six processes one at a time (waits for each ticket), then frees exactly one slot per step and asserts which waiter is granted, that its slot file is held by nobody else and that only `0.lock`/`1.lock` exist. No time and no tolerance; stricter than before (every pair, not only those 40 ms apart). The worker records `released` before releasing, so the claim test cannot report a false overlap.
- Observation: the law is unchanged; the test spends `turnMilliseconds` after queueing the cancellation, so the first counted yield is a real event-loop turn. It failed because the machine was **fast enough** that no yield turned the loop before delivery. A lower bound, no tolerance.

To run: both test files. The folder `👁️observation/` has a file claimed by another landing; only the test file is claimed and staged.

## Why 12 connected workers ran nothing (read, not changed)

1. **All or nothing.** `🛰️remote`: the first file the fleet refuses aborts its siblings and is the answer for the whole gate; `🔬️gates` then adds the gate to `refusedGates`, so no file is offered again. One bounced file sent all 24 to the hub (1620 s).
2. **The bounce.** The scheduler placed files, workers handed one back twice (`maximumRequeues: 1`), and land does not queue (`queue` unset), so nothing waits for room. Why a worker declined what placement admitted is not in the log.
3. **Typecheck.** Its need is 8448 MB above the floor. 16 GB machines showed 3.4–9.5 GB available (read hours later, not at 05:07), so "0 with headroom" is expected: in practice it cannot leave the hub for such a worker.
4. `tests`, `suite-law` and typecheck are offered at the same moment (up to 4 files at once each) and compete for the same room.

What would let it use them: keep the verdicts of the files that ran and offer only the refused one again (another worker), falling back per file; submit gate files with `queue` and a bounded `queueMilliseconds` so the scheduler holds them until room appears; do not mark the whole gate refused for one capacity answer; for the typecheck, split the program per project or give it a machine with more free memory.

## Gap 1: the recheck misses the imports of importers

The typecheck gate compiles the checked scripts and their importers. `landGateInputsV1` records the closure of the checked scripts only (plus `tsconfig`, `package.json`, `*.d.ts`). A live change in a file only an importer imports keeps the typecheck verdict, between check and apply and across a hold.
**Fix:** record the program the compiler reports (`includeProgram`), locally and in the fleet answer; until then add the importers to the roots of the closure in `landChangesetInputsV1`. Found by reading.

## Gap 2: a package-name import loads the live copy

The overlay links `node_modules` to live; workspace packages there are absolute links into the live checkout (`node_modules/@semio*/*`). A gate that imports a staged package by name judges the live bytes: it can pass broken staged code. Blocker `g1-server-1400` (blocking).
**Fix:** per-overlay workspace package links into the overlay, registry packages shared; a law that stages a package edit and imports it by name. Shown by the links and the policy, not reproduced by a gate run.

## Gap 3: changes after the check can apply unchecked

After `rechecks.maximum` (3) rounds `landRunV1` stops rechecking and applies if only gate inputs, not staged bases, are still moving. `landBatchV1` never rechecks inputs between judging and apply, including the admission wait.
**Fix:** refuse as retryable when the drift remains after the last round; give the batch the same recheck as a single landing. Found by reading.

## Why stored verdicts were dropped

0 of 16 sampled build tests and 0 of 13 land tests have completely known inputs (static measurement; most closures about 4100 files, about 430 computing paths), and the typecheck's program is unknown after a fleet run. Narrow import closures, or observed reads plus the compiler's program list, would make them worth revisiting. The dropped design, for reference:

### Dropped design

A verdict is stored per test file, never per gate. Key = SHA-256 of canonical JSON of: test file, the patterns `🔁️recheck` recorded for `test:<file>` (the same dependency knowledge), digest or absence of every file they expand to **in the overlay** (so the stage's bytes are included), setup files (`verdictReuseSetupV1`), patch files, user bunfig, bun version and lock digest, platform, arch, digest of the judging sources (`🚉️land`, `🔬️test-file`, `🧪️testing`). Because the inputs are recomputed on every run, a changed resolution (new shadowing file) changes the key.

Stored only with positive evidence (row `passed`, `pass >= 1`, `fail = 0`), only when the key is the same before and after the run, and only when the live tree still holds those bytes and no input's ctime is later than the start of the overlay build (covers fleet workers running their replica, and links in the overlay). Read only when schema, checksum, key, file and age (24 h) hold. Red, cancelled, expired, not-verified, baseline-excused and retry-passed files are never stored.

Store: `.cache/land-verdicts/<key>.json`, 16 MiB / 4096 records, pruned on write; ledger area `land-verdicts` (native root budget raised by the same 16 MiB). Off: `--no-reuse`, `SEMIO_LAND_VERDICTS=never`; `verify` never reuses. Progress lines per lookup and store; cancellation checked between files.

#### No key (the file runs) when

- recheck lists nothing or `**` for it;
- a source of its closure fails the new strict proof `complete` (`🧾️unlisted`): computed read argument, literal read of a missing or absolute path, renamed or namespace `fs` import, `bun` spawn or `$`, `Worker`, `Glob`/`scan`, `process.env`, `process["…"]`, computed `require`, `fetch`, `eval`, or anything recheck already calls unlisted. Recheck itself is unchanged;
- it is a suite law;
- an input lies under an unshared folder (`.cache`, `.🧬semio`, generated, `node_modules`, `target`, `dist`);
- the overlay lacks an input the live tree has (`unshared`);
- a staged path is an input and the closure imports by package name or alias (`linked`).

#### Inputs per gate

| Gate | Reused across runs | Why |
|---|---|---|
| lock-sync, debug-lines, dangling-imports | no | cheap, always run |
| limits | no | reads journal, telemetry and budgets of the machine |
| typecheck | no | inputs not completely known: a fleet run returns only a tail, not the program file list or failed lookups; recheck's `closure + tsconfig/package.json/*.d.ts` leaves out the closures of the importers the compiler also checks |
| rust | no | cargo environment, build scripts and fleet groups; has its own unit cache |
| suite-law | no | the laws walk the checkout; excluded by name even inside `tests` |
| tests | per file, rules above | |
| bench | no | measures the machine |

"A changed stage" reuses a file exactly when none of its inputs differs.

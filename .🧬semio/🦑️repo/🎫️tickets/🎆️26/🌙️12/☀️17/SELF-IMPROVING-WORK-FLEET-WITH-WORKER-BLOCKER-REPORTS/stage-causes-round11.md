# Stage causes for fleet readiness runs, round 11 (blocker g1-server-1191)

Built outside the live tree, in a full clone (`stage-causes/v/` = live + native-inputs + this change). Nothing in the live tree was edited except this report.

- Files: `/private/tmp/claude-501/s/894398857286/scratchpad/stage-causes/new/` (mirrors repo paths)
- Manifest: `/private/tmp/claude-501/s/894398857286/scratchpad/stage-causes/manifest.json` (built by `build-manifest.py` in the same folder)
- Vectors generator (real store tails): `/private/tmp/claude-501/s/894398857286/scratchpad/stage-causes/gen-vectors.py`

## Why

Of 152 failed or stalled `repo-mcp` runs (12-20/21), only 15 left readable error text. The store keeps only the latest `ready-log-<stage>-failed.txt` / `-stalled.txt`. Their tails end in wrapper lines ("repository:command failed with exit code 1", "Run … ended with exit code …", "The repo install failed …", disk facts). The old blocker took the *last* cause-like line, and its suggestion was "Inspect the log …". On g1-m08 it chose `note: run with RUST_BACKTRACE=1` as the cause of a panic.

## The rule

Every stage run that does not pass gets a cause `{kind, firstError, exitCode, signal, stoppedBy, summary, en, de}`. `summary` is one field beyond the requested list. It is the stable English key the blocker is fingerprinted on, with no seconds and no whole waiting lines.

1. **Lines.** The run's failure lines (else its tail), with its fault line put first if the output lacks it, and the loop's extra line last (a wrong compiler). ANSI codes are stripped. Blank lines are dropped.
2. **Wrapper lines are skipped** (schema `wrapperPatterns`): the mirror header, the stage provenance line, `X failed with exit code N`, `Run … ended`, `The repo install failed|was cancelled`, `Stopped by this readiness supervisor`, the loop's own reason and `Cause:` lines, the signal note, disk facts and their rows, `[capacity]`, `Partition … free`, `graph:`, `Bun vN`, the `RUST_BACKTRACE` note, stack `at` lines and code frames.
3. **First real error** (schema `errorPatterns`, ordered). Each non-wrapper line takes the first pattern that matches it. The lowest rank wins, and the earliest line wins among equal ranks.
   - Rank 1, specific: rustc `error[E…]`, `First failure (…): <specific>`, a fault detail whose class is not plain `Error` (rendered `TypeError: …`), panics (with the message from the next line), `XyzError:`, TypeScript `error TS…`, `error:`, `fatal:`.
   - Rank 2, refusals: a fault detail of class `Error`, `Internal error:` (prefix, reference and German half removed), `Repository installation unavailable: <reason>`, the line limit, `Import refused`, `Error:`, `npm ERR!`, crashes, `ENOSPC`.
   - Rank 3, umbrella: `error: could not compile` / `aborting due to`.
   - Rank 4, opaque: messages that only name a command and its exit, e.g. `Frozen release Cargo preflight failed: Held Cargo check failed with exit 101`.
   - The German half of a bilingual line (` / …`) is dropped. The text is cut at 300 code points.
4. **Last line.** Read from the end: either a waiting line (schema `waitingPatterns`, each with a stable key such as `Waiting for the repo install` or `[capacity] waiting: not enough free memory`), or the last line that is not a wrapper.
5. **Stopper.** Checked in this order: the host warden, if it cancelled the run; else the recorded stop reason (stall/overdue/restart → supervisor, timeout → timeout, cancel → cancel); else the sender kind (supervisor, warden, deadline → timeout, outside/runner → outside); else what the outcome or code implies (stalled and stage-stall-exhausted → supervisor, stage-timeout → timeout, memory-cancelled → warden, interrupted → outside).
6. **Kind.** A stopper decides the kind: supervisor → `stalled`, warden → `warden`, timeout → `timeout`, cancel → `cancelled`, outside → `signal`. Without a stopper, the kind is `error` if there is a first error, else `signal` if there is a signal, else `no-output` if no line says anything, else `exit`.
7. **Texts** (schema `texts`, EN and DE). Examples:
   - `no output; exit 1`
   - `stopped by supervisor after 1618 s while waiting: Waiting for the repo install, 1610 s elapsed (Ctrl-C cancels).`
   - `stopped by the host warden (danger, 71 MB) after 509 s last line: …`
   - `<first error> (exit 1)`
   - `exit 1 after: <last line>`

   The detail of a stopper kind is chosen in this order: the wait, else the first error, else the last line, else "without output".

Real results from the round-11 tails (all of them are vectors):

| tail | cause |
|---|---|
| g1-m16 stalled (R8) | stalled, supervisor, "Stopped by the supervisor while waiting: Waiting for the repo install" |
| g1-m07 stalled after capacity waits, restart stop | stalled, "… while waiting: [capacity] waiting: not enough free memory" |
| g1-m02 (R1) | `Repository installation unavailable: Native release does not satisfy the machine signing requirement` |
| g1-m16 failed (R1) | `Verified native release receipt required` |
| g1-m12 (R5) | `error: Undeclared compiler-captured physical Source read refused: {…}` |
| g1-m17 (R6) | `TypeError: undefined is not an object (evaluating 'policy.labels[language]')` |
| g1-m07 failed | `error[E0599]: no method named `sync` found for struct `Log` in the current scope` (beats the exit-101 preflight) |
| g1-m15 (R3) | `error: could not compile `semio-framework-value-derive` (lib)` (rustc text was cut off; the umbrella beats the exit-101 preflight) |
| g1-m03 (R4) | `Rust crate semio-framework-repo-cli has 18714 active source lines …` |
| g1-m11 (R2) | `[green] the live tree could not be promoted and no green generation … (unrestorable); …` |
| g1-m08 native | `thread 'main' panicked at …/🔁️reinstall/🦀️.rs:46:52: reinstall policy number` (the old rule picked the backtrace note) |

## Where the cause goes

- **Run record.** A new `cause` port of the readiness loop is called once for every run whose outcome is not `ok` and that was neither detached nor aborted: stage-failed, stalled, stage-timeout, spawn-failed and interrupted (warden, cancel, outside). Adopted (foreign) stages are included.
  - The real port folds the run into `v1/origins/<origin>/ready-causes.json` (schema `Causes`): the last `keptPerStage` = 20 runs per stage, each `{outcome, startedMs, endedMs, seconds, digest, cause}`.
  - It keeps a local copy next to `ready-timings.json` and publishes to the store only when the document passes its schema. It goes through the same store writer `put` as the timings.
- **Store logs.** `ready-log-<stage>-failed.txt`, `-stalled.txt` and the live `ready-log-<stage>.txt` now end with `Cause: <en> / Ursache: <de>`. This covers every path: failed, stalled, green-signer wait and store-full sweep. The closing reason line now says the cause line just above names the first real error, where it used to say "the last error".
- **Blocker.**
  - The occurrence carries the cause. The summary is the blocker-normalized `cause.summary`, so the same cause on many workers is one fingerprint.
  - The detail starts with the cause line.
  - The suggestion reads `Fix the cause of stage <stage>: <cause.en>. The last causes of this worker are in v1/origins/<origin>/ready-causes.json of the fleet store, the last failed log in …` (and the same in DE).
  - The evidence now also names `ready-causes.json`.
  - Degraded blockers get the cause from the failure record (`readyStageCauseOfFailureV1`: code → stopper, no seconds).
  - In-flux and deferred blockers keep their own summaries.
- **Removed:** `readyBlockerCauseLineV1`, its texts (`causeLog`, `causeNone`, `maximumCauseCharacters`), its vectors and its oracle part. The structured cause replaces it. `readyBlockerCauseV1` stays, because green-heal uses it.

## Files and batches

Bases are the native-inputs "new" sha for `🚦️ready/🟦️.ts` (`0a82231ae08a`, live is `bd3cf9a6987b`) and live shas for the rest. **Depends on native-inputs batch 1 landing first.** No file is Rust-included (checked by resolving every `include_str!`/`include_bytes!` path in the manifest builder).

| batch | file (under `🚦️ready/`) | base → new |
|---|---|---|
| 1 | `🔬️stage-cause/🧬️schema/🔣️.json` | absent → ba7856046ad7 |
| 1 | `🔬️stage-cause/🟦️.ts` | absent → cc0413cbd6e9 |
| 1 | `🔬️stage-cause/🧪️vectors.json` (23 runs, 4 pairs, 1 fold) | absent → 0d5b0435dcda |
| 1 | `🔬️stage-cause/🐍️.py` (independent `re`/`hashlib` model, also of the blocker summary and fingerprint) | absent → e02203dd3804 |
| 1 | `🔬️stage-cause/🧪️tests/🟦️.test.ts` | absent → a1f33e0aa439 |
| 2 | `📣️blocker-report/🧬️schema/🔣️.json` | 5dbf1e8ab97d → 53253139b083 |
| 2 | `📣️blocker-report/🟦️.ts` | d2206f14996e → d9868d14be45 |
| 2 | `📣️blocker-report/🐍️.py` | e360fb66fcc7 → de3e3e0c7c79 |
| 2 | `📣️blocker-report/🧪️vectors.json` | c6cdd4dd7bd4 → 37869fa66cca |
| 2 | `🟦️.ts` (loop: cause port, record, log lines, blocker cause, real port) | 0a82231ae08a (native-inputs) → b1eb3228c0ec |
| 3 | `📣️blocker-report/🧪️tests/🟦️.test.ts` | 3cf57203455b → 6a85c2167c61 |
| 3 | `🧪️tests/🧷️failure-log/🟦️.ts` (reason-line oracle text) | ec649bf111cb → 74101ae65a2f |
| 3 | `🧪️tests/🔬️stage-cause/🟦️.ts` (loop wiring) | absent → 98c2a956fa6a |

Batch 1 imports on its own. Nothing imports the module yet, and its test uses the existing `readyBlockerSummaryV1`. Batch 2 must be one batch, because the blocker report drops `readyBlockerCauseLineV1`, which the loop imported. The old blocker-report test fails between batches 2 and 3 (it imports the dropped export). Production imports are whole after each batch. Every changed `.ts` passes `strict/parse.mjs` ("strict parse ok").

## Rust-included schema

No Rust-included file was changed. The cause lives in its own record, `ready-causes.json`, which has its own schema. A later merge into `ready-timings.json` would need these changes:

- In `🚦️ready/🧬️schema/🔣️.json` (included by `📐️observation/🦀️.rs`): `definitions.Timings.properties.runs.items.properties` gains `"cause": {"$ref": "#/definitions/StageCause"}`, plus a `StageCause` definition equal to `🔬️stage-cause` `Cause`. The subset validator resolves `$ref` only inside one document.
- `ReadyTimingV1` gains `cause?`, and the `cause` port and `ready-causes.json` go away.
- The Rust reader (`recent()`) reads runs loosely, so no Rust code change is needed, only the rebuild that the include forces.
- The same holds if `Status.lastFailure` in `ready.json` should carry the cause.

## Tests

New:
- `🔬️stage-cause` (10 tests): vectors = TS = Python for every cause, blocker summary and fingerprint; the pair verdicts; the adapters; the fold and both schemas.
- `🧪️tests/🔬️stage-cause` (6 tests): the loop records the cause and the log ends with the cause line; the blocker summary is the cause; two workers give one fingerprint; a supervisor stall names the stopper and the wait; a warden cancel names the warden; a passing stage records nothing; the real port writes and validates `ready-causes.json` in the store.

The requested cases are covered:
- A supervisor stall with only waits: `stopped by supervisor after S s while waiting: …`.
- No output: `no output; exit N`, including a run with only wrapper lines.
- Real tails: rustc E0599/E0308, `Verified native release receipt required`, the undeclared Source read, the `policy.labels` TypeError, the panic.
- A warden cancel names the warden.
- The same cause on two workers gives the same fingerprint; different causes give different fingerprints.

Whole readiness suite (all 128 test files under `🚦️ready/`, outside `🪂️sealed-fallback`), run in the changed clone with `nice -n 10`, 3 at a time. Every file passes except these 9. Each was rerun in the unchanged clone `u/` (live + native-inputs, without this change) and fails there in the same way, with the same counts:

| file | changed clone | unchanged clone |
|---|---|---|
| `🧪️tests/🟦️.ts` (main suite, calls `repo`) | 0/1 | 0/1 |
| `🧪️tests/🔄️refresh` | 18 pass, 1 fail | same |
| `🧪️tests/🧾️stage-completion` | 9 pass, 1 fail | same |
| `⏳️tools-grace/🧪️tests/🔄️handoff` (clone path too deep) | 0/1 | same |
| `🧱️stage-quiet/🧪️tests/🟦️.test.ts` ("No repository found" in a clone) | 2 pass, 1 fail | same |
| `🩺️workers/🧪️tests/🟦️.ts` | 0/1 | same |
| `📦️dependency-capacity/🧪️tests/🟦️.ts` | 5 pass, 4 fail | same |
| `📦️dependency-capacity/🧪️tests/🟦️.test.ts` | 1 pass, 1 fail | same |
| `🧪️tests/🎯️scopes` | 6 pass, 1 fail | same |

The changed suites that pass include `📣️blocker-report` 14/14, `🧷️failure-log` 13/13, `🩹️green-heal` 19/19, `🩹️degraded` and `🔬️stage-cause` 10/10 + 6/6.

Typecheck (`tsc`, root options, on the changed files in the clone):
- `🔬️stage-cause` and `📣️blocker-report`: clean. The only errors are 2 existing ones in `🚧️blockers` (`erasableSyntaxOnly`).
- The loop and the wiring test: no error in `🚦️ready/🟦️.ts`, `🔬️stage-cause` or `📣️blocker-report`. The 6 errors in `🧷️failure-log` are on lines 145–148, which this change did not touch (assignments to read-only ports). They predate this change: the unchanged clone has the same 6. Totals over the whole import graph: 238 errors changed, 241 unchanged. The difference is the 4 `deferred` model-type errors this change fixed in the blocker-report test, offset by the extra files in the changed graph.

## Risks

- **New error shapes.** An error type the patterns don't know falls back to `exit N after: <last line>`. That is still a cause, but a weaker one. Add the pattern to the schema and a vector when one shows up.
- **Volatile numbers in a first error** split one fault into several blockers. Examples: `18714 active source lines`, or a path in a panic location. JSON tails are already folded by the blocker rules (`sourceCount` 4615 and 4619 give one blocker).
- **Two blockers for one fault.** A fault whose message appears both in a fault detail with a class (`TypeError: X`) and, when that line was cut away, only as `Internal error: X` gives two blockers. The class token differs.
- **Degraded blockers** are rebuilt from the failure record (its tail, not the longer failure lines). In rare cases they give a different first error than the failed blocker of the same run.
- **The `-failed` mirror can hold 201 lines** (200 failure lines plus the cause line). The 200-line bound in `🧷️failure-log` still holds for its cases.
- **Blocker churn on landing.** The summary of existing blockers changes, for example `Ended with exit 1 after: APFS …` instead of `APFS …`. Open blockers get new fingerprints once, and old ones age out.
- **The cause is computed for every run end, `ok` included,** but only recorded for runs that did not pass. The cost is at most 200 lines × 23 patterns per stage end.
- **Not covered:** run logs under `.cache/f/runs/<id>/` stay protected. A cause can only be as good as the failure lines the wrapper keeps. Stalls whose log shows nothing but waiting lines now say *what* they waited for, but not *why* the install door held.

## Not built

- Moving the cause into `ready-timings.json` or `ready.json`: both need the Rust-included schema change above.
- A reader or dashboard for `ready-causes.json`; `repo fleet why-not-ready` does not read it yet.
- Reserving a line for the cause in the wrapper's 200-line failure budget.

# Result H119 (11/28): fleet census of all bun test files under the H116 observed-something preload

Nothing landed (only H101 lands). `S` = `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H119/`. Lists: `W/🗑️generated/H119/` (`pre.jsonl` one row per file, `unobserved-tests.txt` 198 rows, `red-files.txt`, `red-never-ran-tests.txt`). Scripts: `T/🧰️scripts/H119/` (`census.py`, `report.py`, `ctx.py`, `classify-unobs.py`, `wrap.py`, `compare.py`).

## Verdict

**H116b may NOT land yet.** The preload is sound (no false positive found), but 34 of 1,967 test files hold 198 tests that assert nothing. 21 files are fixed in the stages below, 7 by H116's stage, 5 by H116's root fix to `registerIsolatedBuildTestV1`, and 1 (`manifest-closure`) is left open. Land H116 and `stage-H119-clean` first, then re-run this census. 537 files are red even without observed-law reasons; 31 of them never reached a test, so offenders can hide there.

## How to run a file under the preload without touching live files
- `bun test --preload <abs path to a copy of 📜️script.ts> ./<file>` works (used for the census, 2 local workers, `nice`).
- `BUN_OPTIONS=--preload …` is NOT usable: it reaches every bun child (the launcher) and the original preload throws outside a test runner. Not forwarded to offload workers either.
- The copy needs a try/catch around the install (kept in `W/🗑️generated/H119/observed/📜️script.ts`, plus `🟦️.ts` and schema). Without a tolerant copy the launcher process dies.
- Fleet offload is NOT possible for this: `repo test-file` offloads only suite-routed files and gives the worker no preload. Wrapper test files (`import "./observed/📜️script.ts"; await import(target)`) do offload but must live outside `🗑️generated` (pathIgnorePatterns) and replicate to workers first; they ran locally for most files and were no faster. The census therefore ran locally (about 5 files/min under load 70). Honest deviation from the brief.
- Enumeration (as H116): `*.ts`/`*.mts` under `📚️library` and `🏃️process` whose path contains `🧪️tests` and that import `bun:test`: 1,967 files (H116: 1,969).

## Counts (direct `bun test --preload`, per file)
| | files |
|---|---|
| run | 1,967 |
| green (all tests pass, none unobserved) | 1,430 (15,317 tests passed) |
| red (exit != 0, 28 timeouts) | 537 |
| with at least one unobserved test | 34 (198 tests; 156 of them in one file) |
| red files that never ran a test | 31 |

Classes:
- **(a) real "asserted nothing" offenders: 34 files / 198 tests.** Staged or covered, see below.
- **(b) fails also without the preload: not fully measured.** Of the 537 red files only the suite-runner baseline of the first 40 was obtained (26 red, 14 green; `repo test-file`, mostly offloaded; the other batches ran too slowly on the busy host and were stopped). In files with unobserved tests every failure other than "received 0 assertions" was an ordinary assertion or environment failure (git absent in an overlay, load timeouts of the leases-order tests, missing artifact env in a direct run). No failure shows a symptom of the preload; treat the 537 as (b) or "direct-run envelope" (the suite runner supplies SEMIO_TEST_ARTIFACT_DIR etc.), unverified for 497 of them.
- **(c) preload false positives: 0 found.** Checked: every assertion style that reaches `node:assert` is counted by the wrapper; failures keep their messages. One cosmetic issue, not staged: an `assert` failure's stack top points into the preload wrapper (`👁️observed/🟦️.ts:39`) instead of the test line; fix is `Error.captureStackTrace(error, wrapper)` in `observeNodeAssertV1`.

## Offender fixes staged (tests assert what they observed; no dummy expects)
`S/stage-H119-clean` (20 files, `repo land check` exit 0: debug lines, dangling imports, typecheck, declared tests all passed). Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/` unless noted:
- `🧪️tests/🗂️mutation-leaf-case-table`: unparsable source asserts `schemaValid === false`.
- `🧪️tests/🪟️windows-command-paths`, `⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests` (+ `📏️progress`), `🏗️build/📥️inputs/🦀️resolution`, `🏗️build/🕸️graph/🦀️rust/📥️intent`, `🏗️build/🧩️units/🧪️tests/🌐️languages` (wit oracle), `🧪️tests/🔬️workspace-contract/🛠️dev-tooling` (2), `🧪️tests/🔬️workspace-contract/🔬️micro-commit/🔹️…uloc-git`: environment-gated early `return` becomes `test.skipIf(<condition>)` (a skip is honest, a silent pass is not). Note: the micro-commit test depends on staged git state that never exists in the shared worktree, so it is permanently skipped; needs a real git fixture.
- `🏗️build/🔧️tools/🏗️bazel/🧵️sessions/🧪️tests` (2 tests): assert each granted lease resource.
- `🏗️build/🏡️resident/📜️journal/🧪️tests/🔒️lock`: asserts `service.closed` resolves with the stop reason.
- `🏗️build/🕸️graph/🕰️generations/🔌️load/🧪️tests`: counts the 12,000 resolved progress reports.
- `🏗️build/🗄️cas/🧪️tests`: real Nx test guarded by a module-level `nxReady` and `test.skipIf`.
- `🎛️commands/🧬️schema/🪞️parser-projection/🧪️tests/🎯️ajv-oracle`: the three per-probe tests (156 vacuous) register only when the probe records `stricter` / `defaulted` / `tolerated` rows.
- `🏗️build/🕸️graph/📥️inference/🦀️native-manifests/🧪️tests/📜️toml`: `skipIf` when the corpus records no Bun divergence (on bun 1.4.2 none is recorded).
- `🎛️commands/📝️commit/📜️body`, `🎛️commands/📝️commit/🔢️counter`, `⚖️laws/🔬️interactivity-audit/🧭️all-app`: `test.failing` defect rows threw before their `expect`; each now asserts `not.toThrow()` first, so the defect is observed as an assertion failure.
- `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧱️settled-read`: a latent bug: the policy path had one `..` too few, `existsSync` was always false and the test never asserted. Path fixed, guard removed; the test now asserts the 900000 / 15000 policy values (verified in the live policy file).
- `🏃️process/🎛️owned-execution/🧪️tests/⏳️deadline`: "completed" rows assert `run` resolves.

`S/stage-H119-gated` (2 files, cannot pass `repo land check` for reasons outside the fix): `🏃️process/🔒️leases/🧭️order/🧪️tests/📥️processes` (waiting test now asserts both leases' resources; the same file has 3 other tests that time out under load, red without my change) and `⚡️caching/💾️storage/🧾️ledger/🧪️tests/⚖️law` (`test.skipIf(SEMIO_CACHE_LAW_LIVE !== "1")`; in the check overlay `git grep` fails with "not a git repository", so that file is red in any overlay). H101 should land these two only when the overlay or load issue is resolved, or with an explicit gate waiver.

Covered by H116 (not re-staged): `cleanup` tests (patches loader, bundle-isolation, authorizers/bundle, `🧩️units`, slice-lab frozen), nx observation, and the `registerIsolatedBuildTestV1` root fix (provider 3, reporting, compiler units, vite storage 2, native-build receiver `existing` 3). These were flagged live only because H116's stage is not landed; I did not re-run them against that stage.

Open, not fixed: `⚡️caching/🦀️cargo/🧮️manifest-closure` "the proof workspace of the fleet ticket matches cargo metadata" returns early when `cargo metadata --locked --offline` fails (it did here: toolchain not applicable). Needs a failing assertion (or skip) decided with a working cargo; not verifiable here. Also `languages` "with tectonic installed…" body is `expect(true).toBe(true)`: an existing dummy, needs a real compile check.

## Can H116b land?
No. Order: H116 stage, then `stage-H119-clean`, then (when green) `stage-H119-gated`, then a repeat census (same scripts, `python3 census.py <tolerant-preload> out.jsonl 21000 2 150 < tests.txt`) that must show 0 unobserved; the 31 red files that never ran a test (`red-never-ran-tests.txt`) and the 28 timeouts need a green suite-runner run first, because offenders can hide in files that die at import time. Then switch on `bunfig.toml`.

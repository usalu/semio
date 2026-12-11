# Result lane FS (12/10)

## Done
1. Fail-fast summary: already implemented before this lane. `runFailureTextV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🏃️run/🟦️.ts` names the first failing task and its first error line through `firstFailureTextV1`, backed by schema `🔨️modules/🏃️process/🏗️build/📜️run-record/🧬️schema/🔣️.json` (en+de texts), TS twin `🟦️.ts`, Rust twin `🦀️.rs` and shared fixtures. "the cause is in the output above" remains only as a fallback when no failure line was found in the run output. I made no change there.
2. `repo test-rust` zero matches: a filter matching no test was already a failed verdict (`split`, exit 1) with the generic "did not run" text. Now the binary-ran-but-nothing-matched case is distinguished and named:
   - `test-rust/🟦️.ts`: `testRustVerdictsV1` returns `unmatched` per part (filters of a binary that ran with no test of that exact name).
   - `test-rust/⌨️command/🟦️.ts`: fails with new text `unmatched` (en+de, names the filters, says a zero-match filter is a failure); merged runs write it to each ticket's log.
   - `test-rust/🔣️.json` + `🧬️schema/🔣️.json`: text `unmatched` (en/de), optional vector field `unmatched`.
   - Rust twin `test-rust/🦀️.rs`: `HarnessEvidence::unmatched()`.
   - Tests: language-agnostic fixture row `binary-ran-but-no-test-matched` in `test-rust/🧪️tests/🔣️.json`; TS tests (vector, command exit 1 with filter named, Python-oracle agreement) in `🧪️tests/🟦️.ts`; Rust assertion in `🧪️tests/🦀️.rs`; independent oracle `🧪️tests/🐍️.py` now emits `unmatched`.

## Verified by
- Python oracle run directly: verdicts and unmatched lists computed for all fixture rows (new row: `split`, unmatched both filters); all edited JSON parses.

## Not done / not run
- TS suite (`repo test-file .../🦀️test-rust/🧪️tests/🟦️.ts`) and Rust twin test: written, NOT run. `repo test-file` sat 30+ min at "Capturing a consistent source snapshot" under concurrent edits (log: 🗑️generated/fs/ts.log); `repo cargo` not attempted (queue). Also the sealed snapshot is not promoted, so commands run the old code until a landing.
- Resolving a test by bare name or file (no module path): not implemented (needs `--list` discovery); only the zero-match failure is.
- test-rust itself prints no first-failure line (only run-level summaries do).

## Update: TS run finished
`repo test-file` on the test-rust TS suite ended with exit 1 before any test ran: `SyntaxError: Export named 'rootDevPlaygroundPreparedChildV1' not found` in `📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts` (a peer's in-flight edit, not touched by FS). The TS suite stays unverified; rerun once that export is restored.

## Update 2 (coordinator follow-up)
Done (written):
- Resolution by bare name or source file (`test-rust/🟦️.ts`: `testRustQueryKindV1`, `testRustListArgumentsV1`, `testRustListingV1`, `testRustResolveV1`; command runs `cargo test … --list` once, workspace-wide for names, only the owning packages for files). Typed failures `noMatch` / `ambiguous` (en+de texts in `🔣️.json`, schema updated incl. `cargo.list` and `resolutions` vectors). A file resolves to every test of its module (`src/x.rs`), of the crate (`lib.rs`) or of the integration test (`tests/x.rs`); a bare name must match exactly one full test path. Package `directory` comes from cargo metadata `manifest_path`.
- Fixture rows `resolutions` (10) in `🧪️tests/🔣️.json`, independent Python resolver in `🧪️tests/🐍️.py` (verified: all 10 rows agree with the expectations by running the oracle), TS tests for vectors, listing arguments, command resolution and ambiguity.
- First-failure line: the command prints `firstFailureTextV1(firstFailureV1(own lines))` (run-record module, en/de) on failure, including for joined merged runs.
- Limits: nested-workspace crates are not found by name/file queries; Rust command twin (`⌨️command/🦀️.rs`) not given resolution or the first-failure line.
Verification state: `repo cargo ... test -p semio-framework-repo-test-runner --lib verdicts` queued behind capacity (log 🗑️generated/fs/cargo.log); TS retry loop `fs-ts-retry.sh` every 5 min (status 🗑️generated/fs/ts-retry.status); attempt 1 failed on a peer breakage (`restampConcurrentPointerV1` export missing in caching/bootstrap/dependencies/concurrent/storage).

## Update 3 (TS run, 04:04)
Attempt 2 of the TS suite ran: 18 pass, 3 fail (snapshot of the 04:04 live tree, before the fix below). Failures: (a) mine: the `split` verdict threw its typed message (`notRun`/`unmatched`) but the catch never printed it because `ownVerdict` was already set; fixed in `⌨️command/🟦️.ts` (prints it when the verdict is `split`); (b) two pre-existing environment failures, `repo tools exec --light rustup -- which cargo` exits 143 (warden SIGTERM) in the manifest-comparison tests, unrelated to this lane. The new resolution and first-failure tests were in the 18 passing or not individually listed as failing. Re-run pending (retry loop continues). Cargo twin still compiling in the queue (reached compile stage).

## Update 4 (final verification, 04:11)
- Rust twin: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-test-runner --lib verdicts` exit 0, `standalone_verdicts_require_the_requested_harness ... ok` (includes the new `unmatched` assertion).
- TS suite attempt 3: 19 pass, 2 fail. All of this lane's tests pass (unmatched, resolution vectors + Python oracle, listing arguments, command resolution, ambiguity, first-failure line). The 2 failures are the pre-existing manifest-comparison tests whose helper `repo tools exec --light rustup -- which cargo` is SIGTERMed by the host warden (exit 143); not caused by this lane. Retry loop stopped (it can never go fully green until that tool exec survives the warden).
- Not done: nested-workspace crates in name/file queries; Rust command twin (`⌨️command/🦀️.rs`) has no resolution/first-failure line.

## Update 5 (coordinator round 3; edit freeze 05:00 observed, no further edits under repo/)
Written:
- Rust command twin `test-rust/⌨️command/🦀️.rs`: bare-name/file resolution via `--list`, typed `noMatch`/`ambiguous` (en+de), first-failure line (run-record `first_failure`/`failure_text`), nested workspaces described via `--manifest-path`. Planner `test-rust/🦀️.rs`: `Listed`, `Refusal`, `is_file`, `is_qualified`, `list_arguments`, `listing`, `resolve`, `declared_crates`, `file_workspace`, `Package.directory/knows`; parity tests in `🧪️tests/🦀️.rs` over the shared fixture (`resolutions`, `declarations`, `fileWorkspaces`).
- Nested workspaces (TS+Rust): from the root manifest `[workspace] exclude` entries (declared, no tree walk) and from the ancestors of a file; `rustReadCratesV1` is no longer used by test-rust. Bare names search the root workspace plus nested workspaces pulled in by other paths in the same call (a bare name alone cannot say which nested workspace).
Verified:
- TS suite after the LW warden fix (ts-5.log, 04:5x): 21 pass, 1 fail; the 2 manifest tests no longer die with 143. The 1 failure was mine (new `directory` field broke a strict `toEqual`); test adjusted (`ts-6.log` rerun pending at freeze time).
- Python oracle agrees with all new vector rows (resolutions, declarations, fileWorkspaces).
NOT verified: Rust planner + command twin (`cargo-2.log`: `-p semio-framework-repo-test-runner -p semio-framework-repo-cli --lib test_rust`) still compiling at 04:59; no compile or test result yet. Edit freeze means any compile fix must wait for INSTALL LANDED.

## Update 6 (ts-6.log, 05:0x)
TS suite with the adjusted manifest test: 21 pass, 1 fail. The failing one is again `packages are read from their manifests...` with `repo tools exec --light rustup -- which cargo` exit 143 (the warden still killed it on this run; the 04:5x run passed that call), not an assertion on `directory`. All tests written by this lane pass. Rust planner/command twin: `cargo-2.log` still compiling dependencies; result pending (see below if appended).

## Update 7 (cargo-2.log, exit 0)
`repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-test-runner -p semio-framework-repo-cli --lib test_rust`: exit 0. test-runner: 8 passed (incl. `resolutions_match_the_shared_vectors`, `declarations_and_file_workspaces_match_the_shared_vectors`, `the_listing_run_builds_only_the_owners_of_files`, `standalone_verdicts_require_the_requested_harness`); the CLI crate with the command twin compiled (its lib has no test_rust tests, 0 run). Rust parity with the shared fixture is verified. The command twin's runtime path (list run, first-failure print) is compiled but not exercised end to end.
Open: apply LW's `test-rust-no-wall-clock.diff` to `🧪️tests/🟦️.ts` after INSTALL LANDED (freeze), rerun TS suite to green.

## Final (after INSTALL LANDED 80beca077db0, 05:57)
- Applied LW's patch to `🦀️test-rust/🧪️tests/🟦️.ts` (both wall-clock `timeout:10000` removed, signal added to the assertion messages).
- `repo test-file .../🦀️test-rust/🧪️tests/🟦️.ts` (ts-7.log): 22 pass, 0 fail, exit 0. Includes all manifest tests (no 143), unmatched, resolution vectors + Python oracle, listing arguments, nested-workspace declarations, command resolution/ambiguity/first-failure.
- Rust: `cargo-2.log` exit 0, 8 passed (parity over the shared fixture for resolutions, declarations, file workspaces, listing arguments, verdicts incl. `unmatched`); CLI crate with the command twin compiles.
- Remaining limits: bare names search the root workspace plus nested workspaces pulled in by the other paths of the same call; the Rust command twin's runtime path (list run, first-failure print) is compiled but not exercised end to end.

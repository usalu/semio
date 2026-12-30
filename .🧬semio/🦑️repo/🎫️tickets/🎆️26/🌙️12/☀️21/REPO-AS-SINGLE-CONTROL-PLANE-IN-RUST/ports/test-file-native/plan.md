# 🦀️ Native `repo test-file` for Rust test files

## Route today
`test_file_plan::try_run` (repo-cli) serves only `--dry-run`/`--affected`/empty selections. Every execution goes: Bun door → prerequisites → root source snapshot → kernel → capacity grant (`test-file`, nested-cargo floor, 900 s bound) → scheduler → `repo cargo … test … --message-format=json-render-diagnostics` with the phase worker (`🏃️run/🦀️cargo-phases`) → row, JSON verdict, exit code.

## Native route (new module `🔬️test-file/🏃️native`)
1. Plan: `direct_test_file::direct_plan` with `--dry-run --json` (the only planner).
2. Eligibility (else the command takes today's route unchanged): one `.rs` operand; options only `--json`, `--bail`, `--language`; one `cargo` route; no nested-run/snapshot marker; no explicit snapshot request; offload not `always`; no extra need (policy `needs.files`/`needs.sources`); not under a provider root; owning project's `test` target has no prerequisite tasks.
3. Grant: the native gate (`direct_grant::held`), `test-file` operation, nested-cargo floor, `capacityWaitMs` bound, learned class `test-file:cargo-test`. No grant in time → row `not-run`, exit 3.
4. Cargo: the existing `repo cargo` verb as the one child, with the planned arguments; phase deadlines and counts by the existing `cargo_phases::Phases`; live output to stderr without Cargo's JSON messages.
5. Run record (`Run::start_build`), result document of the existing schema, `SEMIO_TEST_FILE_RESULT`, texts of the existing catalogue (EN/DE), exit 0/1/2/3/130.

## Same as the TypeScript route
Plan and refusals, cargo argument list, grant operation and floor, wait bound, phase budgets with the host stretch, counts, "ran nothing" fails, failing-test names, result schema, exit codes, cancellation.

## Sources that change during a run (live tree)
Cargo's artifact messages name every unit of the checkout; after the run its dep-info (plus root source, manifest and the test file) is read and every authored file whose change time is later than the start of the run is named, in both languages, in the run record and in `changedSources`. A passing row with such a file is `incomplete` (exit 3), never green. A unit whose dep-info cannot be read, or a green run that reported no unit, counts the same way. The change time covers the whole interval, so no digest snapshot before the compile is needed.

## What a person loses compared with today (first version)
- **Root source snapshot**: the run uses the live tree; a concurrent edit costs a rerun (reported, see above) instead of being invisible.
- **Automatic remote offload**: a test never moves to another machine by itself. `--remote-only` and `SEMIO_TEST_FILE_OFFLOAD=always` are not served natively: they keep today's route and behave as before.
- **Joining of identical runs**: two agents testing the same file both run it (one after the other when the grant or Cargo's lock makes them). No flag asks for joining. Second step: join by the run fingerprint; worth it on a 16 GB machine.
- **Scheduler lane**: no `scheduler status` entry and no `--prioritize` for this run; it still holds a machine grant.
- **Tool provisioning**: a missing Rust toolchain is `repo cargo`'s own refusal instead of being installed first. A file that declares needs beyond Rust, has a provider or has `test` prerequisites keeps today's route.
- **Learning**: the learned peak class is `test-file:cargo-test` as before.

No flag is silently ignored: every option other than `--json`, `--bail`, `--language` keeps today's route.

## Also unlike `test-rust`
The operand is a file (the planner decides the target), one grant around the run, the TypeScript result document.

## Wiring
`wire.py` (this folder) applies the exact replacements to existing files after "install captured"; `--check` only reports whether they still apply.

## Proof
`🏃️native/🧪️tests/🔣️cases.json` (arguments, eligibility, needs, prerequisites, dep-info, units, runs: passing, failing, compile error, ran nothing, source changed, cancelled, no memory), read by the Rust tests and by the TypeScript oracle `🏃️native/🧪️tests/🟦️.ts` (today's argument parser, failure parser, result assembly, renderer and result schema). After wiring: missing file, cancellation, and old/new exit code and run record on real files, timed.

Open until measured: whether dep-info paths resolve as assumed on a real run.

## Second patch: joining identical runs (`join/join.py`, after `wire.py`)
Reuses the serial lane of the command (`direct_lane::hold`: scheduler key, shared task log, resubmission when the leader is cancelled or dies) and the leader's run record, which is that log. Key: command words `test-file <file>` plus a fingerprint of the planned arguments, the build environment and size and change time of the module's sources. Sources outside the module are covered by the leader's own check: it publishes a result as shareable only when nothing it compiled changed during its run, so a follower that arrived inside that run saw the same sources. The follower waits without holding a grant. A result without a clean verdict (no grant, moved sources, nothing published) is taken over: the follower runs the file.

## Comparison (`compare.py`)
Missing-file cases (`binary-cases.json`), then three real Rust test files on the old route (`SEMIO_SOURCE_SNAPSHOT_MODE=on`, today's default behaviour) and the native route: exit code, status, passed and failed, seconds. `--warm` compiles both routes before measuring.

## Known red until wired
The TypeScript oracle fails one test ("failing tests, result status and rendering agree…") on `changedSources`: the result schema gets that property from `wire.py`. 2 pass, 1 fail is the expected state before turn 6.

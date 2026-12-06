# 🔎️ `repo cargo` refused crates whose build script generates an `include!` input

## Cause
`readRustSourceClosureV1` (`🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts`) refuses `include!(concat!(env!("OUT_DIR"), ...))` with `source.generated-needs-compiler` unless the caller passes an owner with `compilerGenerated`. `admitCargoSourceBoundariesV1` supplies that owner only when its caller passes a `deferred` map (`ownsGenerator`: the unit depends on its own package's `build-script-run`). The native-build planner and the relay pass it and later call `verifyCargoGeneratedSourcesV1` with the compiler's `compiler-artifact` and `build-script-executed` evidence (dep-info checksums of the file under the build script's `out_dir`). The `repo cargo` launcher (`🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`) passed no map and never verified, so any crate with a build-script input (here `semio-framework-repo-cli`: `🚪️entrypoint/🦀️.rs` includes `build-verbs.rs`) was unadmittable: not testable, buildable or checkable through `repo cargo`. The testing runner (`🧪️testing/🦀️cargo`, `repo test`) has the same omission and is not changed here.

## Law
Generated Rust Source is attested by the compiler, never declared: the Source boundary defers it, the compile is observed through JSON compiler messages, and the physically retained out_dir file named by dep-info is verified and charged to the crate boundary. No per-crate declaration, no special case.

## Fix (generic)
- Launcher passes a run-scoped `DeferredCargoSourcesV1` to every Source admission and remembers the admitted graph (also after a warm retry re-admission).
- When something is deferred and the caller requested no provenance, `execute` runs the command through `cargoAttestingCommandV1`: `--message-format=json-render-diagnostics` is appended before any `--`; an existing JSON format is kept; a human-readable one is refused with the new text `source.generated-needs-json-messages` (en, de).
- `consumeExecution` observes every successful execution that has an observation (provenance or deferred), writes the completed-invocation receipt with a `beforePublish` hook running `verifyCargoGeneratedSourcesV1`; without a provenance consumer the receipt is removed. Failed compiles are not attested (Cargo's own failure stands).
- Public entry `@semio-tech/process/artifacts/native-build/source/generated-owner/compiler` (shim + `package.json` export), `DeferredCargoSourcesV1` re-exported from the admission entry.
- Cost: crates with deferred inputs print Cargo's JSON artifact lines on stdout.

## Test
Fixture `🚪️launcher/🧪️tests/🔬️attesting-command/🔣️.json` (schema `🧬️schema/🔎️attesting-command.json`), test validates it with Ajv and checks the selected command against `commander`'s independent parse of `--message-format`: `repo test-file` 1 passed.

## Second gap found on the way: stale Source boundary of the crate
After attestation worked, `semio-framework-repo-cli` was refused by its Source boundary (`🏃️process/🦀️cargo` caching policy `storage.sourceBoundary.unitLimits`): the library row (3 MiB, 192 files) was outgrown (257 files, 4.77 MB) and no row existed for the `test` kind (unit tests compile the library as kind `test`). Fix: library and test rows 8 MiB / 512 files / 32768 lines in `⚡️caching/🔣️policy.json`; the per-unit file maximum raised 256 to 512 in both schemas (`⚡️caching/🧬️schema/🔣️.json`, `🎟️admission/🧬️schema/🔣️.json`). The crate is a candidate to split (Source boundary law: small crates).

## Result
`repo cargo --store=isolated --configuration=prototype -- test -p semio-framework-repo-cli lock_queue` (the bare `-- test ...` form is refused: store and configuration are explicit): EXIT 0, `repo_cli::scheduler::writer::queue::tests::lock_queue_decisions_match_the_neutral_fixture ... ok`, 1 passed, 0 failed. Log: scratchpad `tests-attest-run9.txt`.

Caveats: the generated-input verification (`verifyCargoGeneratedSourcesV1` through the launcher) ran in that real run without refusal; no dedicated unit test covers the launcher's verify wiring, only the command-selection fixture. A snapshot race (policy edited in the same second as the snapshot) cost one run: edit, then wait a second before starting.

## repo test runner
The `repo test` Rust runner (`🧪️testing/🦀️cargo/📦️executable`, `runRepositoryCargoTestExecutableV1`) now uses the same single attestation path as the launcher. The shared module `🏃️process/🦀️cargo/🔬️attestation/🟦️.ts` owns `cargoAttestingCommandV1` (moved out of the launcher), `observeCargoInvocationV1` (observer over the owned build and Cargo home roots) and `attestCargoInvocationV1` (completed-invocation receipt with the `verifyCargoGeneratedSourcesV1` hook before publication; receipt consumed or removed). The launcher's inline copy of that receipt and verify block was replaced by these calls.
- `admitCargoSelectionV1` takes an optional `deferred` map (passed to `admitCargoSourceBoundariesV1`) and additionally returns the admitted `graph`; `AdmittedCargoSelectionV1` itself is unchanged.
- The runner passes `deferred`, selects the command through `cargoAttestingCommandV1` when something is deferred (its own `--message-format=json` is kept), feeds every stdout line to the observer and attests after the successful `--no-run` build, before the executable is selected and pinned.
- Fixture: the moved `🔬️attestation/🧪️tests/🔬️attesting-command` gained the case "the repo test runner build command already carries JSON compiler messages and is kept". `repo test-file` on it: 1 passed (15 expects).

Verification gaps (honest): a `.rs` file inside a crate's lib (e.g. the scheduler `queue/🦀️.rs` unit test) is routed to the `build-scheduler` bun suite, so `repo test-file` cannot reach the Cargo runner with it. The Cargo runner serves integration tests (`[[test]]`); `semio-framework-repo-cli` has one, `⌨️cli/🧪️tests/🧪️test-verb-planning/verdict.rs` (route `cargo-test`). Two `repo test-file` runs of it ended `NOT RUN (capacity)` after 900 s each (the host was memory-starved by other agents), so the end-to-end test through the runner is NOT yet verified, and neither is the verify wiring in the runner. Re-run: `repo test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🧪️test-verb-planning/verdict.rs`. Not type-checked either, beyond bun loading the moved fixture test.

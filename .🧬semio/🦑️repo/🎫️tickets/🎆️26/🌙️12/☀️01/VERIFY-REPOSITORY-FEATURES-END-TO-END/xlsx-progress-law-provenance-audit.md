# XLSX Progress Law and Live Build Provenance

## Current managed runs

The authoritative `🗑️generated/xlsx-mounted-base-fresh-dec02.log` is still in Cargo compilation; its last sampled status had `source.served` running beyond 4,175 seconds, and it has no test result. The executing compiler paths use `/Users/ueli/.l/3f08/s/repo-3`. At this audit, its worksheet unit-test source SHA-256 prefix was `dc0401b62b9ba101` and did **not** contain `worksheet_progress_renders_exact_cancellation_identity`; live source was `29086f42bdfa05d3` and did. The same lane's main renderer and grid JSON fixture also differed from live, while the Base Cargo manifest matched. This is a direct point-in-time comparison of the active lane, not proof why or when each difference arose. The currently running `--test mounted_store` target also selects a separate integration test, so even its success cannot run the new `--lib` law or prove current progress rendering.

The Office retry's `🗑️generated/xlsx-office-durable-retry-dec02.log` ended at descriptor-emitter prerequisite retention with `Retained compiler destination identity changed`; `xlsx-office-durable-retry-dec02-replay.log` reports iteration status 1. Its source admission reached 511/511 for that prerequisite, then Cargo, provenance, stage and custody phases were reported; no published Office witness or browser result followed. In `🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️snapshot/🟦️.ts:33`, the exact error covers a non-regular/symlink/multiple-link destination or mismatch of a previously recorded device, inode, size, mode, mtime or ctime. The observed message does not identify the path or which condition failed, and does not establish a source-content mismatch or a cause. The wrapper exits before publication check and browser replay when iteration fails.

## Focused current-source law

The Base manifest names package `semio-s-artifact-stdio-xlsx-base` and library `📦️packages/🦀️rust/🦀️.rs`; that library includes `✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`, which registers its unit-test module at `:170–172`. The targeted existing managed command is:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-xlsx-base --lib worksheet_progress_renders_exact_cancellation_identity
```

Run only after current resource pressure allows it; verify its captured manifest, main renderer, test source and JSON fixture against the intended live revision. A positive filtered test count and passing result are necessary: Cargo's success with zero selected tests is not proof. This law exercises shared progress-control construction and exact cancellation argument text; it does not dispatch a mounted operation or prove paid lookup, Store issuer custody or cancellation.

## API and compiler review

The current `ArtifactOperationProgress` has the nine fields supplied by the law: tool, actor, app instance, optional window, operation ID, generation, localized label, completed units and cancelling; `semio_plugin` publicly reexports it. `with_operation_progress` takes `BuiltNode`, a slice of that type, controller `&str` and `Locale`, returning `UiAssemblyResult<BuiltNode>`. `ActionBinding` contains `Trigger`, `ActionId`, and `Option<UiValue>`. `UiValue::Number` is `f64`, while `UiMap::iter()` yields owned `(UiText, UiValue)` pairs; the existing `argument_number` match therefore returns `f64`, not `&f64`. `BuiltChildren` supports borrowed iteration and `observe_and_retire_fixture_tree` projects `&BuiltNode`. The fixture's max-u64 operation and above-2^53 generation remain `serde_json` u64 values and are compared as exact hex text in cancel arguments, not through the displayed f64 progress value.

These reviewed shapes do not establish a concrete compiler error in the new law. The exact focused test has not compiled or run; syntax parsing is not type checking and unrelated errors can still appear in the Base library closure. Earlier 33-versus-32 source-boundary failures were for older captured Base arrangements, and the previous target-discovery failure was for a different captured manifest; neither is evidence of a current Rust compile error in this law. No managed build or product write was initiated for this audit.

## Current Office, Hub and progress-law checkpoint

The active Office diagnostics retry has passed the host descriptor compiler stage/custody/consume and is in the guest pass after the separately recorded held-lane source mismatch and retry. The latest sampled `xlsx-office-retention-diagnostics-dec02.log` heartbeat was 428 compiled, 1,004 reused, one local unit running and 0/1 components staged at 34.6 minutes. The earlier `staged 1 deliverable` is the host compiler prerequisite, not the Office component core. There is no guest component stage, transpile, linked published core, or replay result in this sampled log; the paired replay log is empty. The sampled visible log contains warnings and warning-context source snippets containing `error:` tokens, but no `error[...]` or `could not compile`; this does not prove that suppressed compiler diagnostics are error-free or that the still-running pass will succeed.

The sealed Hub log `hub-xlsx-auth-release-sealed-dec02.log` remains in `source.served` while `nx:graph-publication` replays the existing native journal, with the latest sampled replay progress 132,174 / 640 in the tool's resource string and a 2,210-second heartbeat. No terminal matrix result was observed. The two numbers are reported exactly as the resource string, without assuming their unit meanings.

The focused native progress-law run `xlsx-worksheet-progress-native-dec02.log` states it captured snapshot `sha256:d9df063a2f44` and compiles through `/Users/ueli/.l/3f08/s/repo-3`. At this audit, the law source present there contained `worksheet_progress_renders_exact_cancellation_identity` and matched the live source SHA-256 `29086f42bdfa05d38cea7d087ebbaf15ce98b4785a00e870e09bcb8a33e12f6d`; the editor renderer source matched `3fc07b6f1927e2872782ec0d3b9d609f288b0f224a4781c7e38ed16eef6cde63`, and the Base Cargo manifest matched `c3f30d8235cdc19882a7888bd217c15631cea3c2cbeb815c6d83154b552d716a`. These are point-in-time disk comparisons, not a completed compiler-source receipt or full closure proof. The test is still compiling; no test result or positive selected-test count is available. The visible `rustc --explain E0133` line follows unsafe-operation warning context and a Cargo `generated 15 warnings` summary, not an observed terminal compiler error.

No build was started, restarted or stopped for this checkpoint.

## Base progress run exit 101: surviving evidence

The owner reports managed run 4516 exited 101 after its generated log was unlinked. The prior visible checkpoint recorded only warnings and an active test compilation, not a terminal diagnostic. A read-only check of the matching managed Cargo lane `.cache/b/r/m/u/l/pfaf3df/lane.json` finds the Base package, session and lane identity; `lane.builds`, `.cargo-store.json` and size metadata do not contain a compiler or test outcome. Its `z/semio_plugin_instance_dispatch-34cde73e7e8b5051.long-type-3460697758781291615.txt` contains only a Rust closure type at typed-command line 215. It has no diagnostic level, error text or recorded association with the terminal failure; do not infer a cause from it. The previously located retained `cargo-artifacts-IeJnU5.log` is an Office descriptor prerequisite, not this run. The inspected native test-evidence cache had no identified current result for 4516. No authoritative compiler error, failing test assertion or positive selected-test count was recovered.

Exit 101 alone does not distinguish compilation failure, a failed test or another Cargo failure. The lowest-scope faithful reproduction, after capacity permits, is the original managed command:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-xlsx-base --lib worksheet_progress_renders_exact_cancellation_identity
```

Preserve its full managed output and final status under the ticket generated folder with a lifecycle independent of any concurrent cleanup. Confirm it captures the intended source: the old run reported `d9df063a2f44` and the earlier point-in-time audit records the law, renderer and manifest hashes, but that is not a full closure receipt and the shared snapshot path can later change. If exact old-source reproduction cannot be proved, report the new captured generation and compare the relevant renderer, law, fixture, manifests and compiler source receipt rather than claiming the original failure was reproduced. A passing run requires a positive selected-test count; use the actual emitted diagnostic to choose a fix. No reproduction or build was launched by this audit.

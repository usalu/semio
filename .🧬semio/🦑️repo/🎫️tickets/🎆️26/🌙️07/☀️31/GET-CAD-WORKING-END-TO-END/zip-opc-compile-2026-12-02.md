# ZIP OPC List Delta Compilation

The settled-custody build reports four missing `Parts::stage_modifications` methods through the common stdio macro. The current actual `semio-os-list-delta` source defines this method in `🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs`, and the stdio macro delegates to it. Its sparse path retains list positions, validates targets and stable identities, and reports positional edits to the full commit path. Existing focused tests cover sparse modifications, refusal, and relocation fallback in the list-delta unit suite.

The failed log shows the owner compiled at line 60154, the later macro at line 98663, and ZIP OPC at line 103601. The shared source changed during that long build; the current method and macro are compatible, so changing callers or adding a compatibility layer would be incorrect. A fresh incremental retry against a consistent current snapshot is required to verify compilation. No product file was edited in this investigation.

## Current Native Verification

The current native ZIP OPC product library built successfully in the warmed `cad-test` cache under a 1536 MiB, one-CPU repository capacity grant (`cargo exit 0`, 2m09s). This verifies that all four previous `stage_modifications` compilation failures are absent in a consistent current build.

The separately attempted `--lib` test did not run: eleven test-only compilation errors remain. One is a missing `ColdMutationDiff` trait import in the OPC diff test; ten arise in the retained OPC fixture from superseded source admission, cursor, and retirement APIs. The actual tests therefore have no current passing or failing runtime verdict. No product or test files were edited.

## Current Test Migration

The OPC diff test imports the `ColdMutationDiff` trait. The retained OPC fixture now admits its actual owned source in paid stages, drives its bounded copy through original effect replies, and closes the completed and interrupted cursors, copied owner, original source, and fixture caller through their real retirement paths. The interruption is selected after a real retained allocation, preserving the multi-turn cancellation and nonzero progress checks. Original materialization, cancellation, ordering, and exact package comparisons remain in force.

The full current OPC library suite passed: 32 tests, zero failures, using the warmed native cache and a 1536 MiB, one-CPU repository capacity grant. It includes independent ZIP reader comparisons and all four OPC diff laws. No product or manifest files were changed.

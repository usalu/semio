# Store-slot Panic Trace — 2026-12-01

## Historical evidence

The genesis sweep report records the literal “live original Store slot remains allocated” during store close in one or more tests, but does not name those tests or retain a stack. It explicitly says its genesis logs were deleted. A search of retained ticket generated .log, .txt and .jsonl files (files up to 50 MB) found no occurrence of that literal. The Restock cancellation audit reports that a previous exhaustive loop constructed multiple live apps in one test and hit the same failure; the old loop has since been replaced by cancel_after_worker_completion_before_publication_wins, which constructs one app. The report does not establish a precise historical iteration or stack. The separate current retained_example_load_publishes_authored_stock_and_closes_exact_owners loops over two examples sequentially, explicitly closes each app, and tests close_terminal_is_empty. It is a useful similar scenario, but the evidence does not identify it as the historical failing test.

## Current code

OriginalStoreSlot owns a per-instance Option<Box<ArtifactStore>>. box_close_step takes that Option only after its store reports terminal-empty, and Deref/DerefMut produce the literal when the Option is already empty. Therefore the exact panic proves a dereference of an empty slot, not which store, caller, or why it was empty. It does not prove a global or inter-instance leak.

Current close_rung selects ReservedCommit and ToolOverlay ahead of OwnedStores; the candidate dereferences in instance/📥️staging/🔒️close-ladder/🦀️.rs:69,147 and instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs:255,262 cannot be blamed from ordering alone. Since the ladder is re-evaluated, a previously empty earlier rung could theoretically gain work after release, but no current transition establishing this has been found. A wrong-rung fix or terminal_is_empty guard is not justified without the backtrace and an ownership analysis.

## Small test and next step

The existing editor_store_slot target in semio-s-artifact-sourcing-curation-editor-tests isolates three close/drop/remount laws from the full editor_app binary, although it still compiles the sourcing app dependency graph. From the curation workspace, once admitted, run with RUST_BACKTRACE=1:

    repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-sourcing-curation-editor-tests --test editor_store_slot -- --test-threads=1 --nocapture

This is a candidate reproducer, not a confirmed reproduction; it does not dispatch Restock or keep multiple app instances alive together. A pass cannot exonerate the old Restock cancellation scenario. For that specific boundary, the current one-app cancel_after_worker_completion_before_publication_wins is in editor_commands, but the former multi-app loop is no longer present. Reconstruct the original exact loop only from reliable historical evidence, or write a focused multi-live-app/operation law based on the observed panic and record its full backtrace; do not claim a close-order cause until reproduced. No build was run. The latest retained store-slot-12.log ended while waiting for capacity with SIGTERM, before executing tests.

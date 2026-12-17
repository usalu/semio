# heap2d report

## Task 2 (done): 3D testkit accepts both load variants
`3d/.../✏️editor/🧪️tests/🧰️context/🎛️settle-and-dispatch-drivers/🦀️.rs`: new `whole_document_pack(&Effect)` matches `LoadDocument` and `LoadOperationDocument`; `loads_in` and `imported_projection` use it. `semio-s-artifact-puzzle-3d-editor --test editor-defects`: 53 passed, 0 failed (`T/🗑️generated/heap2d/d3.log`).

## Task 1 (partly done): original_node_emission heap law, still red

### Bisect (all runs: same test, `T/🗑️generated/heap2d/`)
- Current tree: observed (87461..91541, 48384..50416) vs paid (59607, 34179). Observed drifts with other lanes' edits; paid is constant.
- s-diff `ColdMutationDiff::apply` swapped back to the old clone-based body (`old-body*.log`): 91980/50855 vs 91541/50416 with the new body. The s-diff lane is NOT the cause (new body is even slightly cheaper).
- 2D snapshot caching: tracing showed no `value()`, `entity_index`, board projection or catalog derivation inside the failing turn; only `forget_derived` (328 bytes). Not the cause.
- s3d-gate pump change: not the divergence either; the failing turn is an apply turn in stage Publishing.

### Root cause
Unpaid heap in the first publication turn. The 2D kit preparation `Puzzle2dArtifactStorePreparation::advance` (`2d/.../✏️editor/🧰️kit/🦀️.rs`) runs `inverse` + `apply_diff_cold` (phase 0) and `prepare_one_item` (phase 1) and reports `RetainedCloneProgress::default()`, so ~14K of real heap is never posted. The kit is unchanged against HEAD; the 3D kit has the same pattern.

### Fix applied (2D kit, document preparation only)
Phase 0 and phase 1 run inside `semio_framework_trace::observe_heap_allocations_on_this_thread` and return the measured `requested`/`released` bytes as `retained_capacity_bytes`/`released_bytes` of the step progress. Effect: publication turn 0 now passes (paid grew 59607 to 73182 for the apply phase), and the law then fails in turn 1. In production the observer is a no-op (HeapWitness is test-only), so nothing changes there.

### Remaining blocker (framework, not 2D; needs another lane or a decision)
Publication turn 1 observes 2073671/2018694 vs paid 16608/24360. Allocation trace (131072-byte deflate buffers): `flush_announcements` in `mounted-run-and-pump/🦀️.rs` (~line 329) encodes the InteractionState `StoreLog::operation_envelopes` (pack + deflate) outside any retained loan, so its heap is never posted. `flush_announcements` exists at HEAD. Fix options: pay it (the flush is async, so a sync observer cannot wrap it; the announcement encoder needs a funded effect), or exclude the interaction-store flush from the law. I did not edit that shared framework file.
The 2D lib therefore is NOT 120/120: 119 pass, this one fails (last measured on turn 1).

### Process notes
Temporary tracing (allocation tap in the emission test, eprintln in the snapshot authority) was removed; test file, snapshot authority, board-projection and diff file verified identical to their pre-trace copies (`*.orig.rs`, `diff.new.rs`).

## Files changed
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️context/🎛️settle-and-dispatch-drivers/🦀️.rs`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs`

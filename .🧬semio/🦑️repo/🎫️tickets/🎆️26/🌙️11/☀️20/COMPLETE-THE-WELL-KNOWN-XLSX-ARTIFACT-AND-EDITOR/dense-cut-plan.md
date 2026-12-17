# Dense Cut Plan

The scalar removal path drops a bare row only when it has one child, its name and attributes are canonical, and its successor row is absent or explicit. It anchors a following implicit cell before removing a cell. It materializes shared-formula dependents when removing a shared master. Styled cells are rebuilt as Empty; unstyled cells are removed. A bulk route must reproduce these effects or defer unsupported groups to the existing scalar route. Array groups remain handled as a whole by ReplaceArrayCells.

A separate typed mutation needs bounded sorted unique coordinates, exact inverse nodes and placements, revision validation, and an XML diff that preserves unrelated extension nodes. Reusing ReplaceCells unchanged cannot restore cells and rows removed during clearing. Use the existing MAX_INSERTED_CELLS bound and append dependent recalculation once after all planned operations.

The neutral fixture `✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/dense-cut.json` and focused test `✏️editor/📋️clipboard/🧪️tests/🔬️unit/dense-cut.rs` specify one clear plus one recalculation and validate output with calamine and exact undo. The test is registered; the native build queue is occupied. Additional cases must cover styled and empty nodes, extension children, implicit positions, shared and array formulas, sparse rows, and inverse redo/reopen.

## Sparse Planner Increment

`worksheet-cells/clear.rs` plans bounded clear patches on strictly ordered explicit rows and cells, rejecting array and special-formula targets. It preserves styled nodes and non-cell children, drops only eligible bare rows, and returns an inverse diff and after address. Tests exercise bare-row removal, exact inverse, styled nodes, implicit references, special formulas and invalid coordinates, with coordinates in a language-neutral disk fixture. The public mutation revalidates the serialized inverse by replaying the clear.

The requested Rust test run did not reach compilation: Cargo reports the workspace member `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/📦️packages/🦀️rust/Cargo.toml` is missing.

## Public Route

`ClearCells` carries ordered coordinates and an optional inverse document with its original revision. The inverse candidate is reapplied to the current worksheet and cleared again; admission requires the exact canonical inverse and the current worksheet revision, preventing unrelated XML changes. Clipboard clearing batches eligible occupied cells at the existing insertion bound and uses scalar planning for rejected batches, then performs the existing single recalculation pass. The independent grid oracle and mutation catalogue include clear.

The focused clipboard test compares scalar and batch snapshots, checks serialized values with calamine, checks exact undo and inverse text/binary wire round trips, and rejects a tampered inverse. The source budget check puts the mutations library at 32 files and 261,966 bytes; the unrelated base-model library is above its line budget. The nested worksheet test was stopped by the host memory warden before compilation; the admitted clipboard run is queued for memory.

The mounted `dense_cut.rs` regression uses the existing 512-cell neutral workload and the registered selection and Cut actions. It checks the copied fragment, Calamine vacancies and dependent cache, exact undo/redo, and archive reopen. It is not yet run.

The admitted `clipboard-current` build was blocked before XLSX compilation by E0502 in `semio-s-artifact-stdio-zip-opc`; the owning agent was notified.

Clipboard suite compiled and ran 43 tests: both dense-cut tests passed; the only failure was an older assertion expecting three scalar operations. That assertion now requires one ClearCells and one recalculation; rerun remains pending. The initial component compile failed on missing taxonomy metadata, since added.

Mounted dense Cut compiled and executed, but the initial test inspected clipboard effects before settling the deferred operation and failed at that assertion. The test now inspects the settled receipt as well. A sequential planner, clipboard and mounted rerun is queued.

After the missing metadata was fixed, the sequential rerun was admitted, but all three checks were blocked before XLSX by DSL E0308. A second admitted rerun after its fix failed all three before XLSX on DSL E0599: `OriginalPackValueReceiving<DslValue>` lacks the newly required `OpBinaryReceiving` trait bounds in `pack-value/🏷️tagged/🦀️.rs`. The root agent was notified.

Warm rerun: `worksheet-clear` passed (8 passed, 0 failed). Clipboard and mounted checks follow in the same runner.

Warm rerun `clipboard-current` passed: 46 passed, 0 failed. The mounted check is still running.

Final coordinated warm rerun passed: `worksheet-clear` 8 passed / 0 failed; `clipboard-current` 46 passed / 0 failed; `mounted-dense-cut` 1 passed / 0 failed. The mounted check verified the native packet, 512 cleared cells and dependent cache with Calamine, exact undo/redo and archive reopen.

The coordinated macOS run passed all eight worksheet clear laws, all 46 clipboard laws, and the mounted dense Cut law. The mounted copy wrote the native clipboard packet, cleared 512 cells in one history edit, and recalculated the dependent cache. Calamine verified every cleared position and the dependent formula. Exact undo and redo also passed after reopening the archive.

The exhaustive case run completed all 104 phases. Its existing 50 scenarios retained semantic parity. The two new ClearCells subjects failed before execution because the witness explicitly passed a null restore while the canonical mutation wire omits that optional field. The independent oracles passed both scenarios. The examples now omit the field, matching the exact native wire shape. A targeted rerun is in progress.

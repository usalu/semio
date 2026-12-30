# Stock CSV retained export investigation

- The Pool control dispatches exportStockCsv. Its synchronous command handler refuses sourcing.transfer.view; the live retained command module lists no transfer factory or transfer tool proof. The transfer-work module exists on disk but is not declared by that module.
- The obsolete TransferWork implementation materializes stock_of, clones rows into a vector and later invokes legacy ExportRun. It checkpoints only a step count. It is not a suitable governed source entry.
- StockCsvRun is an isolated resumable composer: it borrows snapshot-owned stock_extra and curated rows, pins snapshot identity and module fingerprints, streams localized CSV and notices to an original admitted output queue, handles sorting, replay and retirement, and requests revision-bound measurements. Its only end-to-end unit case supplies unavailable geometry. It has no production caller.
- The complete stock is in snapshot-owned stock_extra; stock_of reconstitutes a cloned vector from it. Export should consume the borrowed records directly.
- request_stock_measures forwards to geometry_cache::measured_for. On a miss, held fingerprints all values, holds owned object IDs and clones the contributed definition and converted givens into cache collections. Those allocations and retained ownership are outside the composer StepContext; calling it directly is not a funded measurement producer. It also requires geometry advancement while Pending. Treating every row as unavailable would lose supported measurements.

## Required source entry

Register a dedicated stock CSV tool proof and factory only together with a real end-to-end original-owner job. Admit the original output chunks and source/snapshot identity under the caller grant; capture locale and the Pool name sort; drive StockCsvRun with its own progress, checkpoint/replay and retirement demands; deliver the download host effect; ensure cancellation and complete close. Supply a resumable funded geometry measurement producer bound to the exact snapshot, row and module fingerprint; preserve Pending, Stopped, Unavailable and Known distinctions. Integrate with the current source-envelope and proof contracts rather than reviving the ungoverned TransferWork. Test real dispatch through factory, supported and unavailable stock, localized CSV against an independent parser, sort/count/value semantics, replay, source change, cancellation and ownership retirement.

Until that producer exists, a useful independent source slice is to author the tool proof/factory and output owner wiring behind tests with a deterministic injected funded measurement authority, without registering the UI-reachable action. The production registration must wait for supported geometry to be provided faithfully.

The current retained work interface exposes the source adapter directly: input.snapshot_read.validate_current(input.snapshot, cx) checks original issuer read custody, physical source binding, operation generation and canonical revision. input.operation.canonical_base_revision supplies the 32-byte snapshot identity. ArtifactCommandWork also supplies receive_original_output_chunks, work_demands, CompleteDownload and funded close callbacks.

## Authored source adapter

StockCsvRun now has original-read entry points for advancement and measurement requests. Each validates the actual snapshot against issuer custody, operation and physical caller before borrowing stock_extra and curated, and binds the captured canonical revision. It passes through caller-supplied measurements only. The focused in-file tests exercise original pointer identity and revision, a different snapshot, live issuer change, stale operation, and absent custody.

Verification: repo test-file --dry-run could not find a Cargo test target including stock-run.rs. The transfer-work module and these tests remain unmounted, so this adapter and its tests are authored but not compiled or executed. No UI, factory, manifest, or geometry producer was changed.

## Cold measurement and work demand

StockCsvRun exposes demand_original so the future retained work callback can quote against borrowed stock_extra length without stock_of allocation. It remains unmounted and uncompiled. Cold geometry is not ready for retained dispatch: Evaluation::new_with_givens synchronously prepares owned Context and Resolution without funding; envelope clones Context and traverses all solids and repetitions; step can allocate issues and meshes. A funded resumable typology producer is needed before supported measurements can be used. The existing measured_cache_totals_match_stock_export_cells test is a cold geometry oracle for that work, not evidence of funded execution.

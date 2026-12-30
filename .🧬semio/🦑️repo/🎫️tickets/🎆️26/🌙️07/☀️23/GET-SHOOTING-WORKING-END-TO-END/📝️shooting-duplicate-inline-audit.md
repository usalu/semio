# DuplicateSelection inline model audit

The mounted duplicateSelection action enters the asset branch when the scene is focused and asset IDs are selected. duplicate_assets iterates matching assets and builds CreateAsset using source.clone(), preserving the complete existing URL. It never converts an inline data URL to a semio-blob reference. The picker may externalize only files above the independently declared SHOOTING_ASSET_INLINE_BYTES threshold, so existing inline data is not automatically compacted by duplication.

duplicateSelection is registered with shooting_bounded_contract: 65,536 raw input bytes, one reported work item, 262,144 maximum output bytes, and 7,500 microseconds. Its work implementation invokes the reducer in one step and does not use the turn context for the source.clone() or for the selected-assets loop. Therefore the source proves a bounded-work and cancellation/accounting defect for large or numerous selected assets: the clone and loop are not chunked or individually paid.

The 262,144 output value creates ArtifactOutputChunks; however, the ordinary Complete path moves a typed Emit directly to ArtifactToolCompletion.complete, whose visible implementation stores it without consulting that chunk ceiling. The reviewed source does not prove that a large CreateAsset is rejected specifically at 262,144 bytes; a downstream publication failure or success requires a focused actual run or further consumer trace. No heavy test or source edit was made.


## Existing ownership and representative sizes

The picker threshold is exactly 193,512 bytes of normalized GLB: ((262,144 backbone cut - 4,096 reserve - 30 URL-prefix bytes) / 4) * 3, using integer division. Its largest inline GLB URL is 258,046 bytes. The browser normalizes before applying this cutoff. The documented canonical Forest GLB is 86,112 bytes, or a 114,846-byte inline data URL; the 367,772-byte Bridge is above cutoff and the existing journey expects a semio-blob reference. The prior >256 KiB inline scenario is therefore not the ordinary current picker result, although pre-existing external documents and aggregate selections are separate cases.

ShootingAsset derives RetainedClone and RetireOwned, but stores url as an owned String, so an inline asset is not a shared zero-copy byte owner. Existing semio-blob URLs are short content-addressed references and allow duplicate records to name the same stored model bytes; converting already-inline durable data would require new host-backed staging and custody, not merely a field alias.

ArtifactCommandWork already has per-turn work_demands, StepContext, Pending/Progress/Complete, immutable snapshot and snapshot_read inputs, and paid close hooks. A concrete existing model for bounded string work is flow/drawing/scene-read/text/transfer/🦀️.rs:97–145: quote, admit, advance a String retained-clone cursor from its original held source, take the result, and close the cursor. A new resumable Shooting duplication owner could retain the selected index and a partial cloned asset and report paid work across turns, including cancellation and retirement. Binding a source field through the captured snapshot owner and accumulating multiple mutation rows under their genuine funded owner still need design and verification; the existing cursor is a building block, not a proven drop-in solution.

## Aggregate inline browser diagnostic

The sibling canonical journey runner now accepts the explicit `inline-duplicate` diagnostic. It imports the 86,112-byte Forest model three times under distinct names and requires the actual selected inline URL payload to exceed 262,144 bytes. It checks three distinct new asset IDs, source preservation, unchanged originals, one-step undo and redo, and persistence after reload. The normal 18 journeys are selected when no explicit argument is provided. The diagnostic bundles and awaits a live browser run. It records completion time and does not establish progress or cancellation on its own.

A bounded native implementation would need a resumable command owner, a paid source-bound cursor for the selected asset fields and inline URL bytes, and a single final mutation transaction. Partial output should remain unpublished until the admitted work completes so cancellation leaves no duplicate rows and one undo can retract the completed set. The current component being built uses the existing reducer.

The receipt-pinned baseline browser diagnostic is submitted under capacity session 69051. It reads the physical Pages checkout using its exact receipt and writes its report beneath this ticket's generated folder.

# Original PNG mount boundary

The registered LayoutExportJobFactory opts exportPng, exportSvg and exportPdf into document Original reads. Typed-command dispatch creates a wake and operation-scoped context from the admitted registration; ArtifactOwnedToolJobContext::document_original_read checks the AppOperationContext. This is a real mounted issuance route, but its transport and teardown have not been proven end to end.

LayoutOriginalExportWork owns the current Store snapshot via prepare_parent. asset::picker_original(parent, input.snapshot, input.operation, index) checks pointer, generation and canonical revision and yields only a ready, no-proxy picker link and its exact BLAKE3 hash. The existing package scan qualifies such links but does not open them. The work loop only intercepts required Drawing sources; it neither checks required_original_image nor drives a source. The existing RetainedByteCollector belongs to the raw-wire job and collects in a contiguous Vec. It is not a paged Original collector.

The smallest raster seam is in LayoutOriginalExportWork::work_demands and step: stop the inner loop immediately when required_original_image appears; prepare_parent; qualify that exact link; acquire input.context.document_original_read(input.operation); drive a scoped session and bounded paid paged collection; close and settle the session; then transfer its ControlledRetirement<PagedBytes<67108864>> to LayoutExportJob::admit_original_paged_png. Advance the same demand and close owners under cancellation. The API accepts PNG encoded source and PNG/PDF output, not arbitrary image encodings or SVG output. Signature detection and distinct failure policy must preserve non-PNG supported formats; no false fallback or premature source transfer.

The session implementation exists but original-session.rs is not declared or publicly exported from completion-and-owned-context. A genuine paged collector, source-bound session wiring, cancellation teardown/reconciliation and wake behavior need implementation and mounted verification. No source was mounted in this audit. Engine source/compatibility and owner tests must compile and pass first; existing decoded output/row Vec allocations also remain to be accounted for.

Engine custody changed paths:
- 🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🦀️.rs
- 🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🧪️tests/🦀️.rs
- 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs
- ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/🎨️faithful-primitives/🦀️.rs
- ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📖️drawing-read/🦀️.rs
- ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/🧪️tests/🎨️fidelity/🦀️.rs and paged-png.json.

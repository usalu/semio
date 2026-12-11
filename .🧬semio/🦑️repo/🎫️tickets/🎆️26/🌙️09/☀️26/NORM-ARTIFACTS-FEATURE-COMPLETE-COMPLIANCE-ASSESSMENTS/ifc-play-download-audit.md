# ISO 16757 IFC4 Play download audit

The existing `io::catalogue_to_ifc4` delegates to `part_5::export_ifc_step` and returns a complete `String`. The exporter builds all Part 21 entities, sorts products and finally calls `write_part21` synchronously. It has no budget, progress, cancellation or output bound. Simply wrapping this function in a retained job or `Effect::DownloadMediaExport` would not provide bounded execution or responsive cancellation.

## Reusable pieces

- Drawing's `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` demonstrates an actual retained export command, `ArtifactOutputChunks`, `ArtifactDownloadOutput`, `CompleteDownload`, and a registered job factory. Its PDF drawing serializer and source traversal are drawing-specific; reuse the framework lifecycle and pattern, not the PDF computation as an IFC serializer.
- Remodeling's `🎮️commands/🧾️export-qc-report/🦀️.rs` emits `Effect::DownloadMediaExport` after synchronous JSON serialization. This illustrates filename/MIME and the normal download behavior, but is not a bounded export algorithm. Its browser download witness and journey provide useful testing patterns.
- ISO editor's `✏️editor/🦀️.rs` already declares command dispatch and a registered bounded job factory with proofs; the IFC command needs its own appropriate retained work implementation, registration and publication contract, not just another dispatch row. Declare the localized English/German command and expose it in the normal Play command surface. Route errors from `IfcLibraryError::messages` as actionable localized failure; never download a partial file.

## Work required for honest completion

Refactor the IFC projection and Part 21 serialization into incremental retained phases with budgeted item/byte work: validation/index construction, ordered classes/series/products and properties, relations, and serialization into bounded output chunks. Avoid hidden unbounded sort, traversal, allocation, string escaping, or cleanup in one step; enforce input/output and per-value limits and cover cancellation and retirement at every phase. Use the existing segmented download host transport with `catalogue.ifc`, an appropriate IFC/STEP MIME type, and no completion until the entire artifact succeeds. Keep the public synchronous API only if other callers need it, backed by the same projection to avoid divergent output. Snapshot consistency must follow the retained command's document ownership semantics.

The current output is a scoped IFC4 type-library projection, not full ISO 16757-5 view conformance: `🧭️spec-trace/🦀️.rs` explicitly leaves the published view, import and interchange fixtures unverified, and geometry is not included in this projection. Label and describe the action accordingly.

## Verification

Extend the existing language-neutral compliance fixtures and `🧬️schema/🧪️tests/⚖️compliance/🦀️.rs` exporter tests with an independent IFC4/Part 21 implementation parsing the exact downloaded bytes and checking project, library, manufacturer, product/class membership, properties and references. Check deterministic bytes, Unicode and escaping, invalid and duplicate references, empty/large cases, declared bounds, multiple tiny budgets and cancellation during every phase with no download/partial result. Add retained factory/command publication and cleanup tests, localized manifest checks, and a real Play browser journey that invokes the action, reads the actual filename/MIME/bytes, parses them independently and verifies cancellation. No builds or tests were run for this read-only audit.

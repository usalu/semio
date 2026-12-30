# Paged file action hook

The declaration-surface `ArtifactEditor` now declares `admit_paged_file_action` with the same source, decoder, snapshot, context, and result types already used by the natural-file worker and Energy editor implementation. Its default returns `None`, preserving the existing streamed fallback for editors that do not implement direct admission. Energy continues to dispatch its portable EPW action to its retained paged decoder.

The caller checks source/decoder ownership after successful admission. The Energy implementation passes the same types to its capture admission function. No compiler or runtime test was run due to concurrent release capacity constraints; the shared release build must verify this wiring.

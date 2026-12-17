# Reserved XLSX Clipboard Integration Boundary

The normal reserved paste executes a synchronous callback; no production route was changed in this audit.

- The ArtifactEditor declaration routes copy, cut and paste to EditorClipboardWork. The latter clones and converts the fragment from action arguments, resolves interaction-dependent placement, and calls paste_emit inside step_value. Cancellation is observed before the callback, not during it. A producer must preserve request ownership, placement, locale, rejected completion and funded close behavior.
- XLSX clipboard decode distinguishes native packets from TSV. Native input carries origin, formula relocation, arrays and packet validation. A text-only replacement would alter accepted inputs.
- PagedClipboardActions retains grammar actions but does not publish fields or typed rows. paid-cell.rs requires copy and work proportional to the entire field and release for its whole capacity. A legal long field can therefore stall under bounded turns. A direct grammar-to-funded-field collector needs resumable allocation, classification and retirement.
- paste_text_rows synchronously classifies every field; paste_decoded constructs and relocates entries. write synchronously projects existing cells and array groups, previews and applies mutations, and recalculates caches. Calling either from a reserved callback would move the unbounded work after preflight.

The proposed direct collector also needs a safe append custody contract. PagedUtf8AppendCursor binds both source and destination by address across turns, requires an explicit funded close before reuse, and owns pending allocations during cancellation. A collector accepting individual decoded characters must store each UTF-8 character at a stable address, keep its PagedUtf8 destination stable while the cursor is active, and retire that cursor before advancing the grammar or moving the field into a row. Its published fields and row descriptors need independently funded paged slots. No such collector has been compiled or mounted in this increment.

A complete producer must incrementally assemble and classify long fields, preserve native packet behavior, and pass typed rows into resumable placement, mutation planning and recalculation. Test one-byte input, denied physical and work grants, long fields, cancellation at every transition, source substitution, locale parity, native arrays and formula relocation, and equality against the synchronous output.

Source locations: XLSX clipboard/🦀️.rs:520, 661, 717, 725; clipboard/paged-actions.rs:62; clipboard/paid-cell.rs:8,46; framework declaration/📋️clipboard/🦀️.rs:35,63; declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:214; framework value/📦️paged/🎮️append/🦀️.rs:24,33,84.

The existing clipboard laws were not rerun here; this is a source audit, not a verification claim.

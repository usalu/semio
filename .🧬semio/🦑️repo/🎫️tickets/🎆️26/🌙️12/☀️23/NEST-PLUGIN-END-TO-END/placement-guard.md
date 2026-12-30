# Guarded 2D placement

`ChangePlacement` atomically compares the expected placement before replacing it. An absent expected value inserts only an unplaced copy; its inverse expects the exact inserted placement before removing it. An unrelated copy is untouched and a later move of the same copy is refused rather than overwritten or deleted. Keyboard placement and canvas drops, including selected and next copies, emit this event. Schema, TypeScript, text grammar and binary enum encoding expose the event.

`placement-guard-check.py` passed with the production successor extracted into a standalone Rust harness and an independent SQLite model; it covers insertion, both races, undo, unrelated changes, empty event and mismatched keys. `planar-exact-copy-check.py` passed the production selection and placement helpers. `placement-schema-check.ts` passed Ajv validation of leaf and aggregate schemas for three valid and three invalid shapes, including empty input. The fixture-backed Rust tests also cover mutation inverse, event JSON/text/binary round trips and editor emission, but were not run: the prior native test timed out after 300 seconds in the repository capacity queue. The isolated harness stubs document types and placement validation.

## Retained action lane audit, 2026-12-28

The 2D retained roster declares `tool-transform` and `tool-measure` as Config and Transient, but `C::SetTool` also emits the presence mutation `SetHeld { keys: Vec::new() }`. Add Presence to both contracts and exercise both actions through the retained publication path; lane enforcement otherwise risks refusing tool changes. The canvas drop selection uses `ChangePlacement.replacement.iter()`, which is valid for its optional single placement. This inspection is not a compiler or runtime test.

# Native Tendering surface

The native editor opens on a localized position table. Code, title, description, unit, quantity and unit price can be edited directly. Section rows expose their text fields and keep quantity, price and unit read-only. Position type and calculated amounts are also read-only. The table uses the host’s windowed row and column rendering. Its cell actions commit through a retained native tool and carry a stable position ID, a field name and the original cell revision. Invalid amounts, missing rows, stale cell values and unchanged edits cannot create a persisted change.

Position edits reuse the reversible document replacement event after applying the shared Rust model’s validation. The native document import and direct position editing envelope is 128 KiB. A single cell edit is limited to 16 KiB, and document snapshots above the envelope display their position table read-only. The separate JSON source window retains its 64 KiB draft limit. The browser workspace supports larger documents and the external tender exchange routes. The native viewer presents positions and localized totals without exposing mutation actions.

## Verification

The native component passed all 17 tests, including plugin declaration assembly, editor and viewer behavior, the natural file codec, and mutation semantics. Assembly validates that each window sits in a stack and that the source editor’s cancellation proof matches its typed-command roster. The tests did not drive a fully mounted native host UI.

The direct-edit coverage exercises native component tree projection and action arguments, stable position resolution after reordering, stale edit refusal, invalid numeric input, and valid field edits beyond the JSON source limit.

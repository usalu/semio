# 🧭️ Norm Metadata and Roster Fix, 2026-12-14

Fixes the four failures F1 to F4 of `BUN-SWEEP-2026-12-14.md`. Scratch: `🗑️generated/meta-fix/` (deleted at the end; `roster.py` was the one-shot generator).

## F2 field-meta choices (din18599 `zones[].fanSchedule`)
- Source of truth: schema enum `["individualOffice2018","groupOffice2018","classroomOrKindergarten2018",null]`; the Rust edit rule (`🧭️edit-rules/🦀️.rs`) maps the picker token `generic` to `null` for exactly this field, the Rust coverage test expects `generic` first. The data is right, the language-agnostic checker did not know a nullable enum member is offered through a clearing token.
- Fix: `🐍️choices.py` reads the clearing tokens from the edit rules (`value == "<token>" ... field == "<field>"`); `🐍️check.py` and `🐍️generate.py` treat the token as the stand-in of the `null` member (placed first, labels kept from the table). No schema, Rust or table change.

## F3 din16798 German labels
- Four labels started lowercase (`clear-zone-hourly-comfort`, `change-zone-hourly-comfort`, `change-zone-local-thermal-comfort`, `clear-zone-local-thermal-comfort`). Capitalised in the Rust `label()` of each leaf (`Stündliche Komfortdaten ...`, `Lokale thermische Behaglichkeitsdaten ...`). No other consumer carried the strings.

## F4 mutation catalogue rosters
- `pub const KINDS` in each `🧬️schema/🧬️mutations/🦀️.rs` (declaration order of the `Mutations` enum) is the truth. In `🔮️oracles/🔣️.json` the catalogue `kinds` were truncated and the `vectors` incomplete (din18599 3 missing, en1997 1, din16798 7, en1998 6). Both are now exactly `KINDS`, in order.
- Vectors with committed fixtures register their existing scenarios (din18599 occupancy-profile, facade-daylight, lighting-room-index; en1997 footing-interface; din16798 four ventilation-effectiveness leaves).
- Nine leaves had no fixtures at all (din16798 envelope-pressure-test, site-wind, steady-pressure; en1998 six tank-shell leaves). They received a `🧾️wire-witness/🔣️.mutation.json` bundle (the repo's existing witness form: mutation only) and a `wire-witness` scenario. Applied/no-op/rejected vectors for them still need the Rust producer (`SEMIO_MUTATION_VECTORS_PRODUCED_DIR`), which was not run (no cargo builds).
- Not touched: `mutationManifests` in the same files lag `KINDS` (din18599 4, en1997 40, din16798 7, en1998 6 kinds); not part of the failing test, flagged for the owner.

## F1 en1997 sqlite snapshot schema bytes
- `🗄️.sql` gained `base_interface_friction_deg`/`base_interface_reference` (footing) and three precaution columns (load case); the TS test literals were already moved to 21665 bytes and widths footing 23, load case 26, but the shared contract `🧪️tests/🧫️fixtures/🎛️semantic.json` (also asserted by the Rust test) still held the old 21418/19/23. Updated the three numbers of the contract so that the TS literals, the Rust test and the independent measurement agree. The fixture carries rows/valueBytes unchanged; the test measures them from the real export.

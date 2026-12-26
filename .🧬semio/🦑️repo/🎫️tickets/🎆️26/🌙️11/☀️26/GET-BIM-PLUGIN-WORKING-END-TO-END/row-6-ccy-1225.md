# 📏️ Row 6: project units everywhere (25.12.)

Work in `~/.frz/ccy-r6`. **Nothing is compiled; no Rust test has run.** `B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Already there (most of the row text was out of date)
- `📏️units`: `format`, `parse`, `in_unit` for length, area, volume, angle and slope, with decimal mark, fixtures and oracle.
- Tool options and section offset (`🎛️chrome::measured`), typed tool words, gesture readouts (`🧭️session`, `🫧️overlay`, `🎯️select`, route and place status), status preview.
- Camera and section box of a view (`🧩️entities/📏️display::editable_list` / `typed_list`, both read back in the same unit and language).
- Envelope hover and legend, family values, schedules on screen and on sheets, diagnostics shown in the editor.
- CSV and XLSX converted measured columns to the project unit when it was not the default; XLSX cells were numbers.

## Added
1. **Drawing numbers** (plan text) take the decimal mark of the project language (the language of the document, as tags and areas already did): linear, angular, radial and diameter dimensions, size and thickness tags, spot elevations, coordinates and slopes, ramp slope tags. They were always dot-decimal.
   - New `annotation_layout::{drawing_language, fixed}`; `print` takes the language; `spots::slope_text` takes the snapshot. `plan_linework::drawing_language` is now a re-export.
   - A German zero spot elevation still reads `±0,00` (the zero test ignores the comma too).
2. **CSV / XLSX headings** name the unit of every measured column, also in default metres (`Length (m)`); before, only converted units and angles did. `converted()` became `measured()`. XLSX numbers stay numeric cells.
3. `plan-linework` no longer needs `semio-ui-locale`: dependency and the two lock edges (`B/../../../Cargo.lock` of the model workspace and `✏️s/Cargo.lock`) removed.

## Tests
- `B/🧬️schema/💡️inferences/🪧️annotation-layout/🧪️tests`: `🧫️fixtures/🔣️numbers.json` (unit × language × length → text), oracle `🐍️numbers.py` (**run, 12/12**), Rust law and a German dimension law in `🔬️unit`.
- `B/🚪️io/📤️export/📊️csv/🧪️tests`: `🧫️fixtures/🔣️headings.json` (units × quantity → heading and number), oracle `🐍️headings.py` (**run, 4/4**), Rust law.
- Updated: `🎯️spots` slope law (en and de), CSV heading, millimetre and sheet-SVG laws.
- `rustfmt --check` reported no parse error on the edited `.rs` (format differences were not reviewed).

## Stays SI, or not covered
- IFC, gbXML and energy exports, COBie: unchanged (machine formats).
- Building-physics inputs keep their labelled SI units (W/m²K, L/s per m²); map eastings and northings are metres of the reference system (decimal mark only is localized).
- Import and export notes, and the stored `en`/`de` diagnostic texts in the diagnostics table, still say metres.
- Sheet and on-screen schedules in default units print bare numbers under headings without a unit; only the CSV/XLSX headings changed.
- CSV/XLSX have no re-import, so no reader of the header unit exists.

## Not run / to check
- No cargo build or test. A third-party XLSX law (`calamine`) compares against the CSV records and should follow.
- The parallel row 1 work (temporary dimensions): if it calls `print` or `spots::slope_text`, it needs the new signatures.

## Changed files (relative to `B` unless noted)
- `🧬️schema/💡️inferences/🪧️annotation-layout/{🦀️.rs, 🌀️curves/🦀️.rs, 📏️dimensions/🦀️.rs, 🔤️texts/🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}`
- New: `🪧️annotation-layout/🧪️tests/{🐍️numbers.py, 🧫️fixtures/🔣️numbers.json}`
- `🧬️schema/💡️inferences/🎯️spots/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}`
- `🧬️schema/💡️inferences/🗺️plan-linework/{🦀️.rs, 🛝️ramps/🦀️.rs, 📦️packages/🦀️rust/Cargo.toml}`
- `🚪️io/📤️export/📊️csv/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}`; new `🧪️tests/{🐍️headings.py, 🧫️fixtures/🔣️headings.json}`
- `🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs` (docstring)
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`, `✏️s/Cargo.lock`

## Second reading (25.12., by reading only; nothing compiled or run)
- **Fixed, would not compile:** `🪧️annotation-layout/🧪️tests/🔬️unit/🦀️.rs`, `feet_and_inch_labels_match_the_oracle` still called `print` with three arguments; it now passes `drawing_language(&room())` (English, so the fixture texts hold).
- Checked, no defect: every other caller of `print`, `slope_text`, `length_text`; `localized_text`/`NumberShape` exports; `plan-linework` sources have no `semio_ui_locale` left and both lock edges belong to it; `measured()` has no stale `converted` user; the streaming CSV cursor and XLSX already take `column_unit`, so they match `schedule_records`; the empty default project language reads as English; DXF coordinates, SVG attributes and PDF operators are not touched.

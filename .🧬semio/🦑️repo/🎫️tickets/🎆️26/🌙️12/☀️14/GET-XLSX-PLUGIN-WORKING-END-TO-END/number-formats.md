# Number formats and viewer presentation (lost-work items 2 and 3)

2026-12-22. Staged, not landed: `/private/tmp/claude-501/s/738254330466/scratchpad/number-formats` (16 files). No Cargo, no compile. The stage sits in a session scratchpad, so land it or copy it before a cleanup. All bases matched the live files after the last edit. No file overlaps the `bulk-paste` stage.

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`

## Restored

- Built-ins 1-4, 9-22, 37-40 and 45-48 in en and de. Custom calendar masks (`yyyy-mm-dd`, `dd.mm.yyyy hh:mm`, ...). `calendar.rs` is mounted again. As in the accepted version, custom numeric masks (`0.000`, `"USD "0.00`) still show the plain number in cells.
- Only the styles of visible numeric cells are resolved. A bad unused style no longer fails the window.
- Style inheritance follows the accepted rule: the cell style's own `numFmtId` wins, otherwise the base style supplies it unless it sets `applyNumberFormat="0"`. The live code preferred the base when the cell style had `applyNumberFormat="0"`.
- Viewer: formatted values and formula results, `TRUE`/`FALSE`, empty caches empty, `=expr` only without a cache. Uses the live row API.
- Shared `format_canonical_number` now rounds decimal half away from zero. This also changes `TEXT` and `FIXED` (`TEXT(1.005,"0.00")` is `1.01`).

## Laws and fixtures

- `editor_laws`: display (built-in and extended), sparse base fields, custom calendar; window and date-system laws adapted to `prepare_number_formats(snapshot, indices)`.
- Base lib: `viewer_displays_styled_cached_cell_values_in_both_languages`; the `=expr (cache)` assertion is replaced.
- `text_format_laws`: four rounding cases added to its fixture.
- `cases.test.ts`: display, date, time and calendar fixtures checked against `Intl` and `Date`. Fraction formats have no independent check here.
- `custom-calendar.json`, `extended-display.json`, `sparse-styles.json` are connected.
- Display, date, time and presentation fixtures are the union of the archived (LibreOffice) and live cases, plus two boolean cases. Changed live expectations: `-12.345` as `0.00` is `-12.35` (was `-12.34`) and `-0.125` as `0%` is `-13%` (was `-12%`). Removed: time case format 45, value `0.999`, `58:34`; the accepted rule truncates to `58:33`.
- The clock truncation now tolerates at least 1 µs, so the live case `0.0208333333333333` still shows `30:00`.

## Left out

- Item 7: `SharedStringTable`, `VisibleRowPrefix`, `projected_cell_style_index` (a small `cell_style_index` by node path replaces it), `cell_with_shared_string` and their laws. `draft.rs` and `grid-cell-fields.rs` stay unmounted.
- `number-format-display-libreoffice.py` was not rerun: no `soffice` on this machine.

## Found, not changed

- `B/✏️editor/🦀️.rs` still duplicates the draft and presentation functions of `number-format/cell-value.rs`, and its formula draft lacks `formula_editor_expression`. That file belongs to the `bulk-paste` stage, so it was not touched.
- By reading, not running: the live `standard_number_presentation_matches_libreoffice_fixture` should fail today, because `-12.345` formats as `-12.35`.

## Checked

- `bun test` on the staged `cases.test.ts`: 3 pass, 149 expectations (before the clock tolerance edit, which is Rust only).
- `tsc --strict` on that file: clean.
- `rustfmt` parse of every staged `.rs`: clean. This is syntax only; types are unverified.
- Time and AM/PM fixtures against a Python model of the clock rule: agree.

## Verify

```
repo land check <stage>
cargo test -p semio-s-artifact-stdio-xlsx-base --test editor_laws
cargo test -p semio-s-artifact-stdio-xlsx-base --lib viewer
cargo test -p semio-s-artifact-stdio-xlsx-base-calculation --test text_format_laws
```

Cargo manifest: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`.

## Negative values that round to zero (coordinator, 2026-12-22)

`-0.004` as `0.00` shows `-0.00`, as Excel does and as the live code already did ([ExcelTips](https://excelribbon.tips.net/T009901_Getting_Rid_of_Negative_Zero_Amounts)). The archived fixture expected `0.00`, recorded as LibreOffice output; the staged code, fixtures and Intl oracle follow Excel instead.

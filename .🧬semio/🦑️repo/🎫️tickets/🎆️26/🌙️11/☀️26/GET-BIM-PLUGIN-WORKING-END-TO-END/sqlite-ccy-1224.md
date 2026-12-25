# 🪶️ BIM SQLite snapshot in `~/.frz/ccy` (2026-12-24)

Paths below are under `✳️any/🚪️io/🪶️sqlite/📸️snapshot`.

## Changed

- `🟦️.ts`: `symbol_legend` is `defaulted(boolean,false)`. Before, the writer refused every view without the flag (`requires Boolean`), so neither fixture could be mapped.
- Both fixtures (`🧪️tests/🧫️fixtures`, `🧩️complete`):
  - `wall/0` got a profile (4 outline points, 1 cut-out, 3 points). The Rust profile test overwrites this wall, so its `(4,1,3)` still holds.
  - View `witness/000` got `colour_fill`, `area_scheme` and `symbol_legend`.
  - Schedule `witness/000` got one `Calculated` column, sort, filter and group.
  - One view filter with a `Calculated` rule (covers the `formula` column of `bim_view_filter_rule`).
  - 18 absent top-level maps added as `{}` (the reader restores them, and the complete TypeScript test requires every schema property).
- `📏️counts`: 174 tables, 4048 rows, maxColumns 98, floatRoles 265 (populated `_bits` columns), both SHA-256 values.
- `🧪️tests/🦀️.rs`: 174 tables; 4048 rows (witness), 4041 (complete).

`🗄️.sql` and the Rust writer/reader needed no change. The TypeScript DDL equals the `.sql` apart from whitespace.

## Checked

- TypeScript writer (node) on both fixtures, rows loaded into Python `sqlite3` with `🗄️.sql`: foreign keys and integrity clean.
- TypeScript write then read equals the input for both fixtures. Both validate against the snapshot JSON schema (ajv, not strict).
- Rust compared by reading only:
  - `bim_wall_outline`: wall, ordinal, point. Same as TypeScript.
  - `bim_wall_cutout`: wall, ordinal. Same.
  - `bim_wall_cutout_point`: cut-out, ordinal, point. Same.
  - View columns: `colour_fill`, `area_scheme`, `symbol_legend`, in that order. Same.
  - Schedule key: `kind, field, set, name, formula`. Same.
- Not run: cargo, bun tests.

## Closed afterwards: a witness for every decimal role

- Both fixtures now carry rows for the older features (pins, styles, view templates, overrides, details, spots, scope boxes, revision clouds, keynotes, foundations, terrain, building pad, numbers, pen widths), a site georeference, `Barrel`, `Gambrel` and `PerEdge` roofs, and `top`, `bottom`, section box and callout on view `witness/000`.
- Final counts: 4103 rows (witness), 4096 (complete), floatRoles 366 of 366, no empty witness table. These replace the figures above.
- Re-checked: TypeScript writer, Python `sqlite3` load (foreign keys, integrity), write then read, JSON schema. All eleven binary64 words written into every role were accepted by the DDL checks (Python imitation of the test's update; the bun test was not run).
- `~/.frz/ccx` (read only) has the same gap: 101 unwitnessed roles in 26 tables.

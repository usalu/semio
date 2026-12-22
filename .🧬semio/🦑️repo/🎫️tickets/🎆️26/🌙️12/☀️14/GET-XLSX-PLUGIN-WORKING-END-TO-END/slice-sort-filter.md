# Slice 10: sort, AutoFilter, tables, SUBTOTAL/AGGREGATE (2026-12-22)

Stage `Z/sort-filter` (`Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`). Read with `registration.md` and `grid-contract.md` there.
**No Rust has been compiled or run.** Not registered, so nothing is reachable until the coordinator applies `registration.md`.

## Verified
- Every staged `.rs` file parses with `rustfmt` (module resolution aside).
- `.venv/bin/python -I "✏️editor/🗃️data/🧪️tests/🐍️data-oracle.py"`: 0 differences. pandas re-derives the sort order, filter rows and
  SUBTOTAL/AGGREGATE expectations; openpyxl reads the stored filter XML of the fixture. This checks the fixtures, not the Rust.
- Longest target path 168 characters.

## Built (source only)
- **Sort:** quick A→Z / Z→A and a multi-level dialog, header and case options, current-region and header guess. Order: numbers, text,
  logicals, errors; blanks last both ways; stable; en/de dictionary collation (identical for these two). Moves values, formulas
  (relative references shifted, touched shared formulas spelled out), styles, legacy and threaded comments, comment boxes, single-row
  hyperlinks, calcChain entries; writes `sortState`. Hidden rows stay. Equal-sized merge blocks sort as units. Refuses unequal merges,
  multi-cell arrays, protected sheets without `sort="0"` or with locked cells. 100,000 rows run as a stepped retained job.
- **AutoFilter:** on/off (`mod+shift+l`), value list with search and paging, text/number/date conditions, top/bottom ten and percent,
  above/below average, blanks, clear one/all, reapply, several columns; `filterColumn`, `<row hidden>`, `filterMode`,
  `_xlnm._FilterDatabase`. Unknown criteria (colour, icon, other dynamic filters) are kept; while one is present only adding a further
  column or clearing it is allowed.
- **Tables:** create (with header, or names into an empty row above), convert to range, resize to selection, auto-grow below/beside on
  typing, header edit renames the column and textual structured references, sort and filter inside tables.
- **SUBTOTAL 1-11/101-111, AGGREGATE 1-12 with options 0-7 over ranges**, using hidden and filtered rows now passed into the calculation;
  nested subtotals skipped; visibility changes invalidate these caches.
- One gesture is one mutation list with exact inverses (`restore-data-region`, `create-table`/`remove-table`).
- Mutations: `reorder-rows`, `set-row-filter`, `create-table`, `remove-table`, `resize-table`, `rename-table-column`, `restore-data-region`.

## Structured references
Not evaluated: `formula-coverage.md` lists them as unparsed ("workbook has no table model"). Still a gap; this slice does not change the parser.

## Files shared with other stages
`🧮️calculation/🦀️.rs`, `environment.rs`, its two unit test files and `🧮️recalculation/🦀️.rs` start from `Z/integration` (also touched by
formulas/performance/data-safety work); `subtotal-scalar.rs`, `aggregate-options.rs` from live. Registration-only: mutation root and mirrors,
command crate, editors, edit-rules, oracle list. Command opcode 8 is claimed by find and structure (this slice asks for 10).
**Conflict with find:** one window-transient owner per window kind; merge recipe in `registration.md`.

## Unverified or limited
- All Rust: types, derives, job contract, UI builders, test outcomes. Risky: `CanonicalJsonTree` on the new enum, publication footprint for a
  100,000-row mutation (contract set to 4 MiB output), job `extent` of 1 with many progress steps.
- Only reading and sorting are stepped. Admission, plan, diff application, recalculation and the store's re-planning of the mutation are each
  one blocking turn at the end; filtering and the value list are unstepped; the open filter panel rereads the column on every render.
  Typing during a sort is not blocked, but an edit of that sheet makes the sort refuse as stale.
- Progress is shown in tens of percent; cancellation is the framework's activity control, not a button in the panel.
- Excel behaviour from knowledge, not a source: AGGREGATE options 0/2/4/6 include filtered rows (Microsoft's page does not say);
  data validation and conditional formats stay in place on sort; collation beyond Latin letters (code-point order).
- Value criteria match what the editor displays; custom numeric masks it cannot format would be matched by the raw number.
- Not built: sort left-to-right, by colour/icon or custom list; date tree grouping in the value list; creating a header row by shifting data
  down; table style picker and totals row; filter buttons in the grid (contract item 3); copy/clear of visible cells only.
- Typed-entry follow-ups cover `set-cell` only, not paste. Without a session language new column names are English.
- TypeScript/proto/GraphQL mirrors, demo mutation cases and mutation-dispatch vectors are not written.

## Cargo targets
| Package | Targets |
|---|---|
| `semio-s-artifact-stdio-xlsx-base-calculation` | `--test calculation_laws` (includes `visible_rows`), `--test array_calculation_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-mutations` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base-commands` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base` | `--lib` (editor data laws), `--test editor_laws`, `--test mutation_laws`, `--test formula_mutation_laws`, `--test mounted_store` |

Plus the strict and transitional editor crates.

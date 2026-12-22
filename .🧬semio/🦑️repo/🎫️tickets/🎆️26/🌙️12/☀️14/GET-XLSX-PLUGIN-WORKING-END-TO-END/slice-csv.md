# CSV and TSV import and export (stage `Z/csv`)

2026-12-22. Staged, not landed, **not compiled**. Live tree unchanged. Stage: `/private/tmp/claude-501/s/738254330466/scratchpad/csv` (scratchpad: land or copy before a cleanup). `X`, `B`, `Z` as in [agent-rules.md](agent-rules.md).

## How it connects to what exists

- Artifacts convert through each other's snapshot codecs (`🚪️io/…/🗿️artifacts/<other>`). Here the XLSX editor depends on the CSV snapshot crate and uses its records (`CsvRecord`/`CsvField`).
- The CSV artifact's comma-only tokenizer is now one resumable, delimiter- and quote-parameterized tokenizer and field writer; the artifact's own decode and encode call it. No second parser was written.
- **Behaviour change in the CSV artifact:** a quote opens a quoted field only at the start of a field (as Python `csv` does). Before, `6" pipe` swallowed the rest of the file.
- TSV is the same codec with a tab delimiter. The TSV artifact is not a dependency.
- `parse_tab_separated` (clipboard, strict) is untouched. It could move onto the shared tokenizer later.
- Writes reuse the bulk paste planner (`write`, exposed as `write_values`) and `InsertSheet`. No new mutation.

## What a user gets

Two palette commands, each with a dialog (labels en/de, standard dialog controls).

| Step | Behaviour |
| --- | --- |
| Import choices | encoding (detect, UTF-8 with/without BOM, UTF-16 LE/BE, Windows-1252), delimiter (detect, comma, semicolon, tab), quote (double, single, none), decimal (detect, point, comma), types, target (new worksheet or selected cell) |
| Preview | file picked, decoded and typed; a second dialog shows the first 8×8 values (texts in quotes) with the detected choices filled in. Nothing is written |
| Confirm | the user **chooses the same file again** (see limits); a different file is refused |
| Result | one history edit |

- Text by default: leading zeros, more than 15 digits, texts starting with `=` (and `+`, `@`), `1E5`, dates, times, percentages, thousands separators. Three switches opt into leading zeros, long numbers and formulas.
- Export: active worksheet A1 to last used cell, CRLF, as displayed or raw, same encoding/delimiter/quote/decimal choices. A formula gives its cached result (empty without one). The dialog says what CSV cannot carry.
- **Formula injection rule:** with the guard on (default), a *text* value starting with `= + - @`, `＝ ＋ － ＠`, tab, CR or LF is written with a leading `'` and quoted. Numbers and booleans are never changed. Import does not strip the apostrophe.
- Refusals are localized and name the cell where useful: wrong encoding, unterminated quote, over capacity, outside the grid, over-long or control-character value, unencodable character (no silent `?`), delimiter in a field with quote "none".

## Limits and doubts

- **Choosing the file twice** is a real wart. The preview needs the bytes again, and the XLSX editor has no transient lane to hold them. The fix is a transient lane for the editor (type, mutation, window); not built.
- Import capacity is 3 MiB and **16,384 cells** (`MAX_CELLS`, the measured paste capacity). "Large files" are bounded by that. Export: 1,000,000 cells or 8 MiB.
- Host reading has byte progress and cancel. The guest job shows stage names and is cancellable between steps (split 64 KiB, type 2,048 cells, write 1,024 rows). Decoding, export projection, preview and mutation planning are each one step. Planning 16,384 cells took seconds in the old bulk measurement, against a 7,500 µs step contract: **unmeasured, may be refused by the runtime**.
- The worksheet is the selected cell's, else the navigator's, else the first. A window pin without a cell selection is ignored.
- A new worksheet is not switched to automatically.
- Excel's `sep=` first line is not interpreted.
- Not added to the viewer.

## Verified

- `.venv/bin/python -I <stage>/tree/B/✏️editor/📑️delimited/🧪️tests/🐍️oracle.py`: 10 import and 6 export fixtures agree with Python `csv`, codecs and pandas (quotes, line breaks in cells, empty cells, uneven rows, en and de, four encodings, formula guard). This checks the fixtures and the rules, not the Rust.
- `rustfmt` parses the new Rust files.

## Unverified (read against definitions, never compiled or run)

- All Rust types and the Rust laws. `sniff_delimiter` and `TextCarrier::detect` have no independent run.
- Runtime: dialog submit carries the seeded `step` and `digest` keys; the file picker opens after a dialog submit (user activation); a large data URL passes command admission; `work:`/`host_tools:` publication of the dialog, file and download effects; download in the browser.
- No browser journey step was added. Screen reader and keyboard rely on the framework dialog and palette; not tried.
- Existing manifest or roster laws that list every command may need the four new ids.
- The oracle script is not yet in the oracle manifest.

## Files

Changed, **shared with `stage-full`**: `B/✏️editor/📋️clipboard/🦀️.rs` (stage-full copy plus `write_values` only). The stage base is the live file, so after landing `stage-full` merge with `repo land --rebase` or add the one function by hand.

Changed, live only: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/…/🚪️io/📝️text/📸️snapshot/🦀️.rs`.

New: `…📸️snapshot/🧮️delimited/🦀️.rs`; `B/✏️editor/📑️delimited/` with `🦀️.rs`, `🎛️surface/🦀️.rs`, `🧵️work/🦀️.rs`, `🧪️tests/{🦀️.rs,🐍️oracle.py,🧫️fixtures/🔣️.json}`.

Registration (coordinator): `<stage>/registration.md`. It depends on `stage-full` (number formats, `write`, locale).

## Cargo targets

| Workspace | Package and target | Covers |
| --- | --- | --- |
| `X/Cargo.toml` | `semio-s-artifact-stdio-xlsx-base --lib delimited` | the new laws |
| `X/Cargo.toml` | `semio-s-artifact-stdio-xlsx-base --test editor_laws`, `--test mounted_store` | registration, fault notices |
| `X/Cargo.toml` | `semio-s-artifact-stdio-xlsx --test clipboard_laws`, `--test edit_rules_laws` | `write_values`, rules |
| `X/Cargo.toml` | `cargo check -p semio-s-artifact-stdio-xlsx-strict -p semio-s-artifact-stdio-xlsx-transitional` | shared roster |
| CSV `Cargo.toml` | `semio-s-artifact-stdio-csv-snapshot --lib`; `semio-s-artifact-stdio-csv` (all tests) | tokenizer refactor |

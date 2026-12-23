# XLSX fill and clipboard, second slice (source stage)

2026-12-23. Stage: `/private/tmp/claude-501/s/120007659144/scratchpad/feat-clipboard` (`tree/`, `base/`, `base.sha256`, `registration.md`). Fixes against integration-8 are in `i8-fix/` and `i8-fix-2/` there. No Rust was compiled and no Rust test was run.

## Done in source

1. Data damage: fill, paste, sort, filter, tables, rows/columns, rules, chart, names, page break, PDF and import no longer act on the bounding box of several picks (`i8-fix-2/README.md` has the table).
2. Paste special: values, formulas, formats, values and number formats, column widths, transpose, skip blanks, add/subtract/multiply/divide. Dialog `paste-special`, context menu, `mod+alt+v`. One gesture. Refused en/de after Cut, for arrays with transpose/operation/skip, for widths from outside.
3. Other programs: `text/html` tables of Excel, Google Sheets and LibreOffice (values, number formats, merges, bold, italic, underline, strike, font, colour, fill, borders, alignment, wrap). Own reader, nothing executed or fetched, 1 MiB and 16,384 cells. Plain text keeps the existing en/de recognition of currency, percent and dates. Copy writes `text/html` and `text/plain`.
4. Several areas: copy when they share rows or columns (formulas adjust per cell), otherwise refused; cut needs one block; clear acts per pick.
5. Cancel checks in the fill and sort jobs; both already report progress.

## Not done

- **Paste has no progress.** It runs as one turn of the framework clipboard job, which checks cancellation only before it. Progress needs a stepping paste hook in the framework.
- Paste special with several target areas is refused; Excel can repeat one cell into them.
- Pasted column widths from HTML, comments and validations from other programs.
- A copy of areas far apart is limited by the 16,384 cells of their bounds.

## Unverified

- All Rust. All browser behaviour: whether the shell passes the dialog and menu arguments of `paste` through to the guest, whether a right click on a grid cell asks the guest for a context menu, and real clipboard output of Excel, Sheets and Calc (the fixtures are hand-written samples of their markup).
- Transposed references with one `$`: the marks turn with the axes. Not compared with Excel.

## Checks run

- Oracles pass: fill (openpyxl), lines (openpyxl), several-area copy (openpyxl), paste special (openpyxl tokenizer), HTML (html5lib).
- `bun test`: `geometry.test.ts` 9/9 (integration-8 copy), `rich-lanes` 3/3, in scratch copies; changed TS/TSX transpile. rustfmt parses all changed Rust.

## Found on the way, not from this slice

- `🖼️media-clipboard/🟦️.ts` imports `./🧭️route/🟦️.ts`, which is missing in the live tree, A and integration-8 (scratch test used a stub).
- `clipboard-activation/🧪️tests/shortcut-owner` imports `appOwnsWorkspaceClipboardShortcutV1`, which the live source does not export.

## Targets

- `cargo test -p semio-s-artifact-stdio-xlsx-base-clipboard`, `-fill`, `-cell-entry`, `-data-panels`, `-data-region`, `-rules`, `-drawing-panels`, `-sheets`, `-sheet-panels`, `-delimited`, `-commands`, `-cell-value`, `-shared-formula`, `-mutations`.
- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`--test editor_laws --test mutation_laws`), Strict and Transitional editors.
- `cargo check -p semio-plugin`; `@semio-tech/framework-renderer-react:test` and typecheck.
- Python: `E/{🖌️fill,🎮️commands}/🧪️tests/🐍️oracle.py`, `E/📋️clipboard/{✨️special,🌐️html}/🧪️tests/🐍️oracle.py`, `E/📋️clipboard/🧪️tests/🔬️areas/🐍️oracle.py`.

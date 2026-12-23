# 📋️ Common brief for the four `tables` implementers

Read first: `/Users/ueli/Documents/semio/CLAUDE.md`, `../brief.md`, `../../plan.md`.
Your plugin directory is yours alone; do not edit another plugin, stdio or the framework (report what you need instead).

## Target
csv, tsv, xlsx, json: import AND export, each reachable in the editor. A cell is done only with: leaf under `🚪️io` composing the stdio codec; listed in `import_stdio_kinds()` / `export_stdio_kinds()` and in the io declaration/composition; editor command (file open and drop, format choice, English and German labels); language-neutral fixture, round trip, third-party oracle; anything the format cannot hold reported to the user as a diagnostic.
A cell that makes no sense is `n/a` with a one-line reason. Keep zip where it exists today. Correct kinds lists that disagree with the code.

## Spreadsheet import rules
- Columns are mapped by header name, any order; unknown columns are reported.
- A row that cannot be used is skipped and reported with its spreadsheet row number (header is row 1); it never aborts the other rows.
- One import is ONE undoable edit: emit document mutations in one `Emit` (no document reset, no replacing the whole document outside the mutation history). Data the table does not carry must survive (merge by id).
- TSV cannot hold tabs or newlines in a cell: report it.

## Shared helpers
- xlsx: `…stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::{XlsxTextSheet, text_sheets, build_text_xlsx}` (rows[i] is spreadsheet row i+1). Real file bytes come from stdio's `encode_xlsx` / `decode_xlsx` (xlsx base io); the io-mechanism entries follow their existing payload convention. Do not write another grid reader.
- csv: `decode_csv_with` / `encode_csv`; tsv: `decode_tsv` / `encode_tsv`; json: stdio json codec.
- File effects: `Effect::RequestFileOpen` (read_as "dataUrl" for binary) and `Effect::DownloadMediaExport` (base64 for binary). Reference: `✏️s/🔌️plugins/💠️lowpoly/…/✳️any/✏️editor/🎮️commands/📤️media/🦀️.rs` and that editor's manifest for drop.

## Rules
- No git command that changes anything. No branches, worktrees, commits. Claim files with `repo claim add` before editing; merge with others' changes, never revert them.
- Third-party crates are dev-dependencies only (test oracles: e.g. `csv`, `serde_json`, `zip`, `semio-s-artifact-stdio-xlsx-test-oracle`).
- No comments inside definitions; docstrings start with a fitting emoji; concise code; domain-driven folders; paths under 256 chars.
- Build only through repo: `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path <plugin Cargo.toml> -p <crate> --lib`. One build at a time for you. Run long ones in the background and write code meanwhile; a queue is normal. Logs go to `packages/tables/🗑️generated/`.
- Never ask the user anything; decide and note the decision.

## Report
Write `packages/tables/cells-<plugin>.md`: one row per cell (format × direction): done / gap / n/a + reason, the test that proves it, and the exact command and result. Mark untested or uncompiled cells as such, never as done. Your final message: a short summary plus that path.

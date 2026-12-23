# Lane exchange

`S` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Done (Rust written, not compiled)
- Response export: CSV with BOM, one column per question, matrix rows and vector parts separate, formula cells neutralised; JSON; XLSX. Chunked, cancellable.
- Backup `exportSnapshot {format: forms|json|zip, responses}`: chunked; refuses output over the 8 MiB import limit.
- `importForm` (file picker), `applyImport`, `cancelImport`: .forms, .json, .zip, question .csv through `import_entries()` of the io registry; localised refusal with row, column or path; preview in the document panel; one emit, so one undo.
- Import runs in turns (receive, read, one response per turn, plan) with progress and cancel. The preview is held in `FormsConfig.importPreview/importDocument`; content over 160 KiB is picked again to apply.
- Backup restore also restores description, welcome, thank-you and settings, and adds missing responses (never removes one).
- Registries: Rust `io()` and TS `ioEntries` held to `S/🚪️io/🧪️tests/🧫️fixtures/🔣️registry.json`; CSV and .forms text import added, XLSX import removed.
- Cargo deps changed; lock refreshed (exit 0, nothing left to lock).

## Ran
- `ts-tests.sh exch T/exchange-suite.test.ts`: 4 pass (registry, question CSV with d3-dsv and Ajv, response export with Ajv, config).
- JSON transport suite: 1 pass.
- Rust: nothing. No round had returned; the check request was stopped on finish mode.

## Open
- Compile and run the Rust tests; first `every_backup_format_reads_back` (export can be imported again).
- Unverified: whether a restore with hundreds of responses fits the store's per-publication batch limit.
- `.forms` text import parses in one turn (no stepped DSL parser); exported JSON and ZIP are read response by response.
- TypeScript has no import plan or preview twin (only question CSV, grid, registry and response export).
- Browser: file pick, preview panel, apply, undo and the three downloads not tried.
- Consumers suite: `@semio-tech/forms-js` not found (test-registration).

# vcs — table cells

State: code complete, NOT YET COMPILED (waiting for the Cargo.lock refresh, then `test --lib`).

| Format | Import | Export | Proof (written, not run) |
|---|---|---|---|
| csv | leaf + editor, by header | leaf + editor | `table_cases_import_by_header_and_report_by_row` (input written by the `csv` crate), `csv_round_trips_and_a_third_party_reader_agrees` |
| tsv | new leaf + editor, by header | new leaf + editor | same table cases, `tsv_export_is_read_by_a_third_party_and_reports_line_breaks` |
| xlsx | leaf + editor, by header | leaf + editor | table cases, `xlsx_round_trips_and_a_third_party_reader_agrees` (calamine) |
| json | leaf + editor (merged as mutations) | leaf + editor | `every_format_round_trips_as_a_file` |
| txt | leaf + editor | leaf + editor | `every_format_round_trips_as_a_file` |
| zip | leaf + editor | leaf + editor | `every_format_round_trips_as_a_file`, `zip_is_a_real_archive_of_the_exact_document` |

Editor: commands `exportFile` (format choice), `importFileRequest` (open), `importFile` (also the drop port); one import = one `Emit` of mutations.
Editor proof: `importing_a_file_is_one_undoable_edit` (+ command catalog / route laws in `✏️editor/🧪️tests/🔬️unit`).

Decisions:
- A bad `counter` keeps the current value and is reported for row 2; the rest of the row applies.
- The `schema` column cannot be changed by mutations: a differing value is reported and kept.
- Extra non-empty rows are reported and ignored (a vcs document is one record).
- Files are capped at 1 MiB.

Leaves are mounted in `🚪️io/🗿️artifacts/🦀️.rs` (inferences crate); record mapping `🚪️io/🧾️table`, file level `🚪️io/🔀️exchange`; kinds constants in `🧬️schema/📸️snapshot`.

## To resume
1. After the lock refresh, one queued build:
   `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml" -p semio-s-artifact-vcs-vcs-tests --lib`
2. Editor laws: package `✏️editor/🧪️tests/🔬️laws` (runs the editor unit tests).
3. `repo test-file -- "✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts"`.

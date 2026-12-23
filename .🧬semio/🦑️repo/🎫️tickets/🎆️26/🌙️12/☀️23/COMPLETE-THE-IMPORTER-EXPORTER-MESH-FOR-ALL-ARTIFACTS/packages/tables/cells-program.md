# program: table import/export cells

Status: code and tests written, NOT YET COMPILED OR RUN. Nothing below counts as done until a build and test run is recorded here.

## Resume notes

- Base: `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any`.
- Mapping and merge core: `🚪️io/📊️tables/🦀️.rs`. Leaves: `🚪️io/📥️import|📤️export/…`, mounted in the mutations crate (`🚪️io/💾️binary/🧬️mutations/📦️packages/🦀️rust/🦀️.rs`), re-exported by tests-exchange and panels.
- Editor: `✏️editor/🎮️commands/📤️exchange/🦀️.rs` (`exportProgram{format}`, `importProgramRequest`, `importProgram{name,payload}`; file drop; EN/DE).
- Tests: `🚪️io/🧪️tests/🔬️unit/🦀️.rs` with fixtures `🚪️io/🧪️tests/🧫️fixtures/{📊️registers,🚫️rejected}`; editor tests under `✏️editor/🧪️tests`.
- Kinds constants: `PROGRAM_IMPORT_STDIO_KINDS` / `PROGRAM_EXPORT_STDIO_KINDS` in `🧬️schema/🦀️.rs`.
- Lock refresh needed (requested from main): program and architect bridge workspaces (base64_codec in tests-exchange).
- Build log: `packages/tables/🗑️generated/program-test.log`.
- Claim `tables-program` on the artifact folder; release when done.

## Cells (all: implemented, untested)

| format | import | export | test (in `🚪️io/🧪️tests/🔬️unit`) |
|---|---|---|---|
| csv | implemented, untested | implemented, untested | register_table_round_trips_through_a_third_party_reader, unusable_rows_are_reported…, a_reexported_sheet_changes_nothing…, columns_map_by_name… |
| tsv | implemented, untested | implemented, untested | tsv_is_read_by_a_third_party… |
| xlsx | implemented, untested | implemented, untested | the_workbook_carries_every_field_both_ways, a_foreign_register_workbook_is_imported |
| zip | implemented, untested | implemented, untested | the_archive_round_trips_and_a_third_party_reads_it |
| json | implemented, untested | existing leaf, untested | json_and_architect_text_import_as_mutations |
| txt (.architect) | implemented, untested | existing leaf, untested | json_and_architect_text_import_as_mutations |

Zip import decided done: the archive holds every field of every table.

## Decisions

- A register sheet (csv, tsv) carries 7 columns; import merges by id, so other fields survive. Export reports this.
- One import is one edit made of mutations; the document is never reloaded.
- TSV: tabs and line breaks become spaces and are reported.

## Commands and results

- `repo test-file -- "✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts"`: two local attempts timed out (170 s, 175 s), no result.
- `fleet-when-fresh.sh … cargo check`: fleet store did not answer; no result.
- Local build: queued once, then stopped by me to wait for the Cargo.lock refresh; no compile result.
- `mesh-matrix.py`: program row complete (static reading only).

## Next step

After the program `Cargo.lock` lists `semio-framework-io-base64` under `semio-s-artifact-architect-program-tests-exchange`, run in the background:

```
repo capacity run --memory=1500 --language=en -- repo cargo --store=shared --configuration=prototype --language=en -- test --no-fail-fast --manifest-path "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.toml" -p semio-s-artifact-architect-program-mutations -p semio-s-artifact-architect-program-tests-exchange -p semio-s-artifact-architect-program-panels -p semio-s-artifact-architect-program-architect --lib
```

Then run the io-mesh test, record results here, delete `packages/tables/🗑️generated/program-*.log`, release the claim.

# 🔤️ report hubs-text (paused 2026-12-23, usage limits)

## State

Paused on the coordinator's instruction. Paths are relative to `.../🧿️semio/🏅️standards/🔖️v1/🪆️subsets`.

**No conversion edge has been added or registered yet.** The only change so far is the PPTX placeholder text fix.

## Done: placeholder text (`📽️presentation`)

`SlideShape::Placeholder` now has `blocks: Vec<DocBlock>`.

- Schema: Rust, TypeScript, proto comment, diff type and diff logic (apply, inverse, absorb), outline inference (placeholder text now counts).
- Codecs: text form is `H[frame,[kind,blocks]]`; grammars, ebnf, g4; SQLite schema gets `semio_presentation_placeholder.collection_id`, with Rust and TypeScript projection and reconstruction.
- PPTX import and export carry the placeholder text.
- Tests and fixtures: `"blocks": []` added to placeholder shapes in JSON fixtures, `blocks` in Rust constructors, Python oracle and Rust mutate test adapted, one new round-trip test `placeholder_text_survives_the_way_through_pptx`.

Outside my five subsets (needed for compile and parity, owner `✉️base` = hubs-geometry):

- `✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🫙️prefix/🦀️.rs` (two constructors)
- `✉️base` fixtures `🎛️complete-semantic.json` and `📽️apply-presentation-applied/{before,after}.json`

## Tests: nothing was compiled, no test ran

All the Rust, TypeScript and Python edits above are **written only**. The one test I started was cancelled three times while queued for machine capacity (exit 130), before compiling. The coordinator now runs it from the central list; I start no more builds.

Commands to run, narrowest first:

1. `repo test-rust --no-merge 'semio_s_artifact_stdio_semio_presentation_export::serializers::artifacts::pptx::v_ecma_376::any::tests::placeholder_text_survives_the_way_through_pptx'`
2. `repo test-rust 'semio_s_artifact_stdio_semio_presentation_export::serializers::artifacts::pptx::v_ecma_376::any::tests::maps_shapes_positions_and_placeholder_kind'`
3. `repo test-rust 'semio_s_artifact_stdio_semio_presentation_import::deserializers::artifacts::pptx::v_ecma_376::any::tests::maps_shapes_and_drops_other'`
4. `SEMIO_RECORD_SPEC_WRITE=1` on the `record_spec_law` test target of `semio-s-artifact-stdio-semio` (prints `RECORD-SPEC|📽️presentation|<json>`; put that into the stale record spec, keeping `annotations`)

Not yet worked out: the exact `repo` spelling for the other presentation laws (snapshot, mutations, diff, outline, SQLite, mutate-semio-presentation) and the base prefix test.

## Registration

`hub-pattern.md` now exists, but its constructor has not compiled yet, so nothing is registered. I wait for the coordinator.

## Known not up to date

- `📽️presentation/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` is stale (new field, new schema hash). `record_spec_law` will fail until it is regenerated with `SEMIO_RECORD_SPEC_WRITE=1` on that test (crate `semio-s-artifact-stdio-semio`, target `record_spec_law`).
- The committed `🎒️.pack.semio` and `🗣️.dsl.semio` assets that contain a placeholder (deck examples, also under `✉️base`) were not checked or rewritten.
- SQLite semantic fixtures (`🎛️semantic.json`, base `🎛️complete-semantic.json`): row and byte counts not updated for the extra collection row per placeholder; expect their laws to fail until corrected.
- Binary protocol description (`📡️.protocol.semio`) not reviewed for the new field.
- TypeScript not type-checked, Python oracle not run.

## Next

1. Finish the items above and run the presentation laws.
2. Hub edges as `Noticed` leaves, registered with `semio_io_conversion!` and `serializer_io_entry_of`/`deserializer_io_entry_of` (both exist already in `semio_plugin` and `✉️base`, even though `hub-pattern.md` is not written). No new crates needed:
   - document import/export: text<->document, table<->document (add deps on text, table, value models)
   - value import/export: table<->value, value<->text (add deps on table and text models)
   - presentation import/export: presentation<->document
3. Move the existing document, presentation and value format rows from `ComposerEntry` to `IoEntry`, with fidelity and notices for each loss.
4. New `io` import/export crates for text (txt, md) and table (csv, tsv, xlsx; use `XlsxSnapshot::project_workbook` and `build_minimal_xlsx`); add them to the stdio workspace and to `🧩️composition`.
5. Keep value<->csv: the direct edge also handles headerless lists, which the route through table does not.
6. Tests for quoted, multi-line and numeric cells.

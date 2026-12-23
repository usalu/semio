# Inputs lane (2026-12-23)

## For the answering lane
`ui::input(kind)`: `ui::InputKind::{Text, LongText, Number, Date, Color, File, Email, Url, Tel, Time, DateTime}` (wire `text longText number date color file email url tel time dateTime`).
- `.max_length(u32)`: Unicode scalar values (Text, LongText, Email, Url, Tel); renderers clip, the plugin still validates; helper `ui::ui_text_within_max_length(text, Option<u32>)`.
- `.max_bytes(u32)`: File, raw bytes, default and cap `ui::UI_INPUT_FILE_MAX_BYTES` = 3 MiB; `.accept(UiText)` unchanged.
- Time value `HH:MM`, date-time `YYYY-MM-DDTHH:MM`.

File answer: `value` = file name (empty when unanswered), bind `Trigger::Change`. The renderer fires it per chunk with `<authored args> + {name, mediaType, size: uint, payload, chunk, chunkCount}` (base64 without `data:`, at most 32768 chars). `ImportStaging` reassembles; the app gets ONE action `{payload, name, mediaType, size, <authored args>}`, no `value`. Removal (React only): same with empty `name`, `mediaType`, `payload` and `size` 0.
Renderer: one 24576-byte slice in memory, progress per chunk, Cancel (nothing reaches the app), next chunk only after the previous applied, visible refusal above the bound before any read.
3 MiB needs every limit to hold 4,194,304 chars plus args: `import_maximum_bytes` default is enough; `ANSWER_WIRE_BYTES` (1,114,112) and `MAX_FILE_BYTES` (524,288) in `S/✍️answering` and the stored-answer/mutation bounds are the answering lane's. Raise all or none.
Segmented select: radio group, `value ""` unselected (first option is the Tab stop), arrows on both axes and Home/End, the chosen one cannot be pressed off.

## Done
- Contract, builders, retained/kernel mirrors, TS types and wire codec, React (InputView, declarative controls, file field), wgpu (kinds, length clipping, file import with mediaType/size), accessibility row kinds, stories, en/de labels.
- Fixed on the way: ui `Input` controlled a file input (threw on pick); ImportStaging mixed pages of same-named files from two fields; radio groups ignored Up/Down.

## Ran
- bun: input-constraints (Ajv oracle) 2 pass; file-answer (Buffer oracle) 5 pass; focus-row-control 20 pass.
- vitest: Interpreter 263 pass (before the answering agent's focus test); ToggleGroup and Input 41 pass.
- tsc over the touched TS files: no error in them; other files have errors (125 total), among them i18n schema errors (`previousEntries`, `map`).
- Rust: written, NOT compiled. `inputs-ui` check (`lane-inputs-rust.sh`) still queued for memory; log `🗑️generated/rust/inputs-ui.log`.

## Open
- Compile and run the Rust tests (contract builder and fields, kernel file-open-import, wgpu picker-models and mirrored keyboard laws).
- Compile wgpu shell crates (shell-actions, shell-windows, ui-engine); they are not in the queued check.
- No Rust test for `input_file_import` in the wgpu shell; wgpu has no remove-file control.
- File path through the browser-actor `UiIntent` route (512-byte `UiText`) and a live browser pick: not verified.

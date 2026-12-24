# 📏️ layout

**Nothing below has been compiled or run.** Two `repo cargo check` attempts ended without reaching the compiler (lane pool waiting for disk; blocker reported), and the coordinator then stopped builds. Everything is verified by reading only.

Paths are relative to `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` (`IO`) unless stated.

## Test commands (run one at a time, in this order)

1. `repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-layout-layout-io --lib`
2. `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-io --test routes`
3. `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-io --test interchange`
4. `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout --lib`

## Leads

| # | Verdict | Done |
|---|---|---|
| 1 DXF returned as binary | holds (STEP too) | DXF composer row returns text; the STEP composer row is replaced by an edge that returns text |
| 2 `import_stdio_kinds`/`export_stdio_kinds` uncalled | holds for the two functions in `IO/🦀️.rs` | removed. The same-named manifest fields are unrelated |
| 3 `layout_snapshot_to_format_with` uncalled | **does not hold**: `IO/🔀️interchange/🧵️export/🦀️.rs` calls it with prepared cards | kept. The cold `layout_snapshot_to_format` draws cards synchronously; the drawing edge prepares them one cancellable job turn at a time |
| 4 `image-placeholder` missing for pdf, step, idml | holds for STEP only (it never writes pixels). PDF refuses an unembeddable picture with an error; IDML keeps the link | `export_losses` now emits `image-placeholder` and `image-dropped` for `step`/`stp`. Codes and signature unchanged |
| 5 no package arm in `import_document` | holds | `"zip"` arm in `IO/🔀️interchange/🗜️package/🦀️.rs`; declared sizes and member count are checked before inflation |

## Edges (`IO/🛤️routes/🦀️.rs`)

Declared fidelity is not yet proven by a run.

| Edge | Fidelity | Keeps | Diagnostics | Test in `routes` |
|---|---|---|---|---|
| layout -> drawing | Lossy | page order and size, frame position/size/rotation, text, pictures, cards drawn; y-down, no flip | `trace`, everything `export_losses(doc,"svg")` returns (incl. `card-refused.*`), `spreads-flattened` | round trip |
| drawing -> layout | Lossy | pages, rect/text/picture frames | `paths-dropped`, `text-bounds-estimated`, `paint-simplified`, `skew-dropped` | round trip |
| layout -> document | Lossy | page breaks, text flow with styles, pictures | `page-geometry`, `shape-dropped`, `card-dropped`, `image-placeholder` | round trip |
| document -> layout | Lossy | page breaks, text, pictures; A4 assumed | `page-geometry-assumed`, `lists-/tables-flattened`, `links-/underline-dropped`, `image-missing` | round trip |
| image -> layout | Lossy | first frame, one page of pixel size in pt | `image-frames-/profile-/metadata-dropped` | yes |
| zip -> layout | Semantic | the package's `document.json`; package assets are not read | none | independent ZIP rewrite |
| layout -> presentation | Lossy | one slide per page, text/picture positions; slides have no size or rotation | `page-geometry`, `rotation-/shape-/card-dropped` | yes |
| layout <-> json | Exact | whole snapshot | none | `serde_json` reader |
| layout <-> pdf, step, idml | Lossy | as `export_document`/`import_document` | their codes; adds `parent-frames-dropped` (pdf), `drawing-sources-dropped` (pdf/step import) | registration and route only; existing `interchange` tests cover the converters |

Position and size per page: only the drawing edges keep both. The document and presentation hubs have no page geometry, which is reported as a diagnostic.

To keep frames readable, the drawing carries two kinds of invisible (opacity 0) rectangles, `page-boundary` and `frame-bounds`, and text size in the text metadata. A DXF/DWG written from the hub drawing has no opacity and would show those rectangles.

Composer rows removed: pdf, idml, json, step (with their capability rows). svg, png, dxf, dwg rows stay because the drawing hub has no `IoEntry` edges to those formats yet; remove them when it does.

TypeScript mirror `IO/🟦️.ts`, parity fixture `IO/🧪️tests/🧫️fixtures/📇️descriptor-parity.json`, Rust parity test in `routes`.

## Open or not verified

- Compile and all tests (above).
- **Registration is a stopgap**: layout still uses the old declaration builder, which has no io channel, so the artifact's `declaration()` calls `io_register`. The clean fix is an `.io_entries()` builder method (runtime session) or moving layout to the declaration tree, which needs the composition owned by the other layout session.
- Committed package descriptor under `🌎️hub/🧩️compositions/📏️layout` not regenerated (theirs); it still lists the removed composer rows.
- Other session: `export_losses(doc,"step")` now returns image codes; check their export report tests. Edges not confirmed compiling, so they have not been told so.
- Frame groups (not landed): map both ways, extend the witness fixture (`IO/🛤️routes/🧫️fixtures/🔣️.json` will need `groups`).
- Refused-card test: waiting for the other session.
- No TypeScript test runs the parity fixture.
- PDF export omits parent-page frames; the fix is in the pdf leaf the other session owns.

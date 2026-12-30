# 09 retained export

`09-retained-export.patch` applies on top of the stack (listed in `generation3d-next/apply-all.sh` after `2d:06-journeys`). **Nothing was compiled or run.** The fixture was not validated by a schema library (none available without a repo run).

## Finding (by reading the live tree plus the stack on a scratch copy)

- The editor's retained work already exports all four formats once 01 is applied: it writes through the same `DrawingWriter` rows. Live, without the stack, it is the SVG/format table before 01.
- Several and nested drawings: the selector walks lists and dictionaries of every output wire, once per handle, in wire order, to depth 32. It reads the same channel values as the composer path.
- Gradients, clips, dashes and notices reach the writers through `Page`; notices leave as one `en: … | de: …` `Notify` line.
- Gaps: retained refusals were English only; no test drove the stepped path (several drawings, PDF/PNG/DXF, cancel).

## Patch

- New `📤️svg-file/👣️steps` in the `svg-publication` crate: `ExportSteps` (one wire, one drawing or one writer turn; stage and preview; release). The editor work only keeps the evaluation lease and calls it.
- Refusals in English and German: evaluation failed, no drawing, nesting too deep, and the three drawing-frame errors.
- Shared case `👣️steps/🧪️tests/🔣️.json` (schema, Rust test, TS test). Rust drives the steps for all four formats over nested and repeated drawings with gradient, dash and clip; checks stage order, notices, release at every turn and refusal wording. Outside readers: resvg (SVG, PNG decode) and hayro (PDF) sample the same pixels. TS checks schema (Ajv) and delivery order.
- Manifests: `resvg 0.45.1`, `hayro 0.4.0` in the generation2d workspace; dev-dependencies of `svg-publication` + `resvg`, `hayro`, `semio-framework-io-base64`. Both versions are already in `✏️s/Cargo.lock`; refresh locks.

## To run

`semio-s-artifact-procedural-2d-svg-publication` tests (Rust), `👣️steps/🧪️tests/🟦️.test.ts`, `drawing-frame` tests, check of the generation2d editor crate.

## Open

- PDF and DXF encoding and each PNG node are one uninterruptible turn (as noted in 01); cancel takes effect between turns.
- The stage preview is a static text: no counts or fraction.
- DXF is checked by notice codes and `EOF` only, no outside DXF reader.
- The close demand does not count the drawing or raster a `PageWriter` holds between turns.
- The editor job itself (lease, grants, cancel through the job) has no end-to-end test.

## Review (second reader, by reading only; nothing compiled or run)

- Patch unchanged: no compile error or behaviour change found. Read against the stack up to 09: `ExportSteps` signatures and borrows, `render_scene_json(&str) -> String`, imports, test helpers and struct literals, 13-level base64 path, Cargo.lock versions of `resvg`/`hayro`; both are dev-dependencies only.
- Step, cancel and release logic is the previous editor code moved unchanged; no new refusal; the refusals this patch touches read en and de; no test asserts the old English strings.
- 10-style-operators adds `PageItem::evenodd` from an optional `fillRule`, so the shared case stays valid after it.
- Not verified: `resvg`/`hayro` APIs beyond the uses already in the tree (no crate sources on this Mac); the sample colours and empty PDF/PNG notice lists need the test run; `bun`/`jsonschema` unavailable.
- Open, outside this patch: rasterizer and codec errors are passed on with `to_string()` and may name one language only; a drawing whose nodes paint nothing is still refused by the frame ("no drawing").

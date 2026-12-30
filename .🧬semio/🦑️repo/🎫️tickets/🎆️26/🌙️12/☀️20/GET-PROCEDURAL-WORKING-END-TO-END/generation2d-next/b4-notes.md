# 📏️ b4: the generation2d document length unit (patch only)

`b4-length-unit.patch`, one patch, `patch -p1 -F0`. Apply on the live tree (stack A applied) **after `2d:18-dxf-import`** (both edit the drawing import and its cases). Add `2d:b4-length-unit` to `apply-b.sh` after it; `apply-*.sh` not edited. No patch of stack A or B added a `lengthUnit` before.

## Behaviour
- `lengthUnit` (`mm cm m km in ft`) is required on the document: snapshot, diff, artifact; no default on read, unknown symbols refused at every decoder. New documents and the two shipped `.dsl.semio` examples state `mm`. The type is the framework `LengthUnit`; the field holds its canonical symbol.
- New mutation `change-length-unit` (binary tag 17): sets the unit, rescales nothing, inverse restores; en/de label; refused for other symbols.
- Export: SVG width/height in the unit (m, km as mm; ft as in), viewBox in document units; PDF page in real size; DXF states `$INSUNITS`. PNG stays one pixel per unit.
- Import: SVG (width/viewBox, px pt pc mm cm in Q), DXF (`$INSUNITS`) and PDF (points) are converted into the document unit; notices `import.drawing.units-converted` / `units-unstated` (en, de). DWG: unstated.
- Evaluation: unchanged. Graph numbers already are document units, and no `Expr` literal reaches generation2d or flow today (no crate there depends on the expression module), so there is nothing to convert yet.

## Shared with generation3d
`🫀️foundation/🧬️generation/🪶️sqlite`: `project`/`reconstruct` keep their signatures; `project_document`/`reconstruct_document` add the unit column. `GenerationNative` gains `document_unit` and an `assemble` argument, `GenerationFields` a `length_unit`; the 3D codec is updated in this patch (`None`). The provisional fold gains `UnchangedProjectionFold`.

## Not done
- No command or inspector control dispatches `change-length-unit`: the unit can be changed by mutation, not from the UI.
- No DWG export exists for generation2d.
- The 16-unit page margin and the 1.0 flattening tolerance of page bounds are still plain numbers in the document unit (large in m or km).
- Nothing compiled. Changed Rust parses with rustfmt, TypeScript with the TS parser, JSON loads; only the mathjs rows were executed (node). Python oracle, bun and cargo tests not run.

## After applying
1. Lock refresh (new dependency `semio-framework-expression` of `semio-s-artifact-procedural-2d-model`): `sh <ticket>/refresh-locks.sh <minutes>`.
2. Regenerate the generation2d component descriptors after the build (as for stack A; not edited here). No committed binary fixture of generation2d changes.
3. Tests: crates `semio-framework-expression`, `semio-s-procedural-core-generation-sqlite*`, `…procedural-2d-{model,mutations,io,io-text,editor,svg-publication}`, `…procedural-3d-*` (sqlite), the composition laws `generation2d-mounted-svg`/`-example-export`; TS `🧮️expression/🧪️tests/🔬️length-units`, sqlite `🟦️.ts`, svg-page `🟦️.test.ts`; Python `🌀️mutate-procedural-2d-1`.
4. Watch: PDF sampling in the export-steps law and the usvg page-size law are new and unproven; the semantic-cell byte bound of 2D is 2 above the shared fixture (the unit text).

## Review (Dec 23, second reader)

Fixed in `b4-length-unit.patch`:
- **Native decode byte bound:** encode subtracted the unit bytes, but the borrowed census (`🚦️native/📏️rows`) did not count record field 8, so the 2d semantic-cells law would have accepted a short native decode. The census now counts it.
- **Text diff fixture and law:** `Generation2dDiff` encodes `lengthUnit`, the committed cases did not. Added field id 8, the value to all seven cases (`km` in `all`) and the id to the law.
- **`🧬️schema/🛰️.proto`:** `length_unit` sat below the trailing `// @state config` comment; moved above it.

Read without finding a compile error: struct literals of snapshot, artifact, diff and `GenerationFields` (3d included), mutation match arms, binary tag 17, mounted decoder field 8, DSL mirror, sqlite Rust and TS, export and import signatures, `Cargo.toml` path, snapshot and diff fixtures. The stack in `apply-b.sh` order with b4 after 18, then b5 and b6, applies to a scratch copy with `-F0 -E`. No cargo, bun or fleet run.

Seen, not b4: the production ingress law still asserts 14 mutation variants of 18.

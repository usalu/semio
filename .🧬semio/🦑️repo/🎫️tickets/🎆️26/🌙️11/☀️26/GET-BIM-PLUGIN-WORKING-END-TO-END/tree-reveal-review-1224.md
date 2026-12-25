# 🔎️ Second reading of the tree row reveal in `~/.frz/ccx` (2026-12-24)

Read only for Rust: no cargo, no build, no `tsc`, no git. Code changed in ccx for one reason: the size gate.

## Reveal change (`tree-reveal-ccx-1224.patch`)

No compile error and no decoder mismatch found.

- Every `TreeWindow`, `UiTreeWindow`, `TreeWindowContainerMeasure`, `TreeWindows` and `ShellState` literal or pattern in ccx carries the new fields.
- Signatures and borrows of the BIM outliner, views, library, families and classification panels, the window kit and the wgpu engine and dock match their callees.
- Field names and optionality agree across contract, declaration, kernel JSON mirror, field visitor, typed TS decoder, generated TS and schema projection.
- Without `revealed` the guest stamps nothing, the decoder omits the keys and neither host scrolls.
- Not read line by line: the Interpreter test kit diffs and the gis, fem, forms and layout test diffs (their struct literals were checked by text search).

## Size gate: two crates would have stopped the BIM component (not caused by the reveal)

The gate is `admitCargoSourceBoundariesV1` (`🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts`). It refuses before compile any workspace unit over 4000 lines, 262,144 bytes or 32 files, unless `⚡️caching/🔣️policy.json` lists a unit limit. A crate's own metadata can only tighten it.

Measured with the repo's own source reader (wasm32 cfg, default features) over the 1,122 workspace crates reachable from `semio-hub-bim-component`:

| Crate | ccx before (lines / bytes) | after | New crate (lines / bytes) |
| --- | --- | --- | --- |
| `semio-s-artifact-stdio-dxf-snapshot` | 5275 / 264,825 | 3341 / 180,251 | `semio-s-artifact-stdio-dxf-drawing` 1932 / 84,671 |
| `semio-s-artifact-stdio-pdf-mut-family-11` | 4281 / 267,282 | 3511 / 235,183 | `semio-s-artifact-stdio-pdf-page-drawing` 769 / 32,293 |

After the split no crate of that closure is over. `bim-1223e` had both DXF and PDF within limits.

Split (`tree-reveal-review-ccx-1224.patch`, `patch -p1`, reproduces ccx from the before-copies):

- DXF: the `📐️drawing` folder is its own crate, downstream of `dxf-snapshot`. The three users (`bim-model-underlay-import` and its test, semio `cad` import) now name the new crate. No re-export is left in `dxf-snapshot`.
- PDF: the `📐️drawing` folder is its own crate, upstream of `mut-family-11`, which re-exports it as `io::import::drawing` (no user changed). Its unit test is now mounted in the family crate, because it needs `decode_pdf`.
- Also: two plugin workspace member lists, `📋️build-owners.json`, and hand-edited `Cargo.lock` files (63 written). The component build runs `cargo --locked`.

**Open:** neither new crate nor the lock edits have met a compiler. Run a `--locked` check of the component before the long build.

## `~/.frz/ccy` and live

- `ccy` has the same two breaches (DXF 5304 / 266,064; PDF 4281 / 267,282). This patch was not applied there.
- Live is within limits for both.

## Over the gate but not in the component

- `semio-ui-retained-tree-tree` 4408 (live 4406, `bim-1223e` 3635), `semio-framework-surface-paint` 4630 and `semio-renderer-projected-linework` 5369 are all in every wgpu renderer graph. The last two are just as large in live. Any wgpu check through `repo cargo` would be refused, with or without the reveal.
- Not split: the component does not depend on them, the website uses the React renderer, and splitting one of the three would not make a wgpu check pass.
- For `retained-tree-tree` the split is easy: `🎨️paint-content` and `🧊️canvas-content` are free-function modules (about 700 lines).
- Further plugin and framework crates outside the closure are over too (wfc, gis, layout, lowpoly, trinity, fem, `semio-framework-3d`).

`dispatch-context` is at 3931 of 4000: inside the gate, 69 lines left.

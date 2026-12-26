# 🧾️ DWG follow-up report (2026-12-24)

All edits are in `/private/tmp/dwg-next`. **Nothing was compiled or run** (no cargo by instruction). Signatures were read by hand.
`AC = 🏅️standards/🔟ac1024/🪆️subsets/✳️any`.

## Done
1. **Overwrite guard.** The reader records lost content as custom document properties `semio.not-loaded:<kind>` = count
   (`AC/🧬️schema/📸️snapshot`: `record_not_loaded`, `not_loaded`, `without_not_loaded`; `AC/🚪️io/📥️import`). No schema change; it survives
   reload and every representation. `encode_natural_file` refuses (EN + DE, lists kinds). Sheet-tab warning, "Missing content"
   section and the command `save-copy-without-missing-content` in the Sheets and Blocks panel.
2. **Export text.** New `AC/✏️editor/📤️export/🔤️outline`: framework font engine (the one the stdio drawing pdf/png export uses), fallback over
   Share Tech Mono, Anta, Libertinus Serif, Noto Emoji, Libertinus Math and Mono. PNG fills outlines (non-zero rule); PDF writes vector
   outlines marked with `/ActualText`. The 8×8 bitmap faces are removed. CJK and other uncovered scripts draw the missing-glyph box.
   **Added data, before code:** catalog fonts 1,833,984 B + Math/Mono 648,112 B + Unicode tables 282,392 B = **2,764,488 B** (not measured
   in a built component). Dropping Math and Mono saves 648 KB and loses 1,369 code points, mostly mathematical letters.
3. **DXF.** Own AC1021 (UTF-8) writer `AC/✏️editor/📤️export/🗂️dxf`: BLOCKS + INSERT/MINSERT with ATTRIB, HATCH (boundaries and
   pattern lines), SOLID, solid HATCH for filled areas, DIMENSION with its block, native curves, text and layers. The R12 dependency is gone.
4. **Paste.** `switch-space` writes the interaction domain `dwg-space`; `paste_placement` reads it. No framework change.
5. **Large drawings.** Scene cache hits by pinned content revision (no drawing comparison); pointer gestures dirty the canvas only;
   panels use a per-revision index; block pictures are redrawn only when their sources change; overlays use `items_of`; bounds are cached.

## Not done or limited
- Each canvas repaint still builds and sends the whole retained `layersJson` (memoised, but copied): `Canvas2dScene` requires it.
- `interaction_topology` still lists every entity whenever the framework asks.
- After each edit: one O(n) scene diff, snapshot clone, repaint and panel index.
- Exports have no progress or cancel.
- No third-party reader checked the DXF or PDF (no ezdxf installed, no download). ttf-parser checks glyph advances only.
- Fallback DXF geometry (leader, meshes, viewports, 2D/3D polylines) comes from the drawn scene, so hidden layers omit it.
- No performance measurement with 100,000 entities.

## A compiler must confirm
- `Cargo.lock` needs one unlocked run: new editor dependencies `semio-framework-2d-engine`, `-2d-text-font{,-catalog,-run,-shape-unicode}`,
  dev `ttf-parser`; `semio-s-artifact-stdio-dxf-snapshot` removed.
- `include_bytes!` paths in `🔤️outline` assume the repository layout.
- Lifetimes and closures in `🗂️dxf`; font engine calls in `🔤️outline`.
- That `canonical_base_revision` changes with every document change (the scene cache relies on it, plus the object count).
- That the framework accepts interaction writes to the second domain, so paste sees the shown space in the running app.
- Run tests: `-p semio-s-artifact-stdio-dwg-editor`, `…-dwg-editor-ac1018`, `…-dwg-read`, `…-dwg-write`.

## Changed files (under AC)
`🧬️schema/📸️snapshot/🦀️.rs`, `🚪️io/📥️import/🦀️.rs`, `🎬️scene/🦀️.rs` (`items_of` public), `👁️viewer/{🦀️.rs,🖼️canvas,🎭️modes/…/🪟️main}`,
`✏️editor/{🦀️.rs,🎮️commands,🕹️interaction(+tests),📌️panels,📋️clipboard,🎭️modes/…/🪟️main}`, `✏️editor/📤️export/{🦀️.rs,🧪️tests}`,
new `📤️export/{🔤️outline,🗂️dxf,🧫️fixtures}`, deleted `📤️export/🔡️glyphs`, `✏️editor/{🧪️tests/🔬️unit,🧫️fixtures/🛑️not-loaded}`,
`✏️editor/📦️packages/🦀️rust/Cargo.toml`.

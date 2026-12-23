# 🔁️ Dec 22, second round

## Failures first

- Reading suggests that a single draw edit whose encoded batch exceeds 262,144 bytes faults whole (`🧾️hub-atomic-groups.md`). If so, the chunked paste above about 430 layers and any larger image do not reach a shared or folder document; chunking into mutations does not help, because they are still one edit. Confirm by test.

- Unrun since this round: large-paste chunking (clipboard job phase 41), copy as SVG/PNG, paste in front/behind, replace image, the SVG round-trip readers. No test covers the chunked paste job itself.
- Stroke `color` under a gradient, conic or pattern stroke is not emitted by the writers, so it comes back as the first stop (black for a pattern).
- Patterns other than one image filling the tile, `objectBoundingBox` clip paths and `clip-path` on a `clipPath` are only named in the import notice. A foreign filter or mask region smaller than its content is ignored without notice.
- A mixed drop with a JPEG or a PNG over 1 MiB takes more than one undo step (the paste payload is capped at 1 MiB of text); the interface says so.
- Paste in front/behind does not apply to an image file from the system clipboard. Replace Image is in the context menu only; the three new commands have no shortcut.
- A group above 1,024 layers that carries a mask stays one chunk.

## What a user can now do

- Paste or drop SVGs of any layer count: over 1,024 layers they are inserted in chunks within one undo step. Groups deeper than 32 levels are merged into their parent with their transforms, and a notice says so.
- Import SVG with combinator, compound and attribute selectors, specificity, order and `!important`.
- Round-trip conic and pattern paint, clip paths, shadow and blur, cropped images.
- Copy as SVG / Copy as PNG, Paste in Front / Behind, Replace Image (keeps size and crop), in EN and DE.

Fixed after test runs: embedded PNGs were all refused (decode limits missing).

Durability: see `💾️durability.md`.

---

# 🔁️ Draw file exchange (2026-12-22)

## Failures and open items first
- **I ran no test, typecheck or build.** Rust has never been compiled. The coordinator ran tests centrally: `export-document` passed; the SVG import TS test failed to load (missing `parseEditableSvgPathPrefix`). That export and its Rust counterparts (importer `geometry()`, stdio `path_data_prefix`/`points_prefix`) had never landed; they are written now. A rerun has not been reported yet.
- Not covered by any test: pointer position of drops in a real browser (`📍️surface-point`, `📐️Canvas2dHost`), multi-document paste in the clipboard job, its truncation notice, `x`/`y` of `importImage`, export selection and backdrop in Rust.
- A multi-file drop is one undo step only while its markup fits 1 MiB (the clipboard limit). JPEG files and larger PNGs are imported one by one, each its own undo step; the shell says so.
- Pasting SVG keeps at most 1024 layers and 32 levels and names the number left out. It is not chunked past that limit; large files go through Import SVG.
- The export/import round-trip rows depend on the SVG writers of the stroke/compositing agents. The TS plan copy now keeps stroke paint.
- A clip path or mask is imported as an extra group around the element, so export then import adds one nesting level. Not imported, but reported: `objectBoundingBox` clip/mask units, clip/mask on the root `<svg>`, a clipped clip path, any filter other than blur and drop shadow.
- Radial gradients stay radial only when the transform keeps circles and the focal point is the centre.
- A negative arc radius drops the whole path in Rust and truncates it in TS.
- The text agent (aa3cfb07400378c9a) was asked to review the replacement of `text_block` in `📄️document/🦀️.rs`; no answer yet.

## What a user can now do
- Import SVG from Inkscape, Illustrator and Figma, with an EN/DE notice counting what was left out; gradient strokes stay gradients; Gaussian blur, drop shadows (also the offset/blur/merge chains), clip paths and alpha/luminance masks arrive as compositing settings.
- One invalid path or points value no longer fails a file: it is drawn up to the error and counted.
- Paste SVG text as new layers; drop SVG, PNG and JPEG on the canvas at the pointer; several files land side by side.
- Export PNG, SVG or PDF of the whole drawing or the selection only, with a transparent or white background; PNG at a chosen scale with a size refusal.

## Publication contracts (checked by reading)
`importSvg` stays `HostOnly`; `Notify` is a host effect and needs no lane. The reserved paste job may emit `Notify` (`CompletionEffect::supported` lists it; for agents "a notice" is held beside carried operations). Nothing was missing.

## Files
Under `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:
- `🚪️io/📥️import/…/🎨️svg/🔖️1.1/✳️any/`: `📄️document/` (`🟦️.ts`, `🦀️.rs`, `🧾️source`, `🎨️style`, `📢️report`, tests, `🧰️features.json`, `🔣️.json`), `🛤️path/🟦️.ts`
- `🚪️io/📤️export/📦️owned/🦀️.rs` and tests; both `Cargo.toml` of import and editor packages
- `✏️editor/`: `📥️import-svg/🧵️admission`, `📥️import-image` (command, publication, schema, TS, test literals), `📤️export-document`, `📋️clipboard/🧵️job` (+ `🎨️svg/🦀️.rs`), `🛂️manifest`
- `🧬️schema/🎬️scene`: `👁️view/🦀️.rs` (+ `✂️isolate` test), `📋️prepare` (Rust, TS)

Outside draw:
- stdio SVG `🧮️attributes` (+ `🚦️controlled`)
- shell: `🖼️media-clipboard` (+ test), new `📍️surface-point`, `📐️Canvas2dHost`, `🛬️natural-file-drop` (+ new `🧩️placement`), `🧭️input-funnel`, `🔸️document-transfer-ref`

## Test files to run
- `✏️s/…/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🔬️unit/🟦️.ts`
- `✏️s/…/✏️editor/🎮️commands/📤️export-document/🧪️tests/🔬️unit/🟦️.ts`
- `🧰️framework/…/🧱️elements/🏛️ShellHost/🧪️tests/🛬️natural-file-drop-placement/🟦️.ts`
- `🧰️framework/…/🧑‍🎨engine/🧪️tests/🛬️natural-file-drop/🟦️.ts`
- `🧰️framework/…/🛠️ShellHelpers/🖼️media-clipboard/🧪️tests/🟦️.ts`
- Rust, once cargo works: draw import, export, editor, scene view; stdio svg

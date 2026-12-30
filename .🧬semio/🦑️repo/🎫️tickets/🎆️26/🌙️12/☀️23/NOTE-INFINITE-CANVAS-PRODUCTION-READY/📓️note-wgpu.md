# 📓 note-wgpu (newest first)

## 2026-12-24 state: written, NOT compiled, NOT run, never seen on screen

No cargo command finished for this lane. The one queued run was terminated before compiling (exit 143). Only bracket counts and the source-boundary counter were checked.

### Run this first
`sh "<ticket>/🔒️build-gate.sh" repo cargo --store=shared --configuration=prototype --parallelism=3 -- test -p semio-renderer-wgpu-scene-ink --lib`
Then, same prefix: `check --tests -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-ui-engine-tests`.

### Done
- New crate `semio-renderer-wgpu-scene-ink-model` (`🎯️targets/🧊️wgpu/🖋️scene-ink-model`): document model, spatial index, geometry, pen, text, preview. Needed because scene-ink alone reached 4740 active lines of a 4000 budget. Now 2088 (model), 2669 (ink), 3608 (ink lib-test). Registered in both `Cargo.toml`, `Cargo.lock`, `📋️build-owners.json`, `🔒️dependencies.json`.
- 16 KiB / 256 limits gone: one parse per revision in budgeted steps with reuse of unchanged blocks, spatial index, viewport-only paint in chunks, large actions use the retained action lane.
- Localized (en, de) error state for a document that does not parse.
- Paint: styled runs, contain images, smoothed round strokes, tables, math as source, groups, rotation in paint, hit test and selection frame.
- Preview vocabulary including `stack` and `clock`, regions, connectors, unknown-widget placeholder, widget inputs.
- Gestures: wheel pan/zoom as the shared model law, locked blocks, group drag, resize, rotate, snapping with guides, marquee (contain left-to-right), pencil simplification, the React key map (nudge, resize, rotate, delete, duplicate, group, reorder, select all, focus order, zoom, cut).
- Links open for http, https, mailto only (`🛡️ink-link-safety`).
- Tests: `🎞️Scenes/🧪️tests/🔬️wgpu-ink-surface` on the shared fixtures; the clipboard test follows the new fixture contract.

### Clipboard flavour
The native clipboard (`ClipboardContent` is text or RGBA image; `ClipboardIoOperation` writes one string; `arboard` 3 has no custom formats) cannot carry `application/x-semio-ink+json`. Native copy now puts readable text on the system clipboard and keeps the block payload, with assets, in the process; pasting that same text in the same process restores the blocks. A web copy pasted into native, and a paste into a second native process, stay plain text. Fixing that needs multi-format read and write ports per platform in the UI hosting layer.

### Changed tests (the old law was the removed limit or the old contract)
- `🧊️wgpu-standalone`: the fixed `u16`-span storage assertion and cursor test now assert the scene model, same expected order.
- `🔬️wgpu-ink-canvas`: copy expects `expectedText` and `expectedAssetKeys`.

### Open
- Not ported: alt-drag duplicate, edge auto-pan, touch pinch, pen pressure, drop and URL import (`importContent`), table row/column editing, math editing.
- Screen readers: regions are registered hits without accessible names; the shell has no channel for them. The clock has no `timer` role.
- Links do not open in the wasm build.
- React preview: cards inside a column inside a columns container are not draggable there (`container = !item && isContainer`); native treats a box as both.
- The sealed repo graph must pick up the new crate.

### Outside the ink files
`SceneIntentEvent::Scroll` gained `delta_x` (the canvas2d arm already read it), `app_now_ms` re-exported by scene-state, two lines in frame-actions for the clock wake-up.

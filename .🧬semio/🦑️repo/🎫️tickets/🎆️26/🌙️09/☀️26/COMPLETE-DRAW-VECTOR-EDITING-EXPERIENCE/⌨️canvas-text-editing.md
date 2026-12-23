# ⌨️ On-canvas text editing (draw)

## Failures and open work
- **Nothing has been compiled, typechecked or run.**
- **The limit is the editor's, not yet the whole document's.** One text holds 16 KiB when typed, pasted or committed. The scene preparation also caps all glyph outlines of a drawing at 65 536 segments, which a few thousand glyphs reach; a commit past that is not refused by the field.
- **Accessibility layer (wgpu) lacks a text selection**: `AccessibilityProjectionNode` has no anchor/focus offsets and no way to set them. The field node carries name, role, value and rectangle; assistive technology can replace the whole value only.
- Browser wgpu: the page reports window blur but no focus, so the caret blinks again at the next key, press or input.
- wgpu: IME on Windows/Linux and native paste are untried.
- Along a path: Up/Down move between hard lines only by arc length; the React field's IME window sits at the caret without rotating.
- A refused paste arrives as a notification (EN/DE); the field itself shows no mark.
- The paragraph cache holds one draft per thread; the font's first admission is unmeasured.
- The React test takes advances from opentype.js on the shipped Anta face, not from the engine.

## Cargo.lock entries needed
- `semio-ui-scene-plane` → `semio-framework-value`
- `semio-s-artifact-draw-drawing-editor-tool` → `semio-ui-scene`
- `semio-renderer-wgpu-scene-state` → `semio-ui-scene-plane`
- `semio-renderer-wgpu-frame-actions` → `semio-renderer-wgpu-scene-state`
- `semio-s-artifact-draw-drawing-scene`: `semio-ui-scene` moved from dev to normal dependency (no new lock edge)

## Design
- One length rule (contract `limit`, UTF-8 bytes): the field takes text whole or not at all, keeps what was typed and reports `refused`; draw answers with a notification and refuses the same at commit.
- Text on a path is edited along it: every caret stop carries `frame` `[x, y, tx, ty]` from aa3cfb07400378c9a's measured path and `GlyphPlacement`; caret, selection quads and nearest-arc hit testing are shared Rust/TS functions over one `curve` fixture.
- wgpu redraws an open field only at the next blink change (`canvas_text_wake`, deadline `CANVAS_CARET_CLOCK`), never without focus, with a selection or under reduced motion.
- Contract `semio.canvas2d.text-overlay` (`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay`): `TextOverlay` (id, value, transform, width, style, label, escape, closing, actions), `TextOverlaySession` (sync/input/commit/cancel/escape), camera placement, engine `lines` (per line: top, height, caret stops as UTF-16 offset and x), caret/hit/vertical/selection functions (Rust and TS over one corpus) and, for hosts without a native field, `TextOverlayField` (selection, composition, undo). Rust, TS, JSON schema, GraphQL, proto.
- Transport: the canvas2d meta layer carries `textEdit`; while editing, the edited text's own scene nodes carry the draft glyphs, so paint order, groups, opacity, blend mode, fill (gradients too) and stroke (also aligned strokes) are the committed ones. No new scene field, no host-side hiding.
- Draft: window transient `textEdit` (local, ephemeral). The document changes only on commit: one `updateText`, or one added layer. Blank new text and unchanged text are no edit. A removed or locked target commits the typed text as a new layer.
- Entry: text tool (T) click = point text (or edit the text hit), drag = box (`typography.boxWidth`); double-click or Enter on one selected text under a picking tool; action `editText`.
- Layout: `layout_draft_text` runs the committed text's paragraph engine, fonts and style on the draft. Paragraphs are laid out one by one and cached, so a keystroke runs the engine for the changed paragraph only (`turns` counts it). The canvas paints the glyph outlines (a new text: `overlay:text-draft`), so neither host paints text and both wrap as the final text does.
- React host: an unpainted textarea owns IME, clipboard, native undo and the accessible name; caret, selection, clicks, drag, double and triple click, ArrowUp/Down and Home/End follow the engine lines. Escape, mod+Enter, blur and outside press commit. Canvas shortcuts and space-pan skip editable targets.
- wgpu host: `canvas_text_*` (scene state) owns all keys, pointer, text input, IME and paged paste while open, and paints selection, composition underline and the caret (blinking, still under reduced motion). It exposes a textbox node with name and value; the gumball is hidden. React: same blink rule, gumball hidden.

## Files
- wgpu accessibility: `🗣️Interpreter/…/🔬️introspection/🔤️canvas-text-accessibility/**` and its dispatch.
- Engine layout: `🧬️schema/🎬️scene/🔤️text/✍️draft/**` (one `mod` line in `🔤️text/🦀️.rs`), its `Cargo.toml`.
- wgpu: `🎭️scene-state/{🔤️text-field/**, 🦀️.rs, Cargo.toml}`, canvas2d render and layer wire (`editing`), `🎮️interaction-state`, `🎞️frame-generation-and-os-host`, `🚀️native-winit-app`, input `ClipboardIntentRecipient::Canvas` and its delivery, `frame-actions/Cargo.toml`.
- Framework: `🎬️scene/🔤️text-overlay/**`; exports in `🎬️scene/🟦️.ts`, `🖼️plane/🦀️.rs`, `📦️packages/🦀️rust/🦀️.rs`.
- React: `📐️Canvas2dHost/{🔤️text-overlay/🟦️.tsx, 🟦️.tsx, 🔶️scene/🟦️.tsx, 🧭️navigation/🟦️.ts, 🎨️paint/🟦️.ts, 🗂️layers-session/🟦️.ts}`.
- Draw tool: `🖱️canvas-pointer-down/{🔤️text-edit/**, 🛠️canvas-tool, 🎯️tool-context, 🖌️drawing-session}`.
- Draw editor: `🎮️commands/{🔤️text-edit, 🦀️.rs, 🖱️canvas-double-click, ✅️canvas-commit-draft}`, `🦀️.rs`, `🖐️gesture-owners`, `🧾️bounded-commands`, `🔏️proof-catalogs`, `🛂️manifest`, `🖥️play-app`, `🎭️modes/✏️edit/🪟️windows/🖼️canvas/{🦀️.rs, 🫧️transient/**, 🎚️config fixtures}`, `🪛️utilities/🎬️actions/**`, `🧬️schema/🦀️.rs` (`DRAWING_UTILITY_IDS`).

## Test files to run
- `…/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🧪️tests/✍️draft/🦀️.rs` (draft keeps the text's paint)
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🟦️.ts` and `🦀️.rs`
- `…/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/🔤️text-field/🧪️tests/🦀️.rs`
- `…/🧬️schema/🎬️scene/🔤️text/✍️draft/🧪️tests/🦀️.rs` (offsets corpus, rustybuzz oracle)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🔤️text-overlay/🟦️.tsx` (added to the React vitest config)
- `…/🖱️canvas-pointer-down/🔤️text-edit/🧪️tests/🟦️.ts` and `🦀️.rs`
- `…/✏️editor/🧪️tests/🥣️companion/🦀️.rs` (target of the gesture-owner tests in `🔬️unit/✋️gesture-laws`, command and utility laws)

Gesture-owner tests cover: click places and reopens a text, drag opens a box through the window-transient lane, delete and lock during an edit.

## Risks
- The gesture-owner click-to-reopen test assumes the hit test reaches the glyphs 12 px right of the first click.
- The draft module drives the retained font jobs through `AuthoringWallet::run_invoked`.
- A commit for a draft already replaced by a newer one is ignored.

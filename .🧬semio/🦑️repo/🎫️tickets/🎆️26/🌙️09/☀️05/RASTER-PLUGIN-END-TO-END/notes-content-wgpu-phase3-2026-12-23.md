# Text and shape layers in the wgpu host (2026-12-23)

Nothing Rust was compiled or run. `F` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`, `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## Built

- Tools (`F/🔤️content-tool`): click to add or reopen text, drag to draw each shape kind with a live outline, keyboard cursor (arrows, Alt fine step, Shift anchor, Enter/Space, Escape). Wired into `🖥️raster-host`, `⌨️keyboard`, `F/🦀️.rs`.
- wgpu delivery: `E/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d` publishes `beginTextEdit` / `addShapeLayer`; `…/🧩️engine-surface-attach/🖌️paint-editor-and-composite` hands the session shape kind to the host.
- On-canvas text: the existing canvas text field (`E/🎯️targets/🧊️wgpu/🎭️scene-state/🔤️text-field`) is reused (keys, caret, IME, commit on outside press and mod+Enter, cancel on Escape). It gained `canvas_text_draft`, keeps draft lines for caret and hit testing, and publishes nothing for an empty action name.
- Draft layout and glyphs: new `E/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🧵️text-draft` (in crate scene-render), called for every Paint2d surface in `🎨️scene-render-entry`.
- Pointer routing: `🎮️interaction-state` treats Paint2d like Canvas2d for presses on the field.
- Raster `🔤️text-edit` publishes `actions.input: ""` (was `textEditInput`, not a declared command; React already drops that name).
- `semio-ui-draw-contract` and `semio-ui-text` moved from dev-dependencies to dependencies of scene-render.

## Shortcuts while typing

- wgpu: `canvas_text_key` runs first and consumes every key while the field is open; document undo is skipped too. No change needed. Test added: `tool_shortcut_keys_are_typed_into_an_open_field` (text-field tests).
- React: the textarea stops propagation, and `controlOwnsKeyboardEvent`, `toolShortcutBlockedByFocus` and the Space tracker all treat it as editable. No change needed. Test added: `E/🧱️elements/🖌️Paint2dHost/🔤️text-editor/🧪️tests/⌨️tool-keys`.

## Fixtures and tests

- `…/🧵️text-draft/🧪️tests/🧫️fixtures/🔣️.json` (tool keys, draft layouts): read by the draft layout Rust test, the text-field Rust test and the React test.
- Shape and click cases: `F/🧪️tests/🔬️unit/🔤️content-tool` reads the React `✍️editing/🔤️content` fixture.

Run results:

| Test | Result |
|---|---|
| `⌨️tool-keys` (vitest, ticket config `content-wgpu.vitest.ts`) | 2 passed |
| `✍️editing/🔤️content/🧪️tests/🟦️.ts` (bun) | 4 passed |
| all Rust tests | not run |

The React test is not registered in any package `📜️script.ts`.

## To compile and test

`semio-framework-surface-paint`, `semio-renderer-wgpu-engine-board`, `semio-renderer-wgpu-engine-attach`, `semio-renderer-wgpu-scene-state`, `semio-renderer-wgpu-scene-render`, the renderer crate owning `🎮️interaction-state`, the raster editor crate owning `🧰️scene-helpers`.

## Crate size limits (open)

Measured with `measure-wgpu-content-crates-2026-12-23.ts`; limit 4,000 active lines.

| Crate (lib) | Lines now | Without the content-tool and draft modules |
|---|---:|---:|
| `semio-framework-surface-paint` | 4,295 | 4,051 |
| `semio-renderer-wgpu-scene-state` | 4,536 | (draft lives in scene-render) |
| `semio-renderer-wgpu-scene-render` | 2,229 | within limit |

- surface-paint was already over before the content tool, which adds 244 lines. It needs a crate split; not done because other sessions were editing these files.
- scene-state was already over; this work adds about 20 lines there.
- The `semio-renderer-wgpu-scene-state` lib-test closure does not measure: unresolved `mod tests` in `E/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs` (not touched here).

## Not verified / limits

- Compilation, draft placement and baseline on screen, text drawn above the raster image, caret repaint, IME in the running app.
- The draft uses the shell Sans face, not the layer's font or italic; the old text layer stays visible under the field (as in React).
- The field follows the published camera, so it may lag during a live pan or zoom.
- Keys pressed between the click and the field opening still act as shortcuts.
- One canvas text field exists per window process: two composites showing the same session would contend for it.
- Point-by-point polygons are not built.

# 🔤️ Character selection for the PDF 1.7 editor and viewer (2026-12-23)

`T` = this ticket folder, `B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `P` = `B/✏️editor/🖼️page`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## State

One patch, `T/TEXT-SELECTION-PATCH/text-selection.patch`. **Not applied to the tree** (`BUILD-HOLD`), **no Rust compiled or run**.

Order it is written for and proved with (`stack-patches.py`, 22:10, 20 of 20 `OK`): landing steps 23 to 31, `hardening`, `reference-translation`, `FEATURE-PATCHES/1` to `6`, `page-tools`, `page-spread`, then this one. `reference-translation.patch` was taken as of 22:05.

After landing:

```sh
CARGO_GATE_PRIORITY=7 sh "$T/cargo-gate.sh" text-selection test --lib -p semio-s-artifact-stdio-pdf-page-editor-interaction -- text_selection
CARGO_GATE_PRIORITY=7 sh "$T/cargo-gate.sh" touch-claim test --lib -p semio-renderer-wgpu-canvas2d-host -- touch_claim
```

`Cargo.lock` changes: a dev-dependency (PDF import) in the interaction crate and a dependency (`scene-render`) in the wgpu `frame-actions` crate.

## Design

- **Module** `P/🔤️text-selection`: glyph positions from the page program and font codec (Form XObjects included), reading order by direction, baseline and column cuts, word, line, keyboard moves, plain text, per-line quads, overlay layers.
- **Pages** come from the `PageSheet` of `page-spread`; the module places no page itself. A selection is a text range, so two-page and cover switches keep it and cancel an open drag (the reducer keeps the range and drops `dragging`).
- **Tool**: "Select text" / "Text auswählen" in the view controls, an armed `view.placement` (`select-text`) like ink and crop. Escape leaves it. The viewer is always in it.
- **Mouse and pen**: drag selects, double click a word, triple click a line, shift extends.
- **Touch**: one finger scrolls. A long press (500 ms) takes the word and may be dragged on; handles at both ends drag the range; a tap clears it. Ink and crop claim the finger as before.
- **Keyboard**: arrows move the caret by character and line, shift arrows extend.
- **State**: the drag is in the ephemeral transient; the committed range is in a flat, non-broadcast interaction domain `textRange` that copy and `mod+a` read. Only markup edits the document.
- **Markup**: one annotation per page, one quad per line, through `create-annotation`. Underline, strike-out and squiggly now follow the quad's edges.
- **Accessibility**: the text layer has a polite live row with the selected text, English and German.

## For the host lane

The rule is declarative: a meta layer says `touchDragPans: true`; any meta layer may list `touchHandles` (world points a finger takes hold of at once, 22 px).

React (`R/🧱️elements`):
- `📐️Canvas2dHost/👆️touch-claim/🟦️.ts` (new, the rule), `🧬️schema/🔣️touch-claim/🔣️.json`, `🧪️tests/🧫️fixtures/👆️touch-claim/🔣️.json`
- `📐️Canvas2dHost/🗂️layers-session/🟦️.ts` (pan, hold timer, tap, handles, long-press context menu swallowed once)
- `📐️Canvas2dHost/👆️pointer-lane/🟦️.ts` (`held` on `canvasPointerDown`), `🖍️layer-paint/🟦️.ts` (two meta fields)
- `🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts` (`reserveSystemClipboardWrite`), `🏛️ShellHost/🖱️shell-actions/🟦️.ts` (reserves before the first await)
- tests `📐️Canvas2dHost/🧪️tests/👆️touch-claim`, `☝️session-touch`, `🛠️ShellHelpers/🧪️tests/🖐️clipboard-gesture`, registered in `R/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`

wgpu:
- `R/🧱️elements/📐️Canvas2dHost/🎯️targets/🧊️wgpu/👆️touch-claim/🦀️.rs` (new, same fixture), `🎯️targets/🧊️wgpu/🦀️.rs`
- `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/☝️canvas-touch/🦀️.rs` (new), `⌨️scene-input/🦀️.rs` (`pointerType`, `held` on the wire), `🎞️Scenes/🎯️targets/🧊️wgpu/🦀️.rs`
- `R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (names the touch pointer, wake deadline), `🛎️frame-actions/📦️packages/🦀️rust/Cargo.toml`

## The Copy route

Button, `onIntent`, `onAction`: the shell gives the bare `copy` its declared command address, so it runs like `mod+c` (queue, guest `copy_fragment`, `clipboardWrite`, `writeSystemClipboardText`). The viewer keeps the `copy` command (only `cut` and `paste` are rejected for viewers). What was missing: the system write started after the guest round trip, outside the user gesture. `onAction` now opens `navigator.clipboard.write` with promised `text/plain` and `text/html` flavours before its first await; the fragment fills them, and an unfilled reservation is rejected, which leaves the clipboard unchanged. wgpu native writes through its own clipboard source, bound on every input dispatch (read, not run). The wgpu browser build was not looked at further.

## Fixtures and tests

- `P/🔤️text-selection/🧪️tests`: `🧫️text-selection.pdf` (two columns written interleaved, kerned `TJ`, `fi` ligature, hidden layer, a `/Rotate 90` page), its JSON, and the oracle script. The oracle **ran** on PyMuPDF 1.26.7: eight lines read, hidden layer absent, each column read alone as expected. MuPDF does not reorder columns; that order is stated in the script and checked per column.
- TypeScript, **run** against the patched files (vitest with a loader that serves the staged files, tree untouched): **15 of 15 pass** (touch rule 9 including an Ajv schema check, mounted session 4, clipboard 2).
- Existing canvas and clipboard suites, same way: 194 pass, 46 fail. The same 46 fail on the stack without this patch, so none is new; their cause was not investigated and may be the loader harness.
- Rust, written, **not run**: 9 `text_selection_*` (positions against MuPDF, gestures, shift, touch, facing pages and layout switch, keyboard, quads, hidden layers, copy and report) and 1 `touch_claim_*` on the shared fixture.

## Browser check (not done)

Open `🧫️text-selection.pdf`, "Navigate and find", toggle "Select text".

| Step | Expected clipboard |
| --- | --- |
| Drag from before "quick" to after "brown", `mod+c` | `quick brown` |
| Double click "quick", click "Copy" | `quick` |
| Triple click "keeps its own", "Copy" | `keeps its own` |
| Drag from before "words" to after "keeps" in the right column | `words`, `office file`, `Second column`, `keeps`, one per line |
| "Two pages", drag from page 1 "order." to after "Turned" on page 2 | `order.` / `Turned` |
| "Select all text", "Copy" | `The quick brown`, `Kerned words`, `office file`, `Second column`, `keeps its own`, `reading order.`, `Turned page line`, `and its second`, no "Secret layer words" |

On a phone: swipe over text scrolls; long press "quick" selects it; drag the end handle to extend; "Copy" gives the range; tap clears. Also in Safari and Firefox: "Copy" writes the clipboard.

## Unproven and limits

- Compilation of all Rust, and the existing Rust tests on view actions, view controls, reader tool ids, window interactions and wgpu action byte budgets (the pointer wire has three new keys).
- TypeScript was run, not type-checked. The `shell-actions` wiring of the reservation has no test of its own.
- Touch on a device, including whether the long press collides with the browser's context menu or text callout.
- Without the text tool the editor still claims one-finger drags (marquee and move), as before.
- `mod+a` also selects all objects; frames are hidden and object commands are off in the text tool. A `mod+a` copy uses default layer visibility.
- Triple click uses the guest clock (500 ms); the hosts send no click count.
- The framework may show a granularity or mode picker for the `textRange` domain.
- Geometric reading order: a table with wide gaps reads column by column. No hyphenation joining.
- Copied text pasted back into the editor is refused.

text-selection ready 2026-12-23 22:11

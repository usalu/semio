# Version 2, first visit (against /private/tmp/l2n, nothing built)

Apply with `git apply -p1` in the l2n root, in any order:

| Patch | Point |
|---|---|
| `sunset-example-on-l2n.patch` | 1 example document |
| `tool-keys-everywhere-on-l2n.patch` | 2 keys |
| `no-pixel-layer-notice-on-l2n.patch` | 3 and 4 empty document, invisible hint |

## Read first: the 30 seconds

Not measured here. The only trace found (sibling note `raster-colour-p6-first-load.md`, build p6) shows the Demo load ending after 30 s with
`plugin.document-load.failed ... made no progress for 30499900us (ceiling 30000000us) ... phase=HydrateParent`, leaving one empty "Background" layer.
That matches both symptoms (30 s, one empty transparent layer) but is an inference. A better example does not cure it: if that stall is in l2n,
the new example fails the same way. Check the console of the first load for `document-load.failed` before judging the picture.

## 1 Example

- Cause: `📚️examples/🎬️demo` is a logo plus one adjustment with empty parameters, so it shows nothing of the editor; the boot picks the first registered example (`✏️editor/🖥️app/🦀️.rs` `examples()`, `resolveBootExampleId` in `🐚️Shell/🔒️boot-and-locks/🟦️.ts:120`).
- New third example `sunset` / Abendrot, listed first, 1200×800: sky gradient, sun (editable ellipse, screen), group of two hills (one multiply), glow (soft light, mask), hue/saturation adjustment, title card (editable rounded rectangle), editable Anta text.
  `demo` and `emblem-study` are unchanged, so the tests tied to them stand.
- Generator `📚️examples/🌅️sunset/🐍️.py` (standard library and the shipped font). About 14 KB; every image at most 64 512 pixels.
- Ran: the TypeScript law (3 of 3, with Node, bun is not installed). The preview was composed by my own script, not by the editor.
- Not run: the Rust laws. `the_sunset_carrier_parses_and_reprints_itself` checks a carrier I wrote by reading the printer; if it fails on formatting only, the printer is right: take its output and align the generator.
- Text and shape pixels come from the generator, not from `render_raster_content`; editing such a layer re-renders it with the editor's renderer.
- A brand or profile that names `demo` as default example still opens `demo`. `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` lists the examples and needs its usual regeneration.

## 2 Tool keys

- Cause: `🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:131` returned for any key while a button, tree row, tab or checkbox had focus, before the tool shortcut was looked up. The pure resolver already allowed buttons, so its law was green.
- Fix: `appShortcutBlockedByFocusV1`: a bare printable key is kept only by text and number fields and typeahead widgets (combobox, listbox, menu); range sliders and checkboxes no longer count. Also frees `x`, `d`, `[`, `]`, shift+letters. Enter, Space, arrows unchanged.
- Ran: 36 fixture rows against the patched rules in jsdom, 0 failed. Not run: the Vitest suite, type check, the shell in a browser. Colour was told.

## 3 and 4 Empty document and hint

- Cause 4: `🖌️Paint2dHost/✍️editing/🟦️.tsx:882` set the hint only on a press; `:1057` drew it small at the bottom left, under "Utilities".
- Cause 3: no notice and no action existed for an image without a pixel layer.
- Fix: a notice at the top centre with the button "Add pixel layer" / "Pixelebene hinzufügen": always for an image without pixel layers, for painting tools without a selected layer, and after a press that found none.
  The button runs `addLayer`, which already selects the new layer. One click, one undo step.
- Not done: creating the layer by painting. The host previews strokes against an existing layer, so it needs a stroke without a target on both sides.
- Selection after import: the file picker and `addLayer` already select the new layer (`🎞️reserved-import/📂️file/🦀️.rs:132`, `➕️add-layer/🦀️.rs:24`). The media port path (`🎞️reserved-import/🦀️.rs`, `image:in`) selects nothing; left as is.
- Ran: 8 fixture rows of the rule, 0 failed. Not run: the Vitest file, type check, browser.

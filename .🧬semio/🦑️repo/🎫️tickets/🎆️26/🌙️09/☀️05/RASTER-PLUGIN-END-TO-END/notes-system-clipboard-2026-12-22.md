# system-clipboard (2026-12-22)

`SE` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `X` = raster `✳️any`.

## Confirmed in source before changing
- The shell wrote and read only `text/plain`; a pasted PNG went through the clipboard fragment and was capped at about 1.26 MB.
- Neither paste nor file import selected the new layer. The copy record held only size, origin and transform.
- Groups and adjustment layers were already refused (`raster.clipboard.pixel-layer-required`, with EN/DE notice).

## The port
An app declares it on a file import command with `ActionArgDef::media_clipboard(mime_types, maximum_bytes)`: two hidden optional arguments, `clipboardMedia` and `clipboardMediaBytes`. No manifest schema change. Raster declares it on `importPngFile` (PNG, JPEG, GIF; 16 MiB).

- Paste: if the clipboard text is still the retained fragment's text lane, the rich fragment is pasted; otherwise a supported image goes through the existing file-open path (bounded read, chunked dispatch, Tasks progress and cancel, EN/DE size refusal naming 16.0 MiB, one import emission). Apps without the port behave as before.
- Menu paste reads the system clipboard only for `user` or `gesture` origin. A keyboard paste uses the native `paste` event.
- Copy: any `twoD`/`raster` fragment with PNG `packBytes` is written as `image/png` plus `text/plain`. Refusal or missing support gives an EN/DE notice and still writes the text.

## Changes
- `🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs`: `media_clipboard`, test; fixture `🛂️manifest/🧪️tests/🧫️fixtures/📋️media-clipboard-port.json`.
- `SE/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/` (new): module, `🧪️tests/🟦️.ts` (real PNG, `sharp`), routing fixture.
- `SE/.../🪟️window-panes/📋️clipboard-activation/🟦️.ts`: image publication, image capture from the paste event.
- `SE/🧱️elements/🏛️ShellHost/`: `⚡️host-effects/🟦️.ts`, `.../🚀️program-dispatch/🟦️.ts` (notices), `.../🧭️input-funnel/🟦️.ts` (routing), `📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` (keyboard paste), `⚡️host-effects/📥️document-load-effects/🟦️.ts` (held files instead of a picker, also in the natural-file branch another worker added).
- `SE/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`: registers the new suite. `SE/🧪️tests/🧭️command-funnel/🟦️.ts`: two tests.
- `X/✏️editor/🔌️app-assembly/🦀️.rs`: the declaration.
- `X/✏️editor/🎞️reserved-import/📂️file/🦀️.rs`: imported layer is selected (`Interaction` lane added).
- `X/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs`: `InlineText`; `RasterCandidateBuilder.name` is `Option<InlineText>`.
- `X/✏️editor/📋️clipboard/`: `📐️geometry`, `🧱️metadata`, `✂️copy`, `📌️paste` carry name, opacity, blend mode and mask, and select the pasted layer; `🧪️tests/layer-style.test.ts`, fixture `🎨️layer-style.json`.
- `X/🧬️schema/📢️fault-notices/🦀️.rs`: clearer group/adjustment and too-large texts.

## Tests run
- Vitest (React config, level `long`): media-clipboard, window-action-panel, command-funnel: 61 passed. keybinding, tool-shortcuts, document-load, action-argument, media, host-ports, keyboard-claim, input-ledger: 211 passed.
- These runs used a config outside the repo that stubs modules missing from disk (`🕸️NodeGraph/⌨️keymap`, `📥️document-load-effects/📚️natural-file-action`, `🔌️PluginRuntime/📚️natural-source`) and resolves `command-funnel/clipboard-owner.json`, whose `import.meta.url` read fails under jsdom.
- `tsc --noEmit` on the React package: clean.
- Bun: `📋️clipboard/🧪️tests/` 4 passed. Raster fault-notices: 6 passed, 1 failed on `raster.merge-needs-two` and related codes from `✏️editor/🖱️selection`, not from this work.

## Not compiled
No Rust was built or run. To check: `semio-framework-manifest-arg-schema`, `semio-s-artifact-raster-raster-import-ingress`, `semio-s-artifact-raster-raster-editor-clipboard`, `semio-s-artifact-raster-raster-editor`, then their tests; regenerate the raster plugin descriptor so the shell sees the port; then copy and paste in a real browser.

## Limits
- Copying a layer inside semio is still bounded to 1,258,291 PNG bytes (the fragment wire bound). Above that nothing reaches any clipboard; the notice says so. The 16 MiB limit applies to pasting images from outside.
- The PNG put on the system clipboard is the layer's pixels only, without mask, opacity or blend mode.
- A mask is pasted only if its image asset exists in the target document; otherwise the layer pastes without it, with no notice. Names are carried up to 128 UTF-8 bytes.
- An image pasted from outside is named "Imported Image". Another document or tab only receives the PNG, so name and style are lost there.
- Safari may refuse the image write because it happens after the copy job, not inside the key press; the notice appears then.
- The wgpu shells (browser and native) still write text only and have no media port.
- No real browser, clipboard permission prompt or pointer behaviour was tried.

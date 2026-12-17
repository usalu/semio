# German Editing Exact Browser Fixture

The existing German probe confirmed translated controls but performed no canvas edit. `german-edit-exact-browser.ts` wraps the real workflow, uses Settings to seat German, checks Werkzeug and Farbeimer, switches from Brush to Bucket with shortcuts, clicks the actual canvas, and uses German-mode Undo and Redo shortcuts. It builds an exact 512×512 RGBA expectation from the independently Sharp-decoded source and compares each complete export after edit, Undo and Redo. Export uses the existing English-only workflow helper, so the fixture switches to English for each download and returns to German for each edit. It records the rendered status text without assuming a translation.

```sh
RASTER_BROWSER_HEADED=1 repo capacity run --memory=2048 -- repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/german-edit-exact-browser.ts' http://127.0.0.1:6186
```

Run 20261213T160737470Z-5556-lepk88 verified the unique anchor and transformed syntax. No browser was started; localized action behavior, keyboard history bindings, role names and locale switching still require a live result.

## Actual result on 6186

Headed run `20261213T161727993Z-41099-9n98f3` finished with exit 0. The German shell showed Werkzeug and Farbeimer, B/G activated the expected tools, Bucket published the exact fill and showed Bearbeitung angewendet. Undo and Redo used keyboard shortcuts in German. The existing public PNG exporter was driven in English after each action and Sharp decoded the full original, fill, Undo and Redo images exactly. No locale persistence claim is made.

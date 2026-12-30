# Space activation for pixel tools

The Image editor’s English and German keyboard descriptions say Enter or Space paints, fills or selects. Space taps were armed only for stroke tools, so Bucket, Magic Eraser, Wand, rectangle and ellipse silently did nothing. Mounted red `20261228T142739552Z-86663-d1vm2h` showed all five missing dispatches, while two Space-drag pan cases already passed.

The existing unclaimed Space tap now covers active pixel tools and invokes the same keyboard action as Enter on key release. This includes the existing gradient and composite-eyedropper routes. A pointer press while Space is held still claims the gesture for panning; Escape, blur and utility change retire the tap, and key repeat cannot issue extra edits. The no-tool and hand modes do not arm an action.

The neutral `🖌️Paint2dHost/✍️editing/🧪️tests/🧫️fixtures/⌨️space-tools/🔣️.json` specifies tool, action and expected coordinates; the existing mounted selection harness uses its independent Sharp-backed selection construction. Additional mounted cases cover gradient, composite sampling, pan, cancellation, utility change and repeat. Full selection-focus file: 131/131 passed (`20261228T142914901Z-89121-zo3zgq`); separate held-Space ownership file: 5/5 (`20261228T142931940Z-89550-ttqxgg`).

```sh
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/live-wand.vitest.config.ts --maxWorkers=1
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/held-space.vitest.config.ts --maxWorkers=1
```

Only live `🖌️Paint2dHost/✍️editing/🟦️.tsx`, its mounted test and neutral fixture, and this note changed. No B/Pages, browser, native build or downloads were used. The result is a mounted host witness, not a packed or real keyboard-device verification.

The targeted source and twelve cases were mirrored to the private bundle. All 172 combined mounted selection, Delete routing and image-content checks passed in live `20261228T143118976Z-92151-xuanxn` and frozen `20261228T143050837Z-91378-7gp9mi` runs. The live run uses the live Vitest executable to keep the suite context shared with the tests.

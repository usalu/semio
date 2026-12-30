# Optional packed held-stroke keyboard gate

`site/raster-held-stroke-gate.ts`, with the neutral `site/raster-held-stroke.fixture.json`, is registered only when `RASTER_HELD_STROKE=1`. It uses the existing 128-pixel import and independently Sharp-decoded PNG export helpers. It draws two separated pointer strokes in a reference document, saves the first and both-stroke pixel arrays, then makes a fresh document and requires its first-stroke pixels to match the reference. On that fresh document it sends the real Undo chord after pointer down and movement but before pointer up. A bounded trusted-event trace verifies the press order and editor target.

The gate requires the shell history cursor to return to the first-stroke position with `canRedo` and the Paint Stroke redo label before exporting. This distinguishes completion from an unchanged initial image without relying on fixed sleeps. It then verifies exact first-stroke pixels, sends keyboard Redo and requires all exported pixels to equal the independently drawn two-stroke reference. On failure it prints bounded input events and current history, layer keys and notices. If replayed physical strokes are nondeterministic on the candidate, the reference equality fails rather than asserting an unproved result.

Run only after the browser slot is granted, substituting the packed candidate path:

```sh
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en RASTER_HELD_STROKE=1 RASTER_SCENARIOS="^Held stroke keyboard history$" repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-release-browser.ts /absolute/path/to/packed/site
```

Bun loaded the gate, JSON and release runner without starting a browser (run `20261228T123439113Z-91505-8yrrkk`). The gate has **not** run against a packed browser; the history labels, physical replay determinism, timing and candidate behavior remain unverified. No B, Pages, production source, build or browser was touched.

The live host's missing release ref was reproduced and repaired in its normal mounted entry. The optional gate and fixture are now also mirrored into the frozen runner. The [mounted evidence](raster-parent-held-history-2026-12-28.md) does not depend on browser admission, and the packed run remains pending.

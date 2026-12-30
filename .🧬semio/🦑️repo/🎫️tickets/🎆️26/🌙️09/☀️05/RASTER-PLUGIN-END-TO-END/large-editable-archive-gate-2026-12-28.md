# Large editable archive gate — 2026-12-28

`site/raster-large-archive.fixture.json` and `raster-large-archive-fixture.ts` define four distinct deterministic 1,024 × 1,024 RGBA PNGs. Sharp independently decoded each byte-for-byte; `20261228T212802294Z-92319-xytnrf` passed 15 assertions. Compressed sizes are 4,202,841, 4,202,841, 3,593,287 and 3,593,318 bytes, each below the 16 MiB chooser limit; their source PNG base64 totals 20,789,720 bytes. This is an input-size witness, not a measurement of the actual native document JSON, which may have different encoding. The top two layers are opaque and distinguishable.

`site/raster-large-archive-gate.ts` drafts a real two-context browser scenario using the existing native chooser, `Export JSON`, `Export Document`, `Import Document`, and PNG helpers. It requires each image import to add one layer, checks the exact English guidance reported by the native owner and no download on JSON refusal, downloads an archive, and compares restored layer IDs, names and extents. It verifies independently computed exact pixels for the top image, hides that layer with the actual Artifact/Inspection visibility control, and verifies the distinct lower image against Sharp. The actual `data-notice-code` binding remains unverified.

The gate is opt-in and not registered as mandatory: no real browser/native candidate has run it, and it has not yet demonstrated that the input fixture forces this candidate’s actual JSON over its limit. After the native JSON change is merged, calibrate the notice and trigger with a candidate run before registering. To run just this gate when a packed folder and browser capacity have been authorized:

```sh
SEMIO_LANGUAGE=en repo tools exec bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-large-archive-run.ts /absolute/path/to/packed-site
```

No browser, build, download, or release artifact mutation occurred in this work.

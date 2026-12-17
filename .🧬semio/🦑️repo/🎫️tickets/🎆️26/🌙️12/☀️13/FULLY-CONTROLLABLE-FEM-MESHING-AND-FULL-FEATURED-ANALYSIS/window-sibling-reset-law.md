# Same-Kind Window Reset Vectors

Extended the neutral `fem-window-reset-law.json` with four projected-state cases: Model and Results for both 2D and 3D. Each starts two same-kind windows at defaults, applies distinct nondefault edits to each, resets the right window and requires the left window's exact edited fields to remain intact. The Model projection uses the authored Rotate and Move Axes flags; the Results projection uses playback speed and waveform. These are deliberately field projections, not complete serialized window configs.

`fem-window-sibling-law.schema.json` defines the case shape. The runner `fem-window-sibling-law-oracle.ts` passed all four cases with Ajv validation and Lodash copy/assignment; it also rejects a reset-both-windows result and verifies that both starting edits are distinct and nondefault. Run with `repo tools exec --light bun -- <ticket>/fem-window-sibling-law-oracle.ts`.

This is a portable expected-result oracle only. It does not execute the production runtime, nor does it prove mounted same-kind window behavior. The separately identified native ownership tests and future mounted two-sibling test must consume equivalent cases to prove those paths.

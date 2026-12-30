# Blank Layout browser journey and Preview trim

The read-only source audit used guest cut `fdfe09c3d889` and renderer host cut `5a128737be58`. The [blank branch](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/browser-react-journey.mjs:213) expects one empty page, adds a rectangle through the visible command palette, checks Preview paint, then validates SVG, PNG and PDF downloads. The approved guest declares the distinct `blank` example. Its first rectangle is 120 by 64 points at the staged coordinates. Native add-frame publishes the created ID as the replacement selection and uses the fill that the PDF witness samples.

The previous `professional-blank-baseline` failed at the opening assertion because it displayed two pages under the blank URL. The failure preceded Add Frame. The single-page, zero-frame baseline is therefore an important package and example-selection check. Keep its failure distinct from any later authoring timeout.

The existing first-frame predicate waits for a new tree row, which proves document projection. It does not assert delivery of the native selection effect. An exact interactive witness should open the Inspector without clicking the created row, wait for the single selected-frame X and Y fields, and verify the submitted coordinates. Recording the minted tree row and selection before export distinguishes delivery from reselection caused by test actions. Staging and executing the command consecutively avoids an intervening Artifact button click if the modal changes panel visibility.

The current clip probe captures a blank Preview as soon as the canvas exists and counts changes against the first later frame with 20 interior differences. Host fitting, layout changes and transient paint can satisfy that condition before the rectangle lands. Stabilize the blank screenshot and the post-create screenshot at the same canvas bounds and paper edge. Then sample the expected fill just inside the right edge at the fixture rectangle’s vertical band, and verify the matching outside band retains the baseline pixels. The POC switch tests only an in-page rectangle. The overhanging normal branch exercises the trim contract.

## Renderer amendment

The frozen guest already emits `contentClipRect` in both Preview JSON writers. The retained host validated the helper in isolation, but its production paint dispatch did not call it. The live renderer now parses the clip with the same caching lifetime as its scene layers and applies it in world coordinates around composed paint. Grid background and subsequent host overlays render outside the saved clip state. The same rectangle clips direct paint and isolated layers composited from scratch buffers.

Production paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`

| Path | Before SHA-256 | After SHA-256 | Bytes |
|---|---|---|---:|
| `🖍️layer-paint/🟦️.ts` | `9b30f80fcb06144d0577af64fb424202c7eee0cb15abda5ccd82fa58eda67654` | `848d323d810765bb5582f237f19e6265a6877e109a2e33a654cc5fb6b1547d17` | 12091 |
| `🗂️layers-session/🟦️.ts` | `71ff2452d20b02357f9e329040114f1205df235996c9f9fc123aecb561460deb` | `d20a57f22afc151ecd6cb3752c57b1e6f538fb3b09162c995fe093084e520ff6` | 49184 |

The real `JsonLayersCanvasSession` test feeds the existing neutral fixture into native Canvas2D pixels through the independent `@napi-rs/canvas` implementation. It also checks that removing the clip in a new scene releases it. Before the amendment it reported the red frame pixel on the pasteboard in run `20261227T075710834Z-97831-mkdje7`. After the amendment it passed in `20261227T075727667Z-98719-zr7qxf`.

The browser harness was reviewed read-only. No headless browser was started. Chromium evidence for the paired release is pending.

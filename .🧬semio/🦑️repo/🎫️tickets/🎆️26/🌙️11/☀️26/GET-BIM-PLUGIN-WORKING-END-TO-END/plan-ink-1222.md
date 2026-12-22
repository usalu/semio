# Plan window unreadable in the dark theme

## Cause

The BIM plan, section and overlay records carried literal near-black channels (`[0.1, 0.1, 0.12]` and similar), written for white paper. The Canvas2d host clears the surface with the theme's board colour (dark: `#0c1c21`) and paints record colours verbatim. The canvas record contract had no theme-aware paint. Other plugins either paint literals or, like the norm diagrams, switch on a `dark: bool` in the guest, which does not follow custom themes.

## Design

A paint of a canvas record (`fill` or `stroke`) may name an `ink` instead of a `color`: `{"role": "foreground", "alpha": 0.35}`. Roles: `surface`, `foreground`, `muted`, `accent`, `info`, `success`, `warning`, `danger`. The host resolves the role against the active theme (custom themes included), so guests stay theme-agnostic.

- Schema: `canvas2d-layers/🧬️.json` (`definitions.ink`; `color` and `ink` are exclusive).
- React: `📐️Canvas2dHost/🖋️ink/🟦️.ts`; `drawSceneNode` takes the palette; the host repaints on theme changes (`useCanvasAppearanceSync`); the surface and grid now come from the active theme, not the baked semio tokens.
- wgpu: `📐️Canvas2dHost/🖋️ink/🦀️.rs` (contrast floor) and `scene_ink` in the scene-node painter; `Rgba::to_srgb8` added to the theme.
- Legibility: an ink below 4.5:1 (WCAG AA) on the surface is mixed toward black or white in sixteenths until it reaches it. Both targets replay `🧫️fixtures/🖋️ink`. Alpha tints are applied after the floor.
- Surface per target (unchanged): React clears with `board.rasterClear`, wgpu with `chrome.base`; each resolves inks against its own surface.
- BIM: `Colour` (`Literal` or `Ink`) and `Medium` (`Screen` or `Paper`) in `render/plan`. The Plan and Section windows and their overlays use inks. The Sheet window (paper, linework, marks, its overlay) keeps the literal colours; only its "no sheet" text, which sits on the themed canvas, is inked. SVG and PDF exports do not use these records.

Visible changes on screen: cut walls are solid foreground (light walls on dark, dark walls on light); annotation and glazing use the theme's `info` ink instead of blue; selection uses `accent`; hover uses `info`; tool ghosts and handles use `accent` instead of blue; snap markers use `success`; warnings use `warning`.

## Apply

From the repo root, when the browser acceptance run has finished:

    patch -p1 < ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/plan-ink-1222.patch"

The patch holds the new files too. Regenerate it if the touched files changed in between (`patch --dry-run -p1` tells). Rebuild the BIM guest; until then the old guest keeps sending literal colours.

## Test

- `SEMIO_LANGUAGE=en repo tools exec --light bun -- test "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖋️ink/🟦️.ts"` (third-party oracles: colord a11y contrast, Ajv).
- Rust: tests of `semio-renderer-wgpu-canvas2d-paint`, `semio-renderer-wgpu-scene-canvas2d`, the BIM plan render, overlay, window and sheet tests.
- Browser: `?example=house&role=viewer` and the editor in light, dark, mono and a custom theme; switch the theme with the plan open; open the Sheet window in dark.

## Verified

On a patched copy of the TypeScript under the ticket's generated folder (removed afterwards): ink tests 10 passed, existing paint tests 19 passed (with a `vi.stubGlobal` shim, since `bun test` lacks it), semio light surface colour unchanged. `patch --dry-run -p1` passes and applying to a copy of the originals reproduces the working copies.

## Unverified

- No Rust was compiled or run.
- No TypeScript type check, no vitest suite run (`original-cap`, `input-contract`, `peer-presence`, surface colour tests), no browser check.
- The scene-host hook (repaint on theme change) has no test.
- Inks apply to scene-node records (segments, text, image). The legacy box/line records of `layersJson` still take literal colours.
- wgpu passes literal record colours as linear values while React treats them as sRGB (existing difference, not changed).

## Deutsch: Kurzfassung

Die Plan-Fenster malten feste, fast schwarze Farben auf die themenabhängige Zeichenfläche. Canvas-Datensätze dürfen nun eine semantische Tinte (`ink`) nennen, die React und wgpu gegen das aktive Thema auflösen und mit mindestens 4,5:1 Kontrast halten. Blatt und Exporte behalten ihre Farben. Rust ist noch nicht gebaut oder getestet.

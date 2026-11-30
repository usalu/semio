# 🧾️ Styled model preview: ready

Tool: `🧰️styled-model-preview.ts` (ticket folder). It works today, before the engine knows styles (it clones the asset, replaces `volumes["50"].body` by the styled solids and draws the clone with the existing evaluator and axonometric depiction).

## Command (from anywhere)

Run it under a capacity grant, otherwise the memory warden cancels the headless Chrome it starts when the host is under pressure (`cancelled headless-browser ... runs without a capacity grant`); the grant is inherited by Chrome:

```
repo capacity run --memory=1500 --cpu=1 -- /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun <ticket folder>/🧰️styled-model-preview.ts --asset <slug> --style <style> [--pose <id> | --clip <id> --t <seconds>] [--px-per-mm 8] [--rendition <file>]
```

(`ls ~/Library/Caches/semio/runtimes/bun/*/bun` gives the bun; the ticket folder is `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO`.) Run time about 15 s. It reads `🗂️catalog/<category>/<slug>/🎭️styles/<style>/🔣️.json`, `rendition.volumes["50"].body`; `--rendition <file>` reads another file with the same shape (for drafts outside the catalog).

## Output (`<ticket folder>/🗑️generated/styled-3d/<style>/`)

- `<slug>-axo-front-left.png`, `-axo-front-right.png`, `-axo-back-left.png`, `-axo-top.png` (+ `.svg`): the styled solids, each in the light colour of its swatch, banded by the light, ink of the style.
- `<slug>-silhouette-elevation.png`, `-silhouette-front.png`, `-silhouette-plan.png`: the 2D rendition drawing of that viewpoint (swatch fills, ink outline) with the posed 3D body projected orthographically on top as a translucent magenta fill. Magenta outside the drawing or drawing without magenta means the 3D and the 2D figure disagree.
- `<slug>-contact.png`: all seven in one picture.

## Console

- `volume validators`: the kernel `volumeIssues` of the clone (`volume-size`, `volume-profile-*`, `volume-loft-sections`, unknown bone/material, ...), plus `style-swatch-unknown`.
- `3D envelope pose` and `3D envelope rest`: axis-aligned box of the styled body against the realistic body per axis (x ahead, y up, z left), `ENVELOPE!` when above `style.envelope.tolerance`.
- `silhouette <view>`: edge deviation of the 3D silhouette against the 2D rendition drawing and against the realistic 2D drawing.

Notes: colour only follows `swatch.light`, no lighting, no emissive, no outline width: those arrive with the engine (`look`). Hidden surfaces are exact (the real axonometric depiction), the silhouette overlay is the union of all projected triangles.

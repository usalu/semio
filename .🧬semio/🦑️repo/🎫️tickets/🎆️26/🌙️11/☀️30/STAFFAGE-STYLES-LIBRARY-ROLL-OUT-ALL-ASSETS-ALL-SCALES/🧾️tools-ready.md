# 🧾️ Tools ready: styles at every scale

`T2` is this ticket folder. The commands use the registered Bun and Python runtimes through `repo tools exec`. Substitute the ticket path before running them.

## Registries (done)
`S/🗂️catalog/🎭️styles/<style>/🔣️.json` has pens for `"50"`, `"100"`, `"200"` and `"500"` for goofy, aquarell, manga and futuristic exactly as their `T2/🎚️<style>-scale-rules.md` ask (retro: engine proposal until its rules exist). Goofy also has `look.outline.scales` (0.4 / 0.3 / 0.2 mm hull per scale; schema-first, `outlineWidthMm`). All paint values (`offsetMm`, `dotMm`, `spacingMm`, `misregisterMm`, `look.outline.widthMm`) are paper millimetres and are applied unscaled at every scale.

## Rules of the engine you can rely on
- **Small figure, thin hull:** a figure whose 2D shapes use `penMm` states `volumes[k].outlineMm` = `penMm x paint.outline.factor` (paper mm) so its 3D hull (stage, axonometric, GLB, FBX) follows its own contour instead of the style width; without it the style's `look.outline` width applies, and a style without `look.outline` refuses it (`style-outline-unused`). See `🧾️engine-hull-report.md`.
- `validateRendition` measures every scale against the realistic asset at the same scale (2D envelope per view, 3D envelope per axis), `validRange` must equal the asset's (`style-range-invalid`).
- `representations` and `volumes` keys must be the same scales; a `volumes[k]` without `representations[k]` is allowed only where the asset has no drawing at k (2D `unavailable`, e.g. 77 assets at 1:500).
- A rendition may be partial while the roll-out runs: the style is offered exactly at the scales it has drawn (2D) and modelled (3D).

## Preview (3D and silhouettes, any scale)
```
repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- T2/🧰️styled-model-preview.ts --asset <slug> --style <style> --scale <50|100|200|500> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out T2/🗑️generated/<style>] [--rendition <file>]
```
Output `<out>/<style>/<slug>-s<scale>-{axo-front-left,axo-front-right,axo-back-left,axo-top,silhouette-elevation,silhouette-front,silhouette-plan,contact}.png`. The command prints volume and style validators, the posed and rest 3D envelopes, and the silhouette deviations. At a volume-only scale, four depth-buffered views and their contact sheet use a contrasting background and need no browser. An authored source drawing with a missing rendition drawing is rejected with exit code 3.

## Check everything (fast, filters)
```
repo capacity run --memory=3000 --cpu=1 -- repo tools exec --light bun -- T2/🧰️check-styles-all.ts [--style goofy,retro] [--asset a,b] [--scale 100,200] [--limit 20]
repo capacity run --memory=3000 --cpu=1 -- repo tools exec --light bun -- T2/🧰️check-volumes.ts    [--style ...] [--asset ...] [--scale ...] [--issues-only true]
repo capacity run --memory=650 --cpu=1 -- repo tools exec --light bun -- T2/🧰️check-schema.ts
```
`check-styles-all`: registries, manifest, `validateRendition` of every rendition file at every scale (all issues, not only volumes); exit 1 on problems. Asset and style filters also scope manifest checks; `realistic` remains required for selected assets. Without those filters the entire manifest is checked. `check-volumes`: per file the solid count per scale and the volume issues. Only assets that have renditions are read.

`check-schema.ts` validates every published rendition with Ajv. For a short check, pass the start and end indices in the catalog manifest. The start index is zero-based and the end index is exclusive.

## Status
```
repo tools exec python -- T2/🧰️rollout-status.py [--style goofy,retro] [--validate] [--require-complete]
```
The report counts assets with a rendition and assets with all eligible scales, grouped by style and category. `--validate` checks the selected styles at all scales in one pass. The full rollout gate is `--require-complete --validate`. It exits nonzero for missing or duplicate queue entries, missing done marks or chunk reports, incomplete or ineligible rendition scales, manifest drift, or validator failures.

The gate’s regression cases use the shared JSON fixture. Run both `repo tools exec --light python -- T2/🧪️rollout-status.py` and `repo tools exec --light bun -- T2/🧪️rollout-status.ts`. Ajv independently checks the exact set cases.

## Queue claims

`repo tools exec --light python -- T2/🧰️queue.py claim <style> <worker> [chunk]` claims the next open chunk or the named chunk. An existing claim returns `EMPTY` for a named chunk.

## Manifest
`styles` stays a list of style ids (`T1/🧰️manifest-styles.py`, unchanged); the scales of a style are read from the rendition file itself (the viewer loads it on demand), so there is no second list to keep in step. After new rendition files land, the coordinator runs `repo tools exec python -- T1/🧰️manifest-styles.py <S>`. The coordinator can also run `repo tools exec python -- T2/🧰️watch.py` to sync on newly completed chunks.

# 🔎️ Model audit: twin-cantilever-house (read-only, 2026-12-23)

Renders: `P/🗑️generated/audit/render-twin.sh`, `render-twin-styles.sh` (+ `render-twin-styles2.sh` with merged style assets, see note). Output PNGs: ticket `r3-sheet/file/twin.*` and `goofy|aquarell|manga|futuristic|retro.s50.*`.

## Findings (high and medium)

| # | Location | What is wrong | Evidence | Severity |
|---|---|---|---|---|
| 1 | Manga style, entrance lawn | A dark plinth-like wall block stands in front of the entrance block and reaches out onto the lawn beyond the house footprint; it reads as a loose piece, not part of the house. Uncertain whether it is meant as a plinth. | `manga.s50.body.three-quarter.turn45-tilt28` | medium |
| 2 | Manga style, lawn | Five small dark tufts scattered on the terrain. Loose pieces. | same image | low |
| 3 | Styles, timing | House JSON last written 21:03:40; style files written 21:01:06 (goofy), 21:01:26 (futuristic), 21:01:54 (retro), 21:02:25 (manga), 21:02:34 (aquarell). All five styles predate the last house write, so they may not match the final house. The brief says the house was published at 20:55; the file time disagrees. Needs checking against the publish record. | `stat` of the JSON files | medium |
| 4 | Style files, format | The five `🎭️styles/<style>/🔣️.json` files are rendition-only (`rendition` with `volumes` and `representations`, no full asset). `r3-sheet` cannot render them directly; the first attempt failed with `asset.volumes[String(scale)]` undefined. Rendered only after merging the house asset with the style volumes. | `render-twin-styles.log` (first run), `render-twin-styles2.log` (DONE, no errors) | medium |

## Views opened (house, ticket `r3-sheet/file/`)

- 1:50, three-quarter, tilt 28: turns 0, 45, 90, 135, 180, 225, 270, 315.
- 1:50, turn 45: tilt 70 (from above), tilt −20 (from below), `--cut` (near half removed).
- 1:100, 1:200, 1:500 at turn 45, tilt 28.
- Styles, 1:50, turn 45, tilt 28, merged files: goofy, aquarell, manga, futuristic, retro.

Not opened: 1:100 and 1:200 at other turns, the 1:50 `--cut` from other turns, styles at other turns or scales.

## Not checked or unresolved

- Roof balcony railing at the stair tower and the roof corners: looked continuous in turns 0, 45, 180, 225; not measured, so no finding.
- Cantilever bridge walls and their supports: seen from below (tilt −20) as a flat underside with no visible defect; not measured.
- Stair (`main-stair`, outline x 9.6–10.6, 18 risers × 0.1722 m, 1.0 m wide): the cut view shows the flights as wedge prisms; not measured against the rules.
- The merged style files are an audit construct in `🗑️generated/audit/twin/styles/<style>/merged.json`; the catalog files are untouched.

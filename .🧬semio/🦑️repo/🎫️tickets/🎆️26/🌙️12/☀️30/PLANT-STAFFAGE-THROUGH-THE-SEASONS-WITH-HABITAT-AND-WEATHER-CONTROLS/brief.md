# 📋️ Shared brief: plants through the seasons

`R` = `/Users/ueli/Documents/semio` (obey `R/CLAUDE.md`). `S` = `R/🎓️teaching/🏛️architecture/🧍️staffage`. `T` = this ticket folder.
67 plants live in `S/🗂️catalog/🌳️vegetation/<asset>/🔣️.json`. The asset file is never edited by this work.

## Architecture (decided, do not redesign)

1. `S/🧬️schema/🌍️climate`, `S/🧬️schema/🌱️habitat`, `S/🧬️schema/🍂️season`: contracts (`🔣️.json` normative, `🟦️.ts` typed twin). READ the twin of your part fully first.
2. `S/🗂️catalog/🌍️climate/🔣️.json` stations with normals; `S/🗂️catalog/🗺️world/🔣️.json` land outline and ground elevation.
3. `…/<asset>/🌱️habitat/🔣️.json`: species, climate envelope, world regions, planting, calendar of stages with triggers, observations. Small; bundled for all plants.
4. `…/<asset>/🍂️season/🔣️.json`: handcrafted parts (twigs, buds, catkins, blossom, fruit, snow …) and per stage the look of every tissue and part. Loaded lazily, like a style rendition.
5. `S/🔨️modules/🌍️climate` (normals at any place, daily weather, sun), `S/🔨️modules/🌸️phenology` (runs the calendar day by day; suitability verdict), `S/🔨️modules/🍂️season` (pure transform `seasonedAsset(asset, season, state) → Asset`, same for a rendition). Everything downstream (evaluate, depict, modelOf, exports) consumes the seasoned asset unchanged; nothing downstream learns about seasons.
6. The React site gets one global "conditions" setting: place, day, weather.

Stage ids are owned by the habitat file; the season file has exactly one `StageBody` per calendar stage. Both hemispheres and the tropics must come out right from climate alone, never from month names.

## Rules

- All texts `{ en, de }`, natural German with umlauts, no default language. Docstrings start with a unique fitting emoji, no comments inside definitions, concise code.
- Test-driven: every feature has a language-agnostic fixture (`S/🧫️fixtures/…`) and a check against a third-party library that is already installed (suncalc, d3-geo, shapely, numpy, scipy, ajv, jsonschema). No new runtime dependency, no downloads.
- No git command that modifies anything. No branches, worktrees, commits. Others edit the same tree: re-read a file right before you change it, touch only what your task names.
- `rg` is not installed. Never search the whole repo; use the paths given. The Mac has 16 GB: run at most one heavy process (render, full check, type check) at a time and prefix it with `T/slot.sh <render|proof|quick> <command…>`, which queues it.
- Scratch output only in `T/🗑️generated/<your-name>/`. Scripts you keep: `T/scripts/<your-name>/`. Report: `T/report-<your-name>.md` (short: what, proof with numbers, open points).
- Botanical facts come from sources you name in `references` (id, citation, url). When sources disagree, take the regional flora or forestry source and say so in the report. Never invent a citation.
- Never wait for input, never stop halfway. If a tool is broken, use the native one, note it, go on. Final message: at most 12 lines.

## Commands

Habitat check (schema, semantic rules, every observation through the engine; `--asset a,b`, `--quiet` lists failures only). Takes under 2 s with native node (Node 24 runs the TypeScript directly; `repo tools exec bun -- <file>` also works but queues for capacity):

```sh
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage && node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --asset <id>
```

Stations come from `S/🗂️catalog/🌍️climate/🔣️.json`; until it exists the check uses `S/🧫️fixtures/🌍️climate/🔣️.json` (zurich, berlin, frankfurt-am-main, rome, tokyo, atlanta, singapore, sydney, moscow, cairo).

## Commands

(engine-season, tried 2026-12-30; run from `R`; `--light` skips the capacity queue for these short runs)

- Season check: `repo tools exec --light bun -- "$PWD/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🩺️check/🟦️.ts" --asset <id> [--stage <id>[,<id>]] [--scale 50[,100]] [--snow 1] [--drought 1] [--frost 1] [--static] [--quiet] [--season <json>]`
  File rules only (seconds): add `--static`. Without `--season` it reads `S/🗂️catalog/🌳️vegetation/<id>/🍂️season/🔣️.json`.
- Contact sheet: `repo tools exec --light bun -- "$PWD/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🖨️preview/🟦️.ts" --asset <id> --scale 50 --view light-solid --viewpoint elevation|front|plan|axonometric --stages all|<id,…> [--style aquarell] [--snow 1] [--progress 0.5] [--width 2400] [--season <json>] --out <dir>`
  Writes SVG and PNG (rasterised by `sharp`; `rsvg-convert` is not installed).
- Fixture as an example of a season file: `S/🧫️fixtures/🍂️season/lavender-bush/🔣️.json` (`--asset lavender-bush --season "$PWD/…"`).
- Modeller notes: list every tissue in every stage; `strokes` prefixes bind drawn marks without material (leaf veins, stalk lines) to their tissue; thin parts (below 0.2 mm on paper) are declared `slender` and are then drawn as outlines; a part must touch the plant or another attached part; give every seasonal material a swatch for each style you list in `swatches`.
- **New (engine-season-2, live):**
- Colour: a filled shape without material is painted from its thermal region, else from the tissue claiming it by `strokes`, else from its bone's main solids; the season check fails on any grey filled shape.
- `girth?` (course 0..4; a number in weather) in a look: scales a solid across the bone axis only, length stays; about the axis when the organ surrounds it, else about its point nearest the axis.
  Drawn from the body like a resized tissue; unfilled strokes of the tissue (or organ) widen with it.
- `pose?` on a stage body and on a weather body: that pose becomes the default pose (weather from strength 0.5, stronger wins over the stage); it keeps its loads,
  its authored snow scales with the snow strength; it may be unlisted in `poses` (then titled with the stage alone). The check fails on an unknown pose id.
- Courses (`share`, `size`, `girth`) take 2 to 9 values spread evenly over the stage: `[0, 1, 0]` rises and falls, `[0, 0, 0, 1]` comes in the last third.
- **Attachment fixed (from m05): put your outer organs back.** A part organ is attached when it touches the authored body or the ground, or an attached solid of any other part shown at that moment
  (every eighth of every stage, transitively; buds on twigs, fruit on grown shoots, litter all pass). `check --static` now judges exactly that; `--attach` is no longer needed.
- Drawings (engine): a solid hidden behind filled solids is left out (a twig already when more than half of it is hidden); an authored shape belongs to the tissues of the solids it depicts, so unclaimed
  foliage no longer survives (checked); strokes of a resized tissue are clipped to what is drawn; a fully visible organ is drawn over the mass that carries it. No need to bind shape ids by hand.
- `ids` and `strokes` entries ending in `$` match the whole id (`pad-a1$` is not `pad-a111`).

Season file `poses` (required): a season-free title per pose that makes sense all year ("Calm"/"Windstill"), naming the default pose; leave out poses that are a season or its load; give `summary` when the asset summary names a season; every stage body has the calendar's `title`.
- Judge detail with `--bare` (large tiles, figure only) and one running stage with `--bare --stages <id> --progress 0,0.25,0.5,0.75,1`.

The station catalog is now the only station source of the check (ids such as `frankfurt-am-main`, `zurich`, `rome`, `london`; `--stations <file>` overrides). A chill day counts 1 at a daily mean of 0 to 9 °C and 0.5 from 9 to 12.5 °C and from -2 to 0 °C. A habitat without observations gets a warning.

## Rendering and checking (binding, replaces the earlier "Speed")

One registered render server does all previews and checks from a queue, warm and under one capacity grant. Use only its client, from `R`, same arguments as the CLIs:

```sh
"$T/render.sh" preview --asset <id> --scale 50 --viewpoint elevation --stages dormant --bare --out "$T/🗑️generated/<you>/<id>"
"$T/render.sh" check --asset <id> [--static] [--season <json>]
```

Never start node or bun on the preview, the check, vitest or tsc yourself: processes without a grant are stopped by the machine's memory warden (exit 143), rightly, and they starve everybody. Never disguise or rename a process to get past it. Own generators (a few seconds, under 300 MB) and the kit's sketch may run directly, one at a time. Other heavy commands: `repo capacity run --memory=<MB> -- repo tools exec bun -- …`.
Ask for few stages and one viewpoint while shaping; put several questions into one sheet.

- Organs (live): solids of one tissue or part on one bone whose ids match after the first word (`spike-27` + `stalk-27`), or that carry the same `organ-<name>` tag (tags are slugs, no colon), share one rank and one pivot and keep, leave and scale together, their strokes (same key) with them; so name parts `<kind>-<organ>`.
- `--attach` (with `--static`; a full check includes it) reports solids that hang in the air at any eighth of any stage; a part organ with pivot `base` scales about where it touches the plant, a tissue organ about its point nearest the bone axis.

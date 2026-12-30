# 🍂️ Report engine-season

## What
- `S/🧬️schema/🍂️season/🔣️.json` + twin (now with `Season.poses`, `Season.summary`, `StageBody.title`).
- `S/🔨️modules/🍂️season`: `seasonedAsset`, `seasonedRendition` (lazy scales and views, memo per quantised state), organs, physics, `🩺️check` (file rules, attachment per eighth, pipeline), `🖨️preview` (`--bare`, `--progress` list).
- Fixture `S/🧫️fixtures/🍂️season` (lavender + vectors), tests `S/🧪️tests/🍂️season`, export in `S/📦️packages/🟦️typescript/🟦️.ts`.
- One change outside the module: `S/🔨️modules/🧮️evaluation` draws `body` shapes of a rendition from the rendition's volume (was the asset's).

## Proof
- Season adapters 7/7 against the python oracle (numpy, shapely, jsonschema); body-shape adapters 12/12 after the evaluation change. Both run through `T/scripts/engine-season/adapters.ts`: `repo run @teaching/staffage:test` never got memory (waited > 7 min), and plain vitest does not execute feature adapters.
- `tsc` over the season files, tests and package entry: no error in them; one foreign error in `🧰️framework/…/🛡️warden/🔁️loop/🟦️.ts:683`.
- Lavender fixture: `--static --attach` 0 failures (16 s before the fixture was cleaned; it then found real detachments). Full check at 1:50 and 1:500 with the final code: 7 states, 0 failed.
- Transform of one new state at 1:50 (volume + three views + physics), machine load 14–37: warm 1–19 ms for english-oak, lombardy-poplar, hosta-clump, common-ash; first change per plant 170–480 ms (compile and one-time measuring of the meshes). The 50 ms target holds warm, not for the first change.

## Decisions
- Organ tag is `organ-<name>`, not `organ:<name>`: tags are schema slugs.
- Colour blends interpolate sRGB values as `🖍️palette.mix` does (not linear light).
- Bare drag 0.35, bare snow hold 0.4, intercepted snow 100 Pa, leaf mass 0.2 kg/m² are authored estimates without a source.
- Solids too thin to print (or `slender`) are drawn as unfilled outlines.
- Unlisted poses lose snow, carried, imposed and live loads; listed ones scale carried/imposed loads with what is left of the non-leaf tissues.
- No clip title of the 67 plants names a season; about 30 summaries do, so the validator demands `summary` there.

## Open
- `evaluate` of a new state is much dearer than the transform where outlines are rebuilt from the body: lavender 1:50 0.3–3.5 s under load against 41 ms authored (body-shape unions). Keeping authored outlines whose id is a solid's (dropping or scaling them with the organ) would avoid most of it; it contradicts the decided replacement rule, so it is not done.
- `sharp` (PNG of the preview) is taken from the root `node_modules`, not declared in the staffage `package.json`.
- A season drawing can still violate the print profile (`unsuitable`, refused by `depict`); the full check reports it per stage and scale.
- The attachment check on large crowns with many parts has not been timed.

# Author Brief — Single-Family Houses

The dev's order: extend staffage with a new category of single-family houses, every house properly modelled with floor plans, sections, elevations and its terrain. You author ONE house from nothing to published: the row of `assign.md` named in your prompt. Eight authors work in parallel, one house each; a framework engineer builds the category, the `building` block and the drawing set at the same time.

Paths: repo root `R` = `/Users/ueli/Documents/semio` (read `R/CLAUDE.md` first). Product `S` = `R/🎓️teaching/🏛️architecture/🧍️staffage`. This ticket `K` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`. Tool ticket `T` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE` (tools only; not yours to edit).

## The contract

`K/design.md` is normative: category `houses`, the `building` block, the drawing set `representation.drawings` (floor plan per storey, roof plan, ≥ 2 sections, 4 elevations, site plan at 1:500), terrain, rig, poses, clips, structure, thermal. Read it completely first. Then learn the asset format from `S/README.md` (Pipeline, Conventions, Power, Front and plan views, Volume, 3D models), `S/🧬️schema/🟦️.ts` (typed twin with docstrings), two finished siblings read section by section with small python scripts (never dump whole files): `S/🗂️catalog/🧱️components/cantilever-balcony/🔣️.json` and `S/🗂️catalog/🧱️components/curtain-wall-bay/🔣️.json` (it uses `sections`), then `T/validator.md`, `T/design.md` and `T/r3-tools.md`.

The framework engineer adds `houses`, `building`, `drawings` and `cut` to the schema while you work. Until `r3-validate.ts` accepts them, validate a copy of your document with `category` set to `"components"` and `building`/`drawings` removed (write that copy with your author script to `K/assets/<slug>/🗑️generated/probe.json`); the full document is your deliverable. Check `S/🧬️schema/🟦️.ts` for `ArchitecturalDrawing` from time to time and switch to the real document as soon as it exists. If a rule of `design.md` is unclear or measurably wrong for your house, append `## <slug> — <topic>` to `K/requests.md` (re-read before writing) and take the most appropriate decision yourself.

## What a house asset is

- `category: "houses"`, `tags` include `"house"`, `"single-family"` plus site, structure and feature tags. `summary`, titles and every text `{ en, de }`, English first.
- **Architecture first**: a real, buildable and beautiful modern house. Before modelling write the room programme (rooms, areas, storey), the structural concept, the levels and the main dimensions into your report. Rooms have real sizes (living 30–50 m², bedrooms ≥ 12 m², bathrooms, kitchen, technical room in the cellar or ground floor), a real stair (rise ≤ 18 cm, going ≥ 27 cm, 2R + G ≈ 63 cm), doors 0.9 × 2.1 m, ceiling heights 2.6–3.0 m, slab build-ups ≈ 0.35–0.45 m, walls 0.35–0.45 m with insulation, flat roofs with parapets and roof build-up.
- **Form**: clean polygonal volumes (extrudes of exact polygons), asymmetric composition, crisp edges. The curved pipes are `sweep` solids along smooth arcs/splines with their real diameter, in a strong colour (material with the colour and a `tone`); where a pipe is railing it has a net or glass where the design asks for it. Glass plate railings are thin extrudes. Nets are thin, translucent solids or meshes of strands at 1:50.
- **Terrain** (design.md "Terrain"): the plot, the slope, the excavation for cellar and pool, the paths, the lawn, the street edge where the row says street. Pool with water surface, coping and steps. Wooden veranda with its boards at 1:50, steps and the substructure where visible.
- **Every scale** 1:50, 1:100, 1:200, 1:500: representations (standard three views + the full drawing set) and volumes (`body`, `thermal`, `structure`) each its own model for its smallest feature, the same house with the same ids, never the 1:50 list with entries deleted. At 1:500 the house is a well-proportioned massing with openings as recesses, pipes as single strokes.
- **Drawings are architecture drawings**: walls cut with poché/hatches and layers per scale, windows and doors with swing arcs, stairs with arrows, room names with m², levels, dimension chains, north arrow, section markers, terrain lines. They must agree with the body of the same scale (cut planes within 1 paper mm).
- **Structure**: the cantilever as bridge wall or pipe-supported (design.md "Structure"); report the tip deflection and the support moment with the numbers.
- **Rig, poses, clips, thermal, power**: as `design.md`; poses render closed, the swing swings naturally, sliding glass panels slide in their tracks.
- `exports`: all twelve formats as the siblings. `completion: "authored"`.

## Tools (native; never use `repo dashboard`)

```
cd "$T" ; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1) ; C="$K/assets/<slug>/🔣️.json"
$BUN r3-validate.ts --file "$C" --no-print                       # schema + validateAsset, inner loop
$BUN r3-validate.ts --file "$C" --scale N --rules silhouette,connected --no-print
$BUN r3-validate.ts --file "$C" --volumes                        # full proof
$BUN r3-sheet.ts --file "$C" --scale N [--list body|thermal|structure] [--pose ID] [--clip ID --t S] [--only <view>] [--cut]
$BUN r3-2d.ts --file "$C" --scale N [--pose ID] [--views light-line,light-solid,thermal,forces,moments]
$BUN "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C"          # whole product pipeline, must print ✓
```

OPEN every rendered sheet with the Read tool (every scale × body/thermal/structure, every pose at 1:50, the 2D drawings and every drawing of the set). Never claim to have seen an image you did not open. Build the document with ONE authoritative author script `K/assets/<slug>/author-<slug>.py` (python3, stdlib only) that states the hand-chosen numbers as named parameters (footprints, levels, wall thickness, openings) and writes the document; helpers that generate repeated shapes from those numbers (a wall with its layers, a window with sill and swing, a stair) are welcome — this is how an architect works with a CAD template, every number remains your decision. Keep the script so the document can be regenerated.

## Publish

When the full proof ends `VALID`, the check CLI prints `✓`, and you have looked at every sheet: write `K/assets/<slug>/distinction.json` (`{ "en", "de" }`, one sentence each telling this house from its siblings), then `cd "$K" && $BUN publish.ts <slug>` (the ONLY way you touch the catalog or the manifest; it needs the framework's category — if it refuses because `houses` is not there yet, keep perfecting and retry), then `cd "$T" && $BUN r3-validate.ts houses/<slug> --catalog-only` must print `VALID`.

## Rules

- One shared live worktree replicated to 50+ machines; others edit concurrently. NO git command that changes anything, no worktrees, no stash. Re-read a file right before you write it.
- Write only inside `K/assets/<slug>/`, your report `K/reports/<slug>.md`, `K/requests.md` (append) and tool output named after your slug. Never edit shared code, another asset, the manifest by hand, `K/design.md`, `K/brief.md`, `K/assign.md`, `K/publish.ts` or `AGENTS.md`.
- Never weaken a rule, threshold, test or tool. Report defects in `K/requests.md` with measurements and work around them.
- At most one tool process at a time, in the foreground, no background jobs, no sub-agents, no vitest suites. A killed tool: wait a few seconds and retry. Never wait for user input, never stop halfway, never ask: decide and note it in the report.
- No comments inside definitions; every docstring starts with a unique fitting emoji. Every path under 256 characters.

## Report

`K/reports/<slug>.md`: room programme and reference table with sources; model-vs-reference measurements; structural concept with tip deflection and support moment; rig, poses, clips; per scale solid counts and the drawing list; the final lines of the proof, the check CLI and the publish run; the sheets you opened; what remains imperfect, stated plainly. Final message: the report path and at most five lines.

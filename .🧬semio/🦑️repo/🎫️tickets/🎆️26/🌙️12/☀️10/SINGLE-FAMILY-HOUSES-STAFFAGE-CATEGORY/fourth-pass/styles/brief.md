# 🎭️ Styles of the Fourth Pass: Brief

The eight houses were redesigned (EPS shells, one facade each, chosen windows, one pipe line). Their renditions in the five styles show the OLD houses and are invalid now: they use materials that no longer exist (`render`, `insulation`, …). Each style is redrawn by one lane for all eight houses.

Workspace: run `. /private/tmp/claude-501/s/478989964727/scratchpad/env2.sh` in EVERY shell call. It sets `W` (private copy), `S` (staffage), `H` (catalog/houses), `K` (houses ticket), `Y` (styles ticket), `T` (tools), `P`, `BUN`, `X`; `repo tools exec` and `repo capacity run` work there through a stand-in. Write only: `$Y/🧰️<style>/` (the house scripts and, if needed, the house kit of your style), `$H/<slug>/🎭️styles/<style>/🔣️.json` (through the scripts), `$X/st/<style>/` (pictures), `$K/fourth-pass/styles/<style>.md` (report). Never write to /Users/ueli/Documents/semio, no git, no sub-agents, nothing published.

Read: `$K/🎭️styles-brief.md` (rules, ceilings, lessons, acceptance; the lists of tiny windows and old window rows in it are OUT OF DATE), `$Y/🧑‍🎨️rollout-brief.md`, `$Y/🎚️<style>-scale-rules.md`, `$K/reports/styles-<style>.md`, `$K/fourth-pass/brief.md` (the new design), `$K/fourth-pass/<slug>.md` (what changed per house), `$K/fourth-pass/styles/<slug>.md` (facts: materials, openings with positions, pipes, poses), `$K/fourth-pass/overview.png`, and your script of the house.

## What must be true for every house

1. Same style, same quality, same kit as before; the house itself is the new one: massing, levels, terrain and moving parts as in the realistic model, every wall opening at its new place in its new size (small ones may merge or be enlarged only as the scale rules allow, never back into a mechanical row), nothing left of the old one.
2. The one facade kind is recognisable in the language of the style at 1:50 and 1:100, few and bold instead of many and fine: upright ribs (slope), rhombi (garden), roundels (corner), tall hexagons (courtyard), lying ribs (hillside), irregular larch timbers in light concrete (street), smooth colour (twin, stacked). Solids stay under the part ceilings; draw the relief as few large figures or as drawn marks. The colour of the skin follows the pigment within the palette of the style: the eight houses must not all look alike.
3. The pipe is ONE clean line with the new course (compare `building.pipes` and the solids of the pipe in the 1:50 body), smooth in 2D and 3D, starting and ending where the realistic one does. Nothing old remains: wavy columns, second rails, stubs, loops.
4. Walls are closed solids with real openings or a pane set in front as your style does it; no slice through a wall shows.
5. Materials only from the facts file. `skin` for outer walls and soffits, `concrete` for solid parts, larch and others as there.
6. Titles, notes and decisions (en and de) describe the new house; no "tiny windows in a row", no "render".

## Per house

Order: garden-veranda, twin-cantilever, slope-cantilever, courtyard-pool, stacked-box, street-court, hillside-badminton, corner-football. Finish one completely before the next: script → `repo tools exec bun -- 🧰️check-styles-all.ts --style <style> --asset <slug>` (in `$Y`) prints `problems 0` → look at it → correct → look again.

Look: `cd $T && sh $P/run.sh $BUN r3-sheet.ts houses/<slug> --scale 50 --style <style> --only three-quarter --turn 35 --tilt 22 --no-rig --no-labels` (3D body), the look tools of your lane for the 2D sheets; beside it the realistic model with `--paint material`. Judge like the art director of the style: proportion, rhythm, line, does one recognise the house. At 1:100, 1:200 and 1:500 look at one 2D view and one 3D view each.

The Mac has 16 GB and five lanes work at once: one process at a time, everything through `run.sh` or the stand-in. A process ended with 143 or 137 was stopped by the memory guard: it repeats by itself.

Report (short, table): per house problems, solids and shapes per scale, what of the design carries the style, what remains. Final message: one line per house (`<slug>: problems N`), the path of ONE contact sheet with the 3D body of all eight houses at 1:50 in your style (`$X/st/<style>/all.png`, made with `$P/contact.ts`), and what remains.

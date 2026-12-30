# 🪟️ Real Openings in Every Style: Brief

The rule of the client: "The window segments are previewed as slice through the wall on the 3d models. Make sure only the cutout is visible." In goofy (all eight houses) and in manga (stacked box, corner football) panes still lie ON closed walls. They become openings.

Workspace and rules: `brief.md` beside this file (run `. /private/tmp/claude-501/s/478989964727/scratchpad/env2.sh` in EVERY shell call; write only where it allows; nothing live, no git, no sub-agents, one heavy process at a time through `run.sh`). The renditions there are accepted and live: keep massing, colours, pipe, facade figures, terrain, poses, texts and part counts; change walls and panes only.

## What must be true

1. Every window, door and glazed front stands in a hole of the wall solid (`extrude` with `holes`, or a frame of solids round the opening): one sees the reveal, then the glass or leaf set back at least 0.08 m behind the wall face at 1:50 and 1:100 (goofy may keep a soft bulge of the pane, but it stays behind the wall face).
2. Behind the glass is a room, not the wall: the space behind the opening is empty for at least 0.35 m and ends on a dark or lit inner surface of its own swatch. With the leaf open (`glazing-open`, `doors-open`) one looks into it, never on wall colour.
3. No facade figure, rib, rim or seam runs across an opening; nothing pokes through the wall round it; the inner box is invisible from outside except through openings.
4. Goofy stays goofy: openings with big round corners, a fat soft frame if the old pane had that look, rounded edges of the masses. A wall plate with holes in front of the soft mass is fine as long as the corners of the house stay round and no plate edge shows as a slice at a corner, at the roof rim or on the ground.
5. Bridge walls: small openings keep their number, place and size. Loggia ends stay open frames.
6. 1:200 and 1:500: the same truth with fewer openings; if the depth is below the feature size of the scale, a hole down to the inner box is enough.
7. The drawings (elevation, front, plan) agree with the body as `check-styles-all.ts` demands.

Helpful: `🧰️aquarell/h_kit.py` (`facade`, `push`, `cube`, `turned`: plates with cut openings in front of a core), `🧰️manga/house-kit.py` (`clad`, `cut`). Build it ONCE in the kit of the style, then use it in every house.

## Proof per house

`check-styles-all.ts --style <style> --asset <slug>` → `problems 0`; a look at 1:50 closed from two sides (turn 35 and 215), at the open pose near one opening, and at 1:200. Add one numeric check to your lane, `openings-check.py`: for every glazing solid of a house at 1:50 a ray from outside through its middle meets the glass before any `skin` solid, and without the glass meets no `skin`/`concrete` outer wall within 0.35 m behind the wall face; print `openings N, blocked 0`.

Report: section "Real openings" in `<style>.md`, contact sheet `$X/st/<style>/all.png` renewed (eight houses, 1:50) and `$X/st/<style>/open.png` with one close look into an opening per house.

## Second round: aquarell, futuristic, retro

The numeric check of the manga lane, run on these styles, found nearly every pane 0.03 to 0.04 m IN FRONT of a closed wall. The same rules hold for all eight houses; "goofy" above reads as your style.

- Model: the manga lane (`🧰️manga/house-kit.py`: `turned` for rotated walls, `rim` for the lining, walls as extrusions with holes; section "Real openings" in `manga.md`; picture `$X/st/manga/open.png`).
- Copy `🧰️manga/openings-check.py` into the folder of your style as `openings-check.py`, let it read your style, adapt only the names by which it recognises panes, doors, frames, rails and windows that look through a loggia. Do not weaken its distances or its rule on what one sees behind the glass.
- Usual solution: the closed core of each mass becomes walls with cut openings round an empty room, or the core is drawn back behind them by at least 0.45 m where openings are and ends on an inner surface of its own swatch.
- Light lines, washes and frames of the style move into the reveal with the pane; none crosses the opening.
- Part ceilings stay (75 / 60 / 40 % of 1:50); merge rooms of one storey behind one wall into one empty space to save solids.

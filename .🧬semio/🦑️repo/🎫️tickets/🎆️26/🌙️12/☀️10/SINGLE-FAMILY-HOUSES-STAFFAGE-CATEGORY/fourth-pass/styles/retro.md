# 📻 Retro: The Eight Houses of the Fourth Pass (2026-12-28)

All eight scripts `🧰️retro/<slug>.py` were rewritten to the new houses; nothing of the old geometry is reused except plot cuts and terrain. Every house is drawn at 1:50, 1:100, 1:200 and 1:500 (three views and the 3D body).

`🧰️check-styles-all.ts --style retro` on the eight houses: renditions 8, scales 32, problems 0. `🧰️check-volumes.ts`: all valid. One pose (glazing-open or swing-out) and the clip doors-open at 3 s were drawn at 1:100 for every house, issues 0.

Contact sheet of the 3D bodies at 1:50: `$X/st/retro/all.png`; poses and clips: `$X/st/retro/poses.png`; per house `$X/st/retro/<slug>-mix.png` (1:100, 1:200, 1:500).

## Per house

Shapes are elevation/front/plan. All counts lie inside the ceiling for houses (75, 60 and 40 % of 1:50, per view and for the solids).

| house | problems | 1:50 shapes / solids | 1:100 | 1:200 | 1:500 | skin and the one facade | pipe |
|---|---|---|---|---|---|---|---|
| garden-veranda | 0 | 62/58/51 / 139 | 45/43/36 / 104 | 36/34/30 / 71 | 24/22/20 / 32 | cream under a harlequin of petrol rhombi (1:500 smooth) | mustard |
| twin-cantilever | 0 | 69/70/65 / 121 | 51/48/48 / 90 | 35/37/39 / 63 | 25/28/26 / 48 | flat petrol, cream lit panes, no drawing | burnt orange |
| slope-cantilever | 0 | 48/62/47 / 132 | 29/44/32 / 97 | 27/35/27 / 70 | 19/24/18 / 47 | cream with irregular upright mustard ribs, petrol roofs | burnt orange |
| courtyard-pool | 0 | 41/53/45 / 166 | 22/39/32 / 124 | 20/28/27 / 88 | 13/20/18 / 47 | cream with tall brown-black honeycomb rings (1:500 smooth), petrol roof | burnt orange |
| stacked-box | 0 | 73/59/42 / 131 | 51/38/26 / 96 | 37/31/22 / 77 | 29/23/16 / 52 | flat mustard on a burnt-orange slope | petrol |
| street-court | 0 | 60/53/43 / 201 | 41/35/31 / 144 | 34/25/25 / 108 | 24/18/17 / 68 | cream with irregular burnt-orange larch timbers | seven petrol arches |
| hillside-badminton | 0 | 59/50/44 / 159 | 39/29/32 / 113 | 32/24/24 / 90 | 23/17/17 / 54 | brown-black with irregular lying cream ribs that meet at the corners | seven petrol arches |
| corner-football | 0 | 46/52/39 / 185 | 26/37/26 / 126 | 21/28/20 / 86 | 15/20/15 / 63 | burnt orange with cream roundels, at every scale | seven petrol arches |

## What carries the style

- One ink per pigment, one large figure per ornament. Figures are one third to about twice larger than true, whole everywhere, and skip every opening.
- Walls are single cuts over all storeys with their parapet; panes stand back in cut openings in dark (hillside: cream) frames. Every opening of the facts file stands at its place in its size at 1:50.
- Two-tone shadow: a thin dark plate under the cantilevers, dark plinths and dark cut faces of the ground.
- The pipe is one tube with the corners and radii of the realistic line, carried without twist.

## Kit (`retro_h_house.py`)

New: `ornament` and `lattice` (figures on a facade, whole figures only), `ribs` (comb of ribs or timbers, upright or lying), `tube` and `bent` (smooth pipe), `arches`, `stripes`, `again` (repeated solid), `band` (thin sheet along a line), openings in `plate`, `side` and `cross`, layers per view. `retro-h-look.ts` draws the three views of a scale as the product prints them.

## Departures from the realistic colours, stated in the decisions

- stacked-box: the lawn is burnt orange, because the yellow house would drown in the usual mustard lawn.
- corner-football: the green pitch is mustard, like every lawn of the style.
- Glass guards print as solid cream or mustard bands, as glass always is opaque in this style.

## What remains

- A solid repeated with `again` counts as one solid; the 1:100 to 1:500 counts of arches, net cords and ornament rows are counts of declared solids, not of visible copies.
- stacked-box: the west window of the middle box is not drawn in the elevation (seen at 15 degrees, it would swallow the bend of the petrol pipe); it is in the 3D body.
- Windows and doors on the sides that no drawing shows (north, west or garden side, by house) are in the 3D body only.
- At 1:200 the honeycomb and the rhombi leave the narrow piers between windows empty, because only whole figures are set.
- The Ajv check of the whole catalogue names three invalid files, none of them a house or retro: kneeling-gardener/manga, used-roof-exhaust-fan/aquarell, used-saxophone/futuristic.

## Real openings

Every window, door and glazed front stands in a cut through its wall at all four scales, its front 0.10 m behind the wall face (a sliding leaf 0.15 to 0.19 m); behind it an empty room ends on a lit heart in an ink the wall does not have. Proof: `🧰️retro/openings-check.py`, the check of the manga lane.

| House | Problems (all scales) | Openings 1:50, 1:100, 1:200, 1:500 | Blocked | Heart | What changed |
|---|---|---|---|---|---|
| garden-veranda-house | 0 | 22, 22, 18, 10 | 0 | mustard | wing wall in two cuts, larch door in an opening |
| twin-cantilever-house | 0 | 28, 28, 25, 18 | 0 | mustard | two hearts, cream floors |
| slope-cantilever-house | 0 | 23, 23, 21, 12 | 0 | burnt orange | ribs end at the windows, two hearts, floor |
| courtyard-pool-house | 0 | 31, 31, 30, 23 | 0 | mustard | one heart in the U, floor |
| stacked-box-house | 0 | 31, 31, 30, 17 | 0 | burnt orange | bottom box, top box and cellar are walls round rooms instead of closed blocks; the cellar slider closes a gap between two fixed panes |
| street-court-house | 0 | 40, 40, 37, 26 | 0 | mustard | timbers end at the windows, dining pane split so that the leaf bares a hole |
| hillside-badminton-house | 0 | 26, 26, 23, 15 | 0 | burnt orange | ribs end at the windows, one stepping heart, top glass split round its leaf |
| corner-football-house | 0 | 32, 32, 31, 22 | 0 | mustard | slanting entrance wall cut, dining pane split round its leaf |

- Kit (`retro_h_house.py`): `pane` sets frame and pane back and asks for its opening; `open` (called by `write`) cuts all openings through the wall and the ribs on it, in the body and in the drawing that looks at the face, and names a part it cannot cut; `room` is heart and floor; `turned`, `turned_pane`, `turned_wall` do the same on walls at any angle. The kit now needs `shapely` when a script runs.
- Check, adapted in names only, distances and colour rule unchanged: the ink of the wall is never allowed behind the glass (no exception for black); `-fin-` counts as a mullion; glass guards standing before a window (`guard` with a glass material) do not cover it; the windows that look through a loggia or roof terrace onto its far wall and are exempt from the colour rule are all `loggia` windows, `window-bench` (garden) and `window-terrace-seat` (corner).
- The check looks at the first copy of a repeated solid only (at 1:500 five pairs on street-court; the second fixed cellar pane on stacked-box). Their walls are cut by the same rule and were looked at.
- Solids rose most where ribs or timbers are cut into pieces (street 142 to 201, hillside 118 to 159, slope 106 to 132 at 1:50); the smaller scales stay inside 75 / 60 / 40 % of the new 1:50.
- Drawings: the opened leaf bares the lit heart in every drawing that shows a moving leaf (`poses.png`). Courtyard: the three court panes that stand hidden behind the west wall left the elevation.
- Looked at: 1:50 from turn 35 and 215, the open pose close up, the three drawings of every scale, 1:100 to 1:500 at turn 35.

What remains:

- The hearts are plain solids about 1 m behind the glass, not modelled rooms. Cream floors exist at 1:50 (twin and slope, and the garden floor, also coarser); elsewhere at 1:100 and below one would see the ground at the foot of an open leaf.
- Through the open dining leaf of the twin house one sees, at a slant, the petrol inner face of the bridge wall beside the heart.
- The glass stair house on the roof of the twin house stays a solid cream block: it is not an opening in a wall.
- street-court, front at 1:50: thin lines of the roof stair guard show through the loggia glass. That part was not touched.
- Pictures: `$X/st/retro/all.png` (1:50) and `$X/st/retro/open.png` (one look into an opening per house, pose `glazing-open`).

# Cover Model of the Finger Exercise Large-Language-Models

## Result

- `🎓️teaching/🏛️architecture/🤖️ai/📝️assignment/model.tex` (63 kB) defines `\LlmCoverAxonometry` and the staffage macros `\LlmStaffageCoffee`, `\LlmStaffageWalker`, `\LlmStaffageChild`, `\LlmStaffageDog`, `\LlmStaffageDeer`, `\LlmStaffageSpruce`, `\LlmStaffagePine`. Nothing else, no labels, dimensions, nodes, math or dashed lines.
- The file is generated. Do not edit it by hand: change `cover-model.py` and run it again.
- Colours are only `semio-dark` mixed into `semio-light` (style `ink=<percent>`). The Print colours are the same in both themes, so the picture is a light snow field in the light and in the dark theme; every line of the picture lies on that field or on the house, so nothing dark stands on the dark page.
- Previews of the real cover (class `assignment`, German): `cover-preview-light.png` and `cover-preview-dark.png` in this ticket folder.

## The House

Building coordinates in metres, x east, y north, z up. Isometric view from the south-east with the vectors of the energy cover: x = (.866, −.5), y = (.866, .5), z = (0, 1). Walls are 0.5 m thick, glass sits on the inside face, so every opening is a 0.5 m deep recess. Roofs are flat with a 0.3 m parapet as wide as the wall.

| Volume | x | y | z | Openings |
|---|---|---|---|---|
| Ground floor | 0 … 6.5 | 0 … 10 | 0 … 3.1 | south: door, window; east: terrace glazing under the cantilever, small window |
| Upper bar | 1.5 … 11 | 1.5 … 6 | 3.1 … 6.3 | south: tall slot, 5.7 m ribbon; east: picture window. Cantilevers 4.5 m east over the terrace |
| Tower | 2.5 … 8 | 7.5 … 11.5 | 3.1 … 7.5 | south: roof-terrace door, tall slot; east: window. Cantilevers 1.5 m east and north |
| Plinth | −0.5 … 12 | −2 … 0 and 0 … 7 (x from 6.5) | 0 … 0.15 | concrete terrace |
| Chimney | 2.3 … 3.2 | 3.6 … 4.5 | 6.3 … 7.4 | |

Formwork joints: horizontal every 1.05 m, vertical every 2.5 m on the outer south and east faces. Sun from south-south-west (azimuth 202.5°), elevation 33° for the long shadows of Oulu.

## How `cover-model.py` Works

1. Every volume becomes boxes: a core (its south and east faces are the glass plane), wall cells around the openings, two parapet boxes. Plinth and chimney are plain boxes.
2. Hidden surfaces: every camera-facing face is clipped against all faces in front of it (convex polygon subtraction, depth compared along the view ray), so the result is exact and needs no drawing order.
3. Shadows: every box is projected along the sun ray onto ground, roofs, terrace, south faces, sills and glass, clipped to the receiving face and to its visible part. East faces are in their own shade.
4. Outlines come from the boundary of the visible region of every plane: 0.8 pt where the ground is behind, 0.35 pt elsewhere. Joints and mullions are clipped segments at 0.2 pt.
5. Regions of one tone are merged into one path, coordinates are picture-plane metres with two decimals, the picture is scaled to 15.8 cm width (the cover window is about 18 cm × 20 cm; 16.6 cm gave an overfull box).
6. Staffage is placed at the projected position, its bounding box is clipped against the house (billboard through the foot point), and it is drawn after the house in depth order inside that clip. Its shadow comes from boxes, cones and balls next to the position in `STAFFAGE`.

## Staffage

All from `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog`, exported with the catalogue command line (style `realistic`, view `light-line`, viewpoint `axonometric`, camera elevation 35.2644°). Camera azimuth = 135° − compass heading of the asset.

| Macro | Asset | Pose | Camera azimuth | Position (x, y, z) | Scale |
|---|---|---|---|---|---|
| `\LlmStaffageCoffee` | `👤️humans/person-drinking-coffee` | `sipping` | 20° | terrace under the cantilever, (9.6, 2.2, 0.15) | 1 |
| `\LlmStaffageWalker` | `👤️humans/person-in-winter-coat` | `contact-left` | 45° (walks east) | in front of the door, (2.9, −1.1, 0.15) | 1 |
| `\LlmStaffageChild` | `👤️humans/schoolchild-with-backpack` | `walking-midstance` | 45° | (4.1, −1.35, 0.15) | 1 |
| `\LlmStaffageDog` | `🐕️animals/labrador-dog` | `trot-phase-2` | 45° | snow in front of the plinth, (5.6, −3.4, 0) | 1 |
| `\LlmStaffageDeer` | `🐕️animals/roe-deer` | `alert` | −20° | west of the house, (−3.4, 0.6, 0) | 1 |
| `\LlmStaffageSpruce` | `🌳️vegetation/norway-spruce` | `snow` | 45° | (−4.0, 5.6, 0) and (−4.4, 3.0, 0) | 0.33 and 0.25 |
| `\LlmStaffagePine` | `🌳️vegetation/scots-pine` | `snow` | 45° | behind the house (−3.0, 9.5, 0) and east (12.8, 10.4, 0) | 0.4 and 0.3 |

The catalogue trees are 22 m and 30 m tall, so they are scaled down to young trees of 7 to 10 m. Tried and dropped: `multi-stem-birch` in pose `ice` (120 kB of short strokes that read as a black tangle), `city-bicycle` (33 kB).

## Reproducing

From the repo root:

1. `sh <ticket>/cover-staffage-export.sh` writes the SVG exports to `🗑️generated/staffage` (all assets in parallel; one `repo tools exec` call took two to seven minutes).
2. `python3 <ticket>/cover-staffage-tikz.py` writes `🗑️generated/staffage/staffage.tex` and `staffage.json` (bounding boxes). Paths smaller than 5 cm (people) or 0.5 m (trees) are dropped.
3. `python3 <ticket>/cover-model.py` writes `model.tex` of the assignment (`draft` as argument writes `🗑️generated/model.tex` instead).
4. `sh <ticket>/cover-preview.sh <model.tex> light|dark [stage folder]` compiles `draft-harness.tex` with the real class through the registered tectonic in a stage folder outside the repo and renders page 1 with `sips` to `🗑️generated/cover-<theme>.png`.

## Verification

- Light and dark cover compile without errors and without overfull boxes. Both were reviewed as images: the house reads as three stacked concrete volumes with deep window recesses, the trees behind the house are cut by it, the people stand in front of it, shadows fall to the north-north-east on ground, terrace, roofs and walls.
- `model.tex` contains only `\Llm…` macros, `\fill`, `\draw`, `\clip` and scopes.
- Not run: the assignment's own test and the managed build; they belong to the agent that writes `de.tex` and `en.tex`.

## Notes

- The catalogue command line wants `--style` and `--lang` now; its doc comment still says `--language`, which is refused.
- No local XeLaTeX, `pdftoppm` or `mutool` on this Mac: tectonic comes from `repo tools list`, the PNG from `sips`.

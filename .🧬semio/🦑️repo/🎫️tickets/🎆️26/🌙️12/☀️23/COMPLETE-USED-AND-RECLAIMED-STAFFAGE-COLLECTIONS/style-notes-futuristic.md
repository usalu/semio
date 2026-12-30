# 🛸️ Style Notes: Futuristic on Used and Reclaimed Assets

Read after `K/styles-brief.md`. Canon: `T2/🎚️futuristic-scale-rules.md` (binding), registry `S/🗂️catalog/🎭️styles/futuristic/🔣️.json`, library `T2/🧰️futuristic/plant_studio.py` → `bench_c.py` → `T2/engine.py`. Checked on 2026-12-23 against those files and all 125 published used/reclaimed futuristic siblings (every one is a `Plant` script); the skeleton below was run and previewed (validators ok, all deviations 0.0 %).

## Palette (the only eight swatches; `light` / `dark` theme)

Ink `#0a3d8f` / `#5ff2ff` on paper `#f1f5fc` / `#050a1e`; outline `glow`, factor 1, butt, miter; fill `bands` 4 steps darker, light from 135°; 3D lit, roughness 0.3, metallic 0.85, hull 0.18 mm.

| Letter | Swatch | light / dark | tone |
|---|---|---|---|
| `D` | `hull-deep` | `#1a2a63` / `#0a1238` | 0.14 |
| `H` | `hull` | `#2c4a9a` / `#13296b` | 0.26 |
| `L` | `hull-lift` | `#4f76c6` / `#21459a` | 0.42 |
| `V` | `visor` | `#3d8fb8` / `#0d5378` | 0.5 |
| `O` | `holo` | `#62b9cf` / `#127f9c` | 0.6 |
| `C` | `cyan` (emissive) | `#00b4dc` / `#35e6ff` | 0.86 |
| `M` | `magenta` (emissive) | `#e0189a` / `#ff3dc8` | 0.62 |
| none | `glow` (emissive) `#ffffff` / `#eaffff` | not reachable through `Plant.cut`; the used siblings never use it | 0.97 |

Material decides the navy step or the light, never a new colour (share of the siblings' solids in brackets). `material` is always an id of the asset's own `materials` (from `K/reports/<slug>.md`).

| Material | Swatch as the siblings paint it |
|---|---|
| Old timber | weathered mass `H` (37 %), the raised or paler board `L` (33 %), bearers, pallets, sleepers, backs `D` (25 %); a fresh cut or replacement board `C`, pale end grain `O` or `L` |
| Rusty steel | the section stays `H` with `D` foot and `L` crown; the rusted or flame-cut part is the light: `C` plate, one `M` mark |
| Zinc, galvanised, aluminium | `H` mass, `O` for sheet faces and tubes (23 %), `C` for the bright fitting, `D` feet |
| Glass, polycarbonate, acrylic | `O` (42 %; yellowed panes too), `C` for the one lit or clear pane, `V` for dark glass (porthole, screen) |
| Stone, concrete, brick, clay | alternate `D` / `H` / `L` between neighbours (37 / 33 / 28 %); never a light |
| Ceramic, enamel | `L` body with `C` rim strips; shadowed well `O` or `D` |
| Brass, copper, nickel | `C` (51 %) or `O` (26 %); casings `L` |
| Painted sheet metal, white goods | `H` case, `L` top or control panel, `C` status light or door panel |
| Plastics, rubber | rubber, tyres, gaskets `D`; cases `H` / `L`; faded or translucent plastic `O`; labels `C` |
| Textile, leather | blankets and covers `V` (32 %); faded velour `O`; straps and webbing `M` |
| Foliage, moss, algae, water | algae or biofilm `O`, water `C`, bark `V`, soil `D` |

Touching plates of one swatch merge: step the navy between neighbours (rows of a stack `H D H L H`). Every asset shows at least one `C` at every scale; at most one `M` motif.

## Traces of use (a plate of its own or a cut in the outline; no strokes, no texture, no hatch)

| Trace | How | Sibling |
|---|---|---|
| Notch, chipped edge, broken corner | extra points in the `sail` profile; a chipped nosing as its own small `L` sail on the edge | `reclaimed-oak-beam.py`, `reclaimed-precast-stair.py` (`wear-nose`) |
| Replacement, repair | the whole new part `C` among `H` / `L` old ones | `used-backrest-park-bench.py`, `used-tree-surround-bench.py`, `used-beer-garden-set.py` |
| Rust bloom, flame cut | `C` plate standing proud of the section at the place; a 14 mm high `M` strip as inspection mark, `-` at 1:500 | `reclaimed-steel-i-beam.py` |
| Stain, algae, limescale | flat `O` crystal 2 mm proud of the face, `-` at 1:500 | `used-concrete-bench-block.py` (`corner-scar`) |
| Faded, yellowed, scuffed | the part in `O` instead of `H` / `C` (one of several equal panels stays `C`) | `used-bicycle-shelter.py`, `used-recycling-bin-cluster.py`, `used-violin.py` |
| Label, tape, sticker | `C` label 1 mm proud, `O` tape band | `used-moving-boxes.py` |
| Dent | no sibling; cut it into the `sail` outline as a 45° facet, or set a `D` crystal on the face | none |

Marks sit on the face a view sees (elevation looks at −z, front at +x, plan from above). The one trace that tells the story survives to 1:500, widened to 0.075 m as a full-width band; the others get `-`.

## Scales: line and budget (2D and 3D are the same parts: one line gives one solid and one shape per view; a `crystal` gives three)

| | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|
| `penMm` on every shape (set by the library; registry body pen 0.18 / 0.15 / 0.13 / 0.11 is not used) | 0.13 | 0.11 | 0.09 | 0.08 |
| 3D hull | 0.18 mm paper at every scale; no `outlineMm` (humans only) |
| Plate smaller side / silhouette strut | 0.03 / 0.0125 m | 0.06 / 0.025 | 0.12 / 0.05 | 0.30 / 0.125 |
| Chamfer leg (`crystal` corner), proud height of a light | 0.01 m | 0.02 | 0.04 | 0.10 |
| Light strip width / node | 0.0075 / 0.015 m | 0.015 / 0.03 | 0.03 / 0.06 | 0.075 / 0.15 |
| Siblings: solids median (quartiles; range) | 31 (24 to 39; 10 to 174) | 31 | 30 | 30 (23 to 39; 10 to 91) |
| Target, binding (scale rules section 3) | 24 to 40, more for a rich asset | 50 to 65 % | 25 to 35 % | 8 to 18 %, 2 to 10 plates per view including the signature light |

The siblings keep nearly every part at every scale and only grow the chamfer (corner × 1 / 1.25 / 1.6 / 2: `.025 .031 .039 .05`) and widen thin parts toward the inside; that is the weakest point of the collection. Do both: grow chamfers and widen, and give fittings, second traces and parts below the limit a `-` cell. Merge neighbours into one larger part drawn for that scale instead of repeating the 1:50 list. Never drop a part that sits on a bone that moves alone. That, or an asset under 25 shapes at 1:50, is the only reason to stay above the target; give the reason in the report. Roles: `Plant` writes `body` for everything, so nothing vanishes in line views and the 1:500 rule is met.

## Library (metres at rest: ahead x, up y, left z)

`Plant(slug, hull_material, light_material, folder)`: `D` / `H` / `L` default to the first material, every other letter to the second; `@id` in the finish overrides. `s.fig.frames[bone]` (`o`, `u`, `v`, `w`), `s.fig.bounds["50"]` = realistic box `[x0, y0, z0, x1, y1, z1]`. One line: `kind bone id LETTER[@material]|1:50|1:100|1:200|1:500`, exactly four cells, `-` leaves the part out. `bone` may be `a/b`: `b` at 1:500.

| Kind | Cell | Use |
|---|---|---|
| `crystal` | `x0 x1 y0 y1 z0 z1 corner edge` world box | every box: three plates `id-rear`, `id`, `id-face`; `edge` 0.12 to 0.23 is the share of the depth each bevelled band takes |
| `sail` | `z0 z1` then `x y` pairs, world side outline | any side profile (notches, tapers, wedges) |
| `turn` | `lateral` then `u r` pairs along the bone | octagonal pipes, bells, drums, posts; `lateral` flattens (cello 2.25, case 1.65) |
| `facet` / `slab` / `cross` | `w0 w1` + `u v` / `v0 v1` + `u w` / `u0 u1` + `v w`, bone-local | parts on swinging bones: doors, lids, flaps |
| `beam` | `u0 u1 w0 w1 r0 r1 depth` | tapered standard along a bone |
| `rim` | `z0 z1 outer inner count` | faceted ring of plates |

```python
"""🛸 <One sentence on the asset.>"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant

s = Plant("reclaimed-oak-beam", "oak-weathered", "oak-fresh", "🧱️components")
s.cut("""
crystal bearer-left sleeper-a D@softwood|1.0 1.1 0 .10 -.30 .30 .010 .16|1.0 1.1 0 .10 -.30 .30 .014 .16|1.0 1.1 0 .10 -.30 .30 .018 .16|1.0 1.1 0 .10 -.30 .30 .022 .16
crystal bearer-right sleeper-b D@softwood|4.1 4.2 0 .10 -.30 .30 .010 .16|4.1 4.2 0 .10 -.30 .30 .014 .16|4.1 4.2 0 .10 -.30 .30 .018 .16|4.1 4.2 0 .10 -.30 .30 .022 .16
sail beam shaft H|-.10 .10 0 .12 .03 .10 5.2 .10 5.2 .27 5.13 .34 .07 .34 0 .30|-.10 .10 0 .12 .03 .10 5.2 .10 5.2 .27 5.13 .34 .07 .34 0 .30|-.10 .10 0 .13 .04 .10 5.2 .10 5.2 .26 5.12 .34 .08 .34 0 .29|-.10 .10 0 .14 .05 .10 5.2 .10 5.2 .25 5.10 .34 .10 .34 0 .28
crystal beam sawn-end C|5.19 5.20 .12 .30 -.08 .08 .008 .18|5.18 5.20 .12 .30 -.08 .08 .010 .18|5.16 5.20 .12 .30 -.08 .08 .014 .18|5.10 5.20 .12 .30 -.10 .10 .020 .18
""")
s.finish(["Essence en", "Essenz de", "Proportions en", "Proportionen de"],
         [["Simplified 1:50 en", "de", "Omitted 1:50 en", "de"], ["1:100 en", "de", "en", "de"], ["1:200 en", "de", "en", "de"], ["1:500 en", "de", "en", "de"]])
```

File `K/🧰️futuristic/<slug>.py`; folder and slug from `K/assign.json`. Run from `R`:

```
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/<slug>.py"     # prints shapes, solids and the envelope per scale, writes the catalog rendition
STAFFAGE_STYLE_OUT="$K/🗑️generated/futuristic/try" python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/<slug>.py"     # dry run into …/try/<folder>/<slug>/🎭️styles/futuristic/🔣️.json
python3 "$K/slot.py" $BUN "$T2/🧰️styled-model-preview.ts" --asset <slug> --style futuristic --scale 50 --out "$K/🗑️generated/futuristic" [--rendition <dry-run file>] [--pose ID | --clip ID --t S]
```

## Siblings to imitate

| Collection | Scripts in `T2/🧰️futuristic/` |
|---|---|
| reclaimed-components | `reclaimed-oak-beam.py` (notched sail, pale end), `reclaimed-steel-i-beam.py` (three navy steps of one section, rust light, mark dropped at 1:500) |
| used-household-objects | `used-bathtub.py` (tapered shell, rim lights, blanket), `used-washing-machine.py` (door as `cross` on its hinge bone, `turn` drum, status light) |
| used-park-objects | `used-backrest-park-bench.py` (`beam` standards, replacement board), `used-concrete-bench-block.py` (scar, fewer solids at 1:500); large: `used-bicycle-shelter.py` |
| used-instruments | `used-cello.py` (flattened `turn` bodies, case), `used-trumpet.py` (`slab` lid, `turn` bell, valve rows) |
| used-hvac-components | `used-forced-draught-oil-burner.py` (`turn` nozzle, magenta gauge), `used-trench-convector.py` (lip lights, exchanger light); their decision texts are one boilerplate for all: write your own |

## Pitfalls

- **`python3` is 3.9 here** and dies with `zip() takes no keyword arguments`: use `python3.12`. A line without exactly four cells raises the same `zip` error.
- **Rejections before writing:** `unknown material` (id not in the asset), `duplicate solid` (two parts with one id; a `crystal` also owns `id-rear` and `id-face`), `KeyError` (bone not in the rig), `profile must advance` (`turn` u values must rise).
- **`crystal` and `sail` assume a bone whose lateral axis `w` is level** (`sail`: `w` = +z). On a bone with a vertical or tilted `w`, look at `s.fig.frames[bone]` and use `facet` / `slab` / `cross` in bone coordinates.
- **Envelope is 6 % per axis** (`style-envelope`), against the realistic body of the same scale, in every pose: read the envelope line the script prints, keep the outer plates on `bounds`, widen inward. Siblings stay under 1.5 %.
- **Silhouette:** "3D vs 2D rendition" is 0.0 % by construction. "3D vs realistic 2D" (siblings ≤ 1.1 %) grows when a part is missing, a round body is boxed (use `turn`) or a long diagonal is a box (use `sail`).
- **Rig:** every plate is rigid on one bone (no weights). Put each moving part on its own bone; check one pose and one clip at 1:50. `note … bones the realistic scale does not use` at 1:500: bind with `a/b` or drop the part there.
- **Ground:** contacts on y = 0; a widened part must grow upward or inward, never below 0 or beyond the box.
- **Print suitability** is not tested by the style tools: it is the feature table above. Below the limit a plate prints as one line and a light is swallowed by the hull outline: widen, merge or drop.
- **Paint order** comes from the true depth of each plate, not from the line order: a mark flush with its face can sink behind it, so let it stand proud (the siblings use 1 to 2 mm at 1:50; the scale rules ask for the proud height of the table at coarser scales).
- `manifest-styles-mismatch` stays until `python3 "$K/slot.py" $BUN "$K/publish.ts" <slug>`. `provenance.created` of a new file is written as `2026-11-30` by the shared `write`: after the first real run set it to the actual authoring date in your own rendition file (reruns keep the value of an existing file; check it at the end). Do not patch the library.
- The first run builds `T2/🗑️generated/futuristic/inspect/<slug>.json` (bone frames) and rebuilds it when the asset is newer; if the realistic file changes, rerun the script and both checks.

## Lessons from the coordinator's reviews

- **Slopes exist.** Roofs, bowls, hoppers and hoods are never stepped pyramids: an `extrude` solid takes `taperTo: [a, b]` (end profile scale per axis) and an octagon extruded along the vertical with it is a pitched frustum, also on an axis-aligned rig. `bench_c.py:136` (`beam`) and `kneeling-gardener-modules.py` show it; add the solid and its trapezoid shapes in your own script when `Plant` has no line for it.
- **Joints touch.** At 1:200 and 1:500 no brace, post or rail ends in mid-air beside the part that carries it. Look at elevation and front for paper-white slits.
- **Ground in every pose.** Thickened links, ropes and flaps that lie down in a pose must stay on or above y = 0: widen away from the ground.
- **Look at the pose sheet**, reading its envelope is not enough. Run tools in the foreground, no background waits.
- **The ink hull is drawn at every scale** since the engine update of 2026-12-23 23:35 (sheets rendered before it showed none at 1:200 and 1:500). At 0.18 mm it swallows lights and small plates from 1:200 up on nearly every asset, and no validator reports it. Look at the four axonometric panels of every scale: the `cyan` signature must be visible. End each script with `fine_lines(s, {…hull mm per scale…}, {…2D pen mm per scale…})` (`from fine_lines import fine_lines` after the `Plant` import; `K/🧰️futuristic/fine_lines.py` sets `outlineMm` and `penMm`, the checks accept it). Starting values: under about 1.5 m `{100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.04}`; larger things `{200: 0.1, 500: 0.05}`; thin chains, rods and strings thinner still.
- **One review command** (about half a minute instead of several previews): `python3 "$K/🧰️futuristic/review.py" <slug> [--pose ID | --clip ID --t S] [--scales 200,500] [--no-checks]` runs both checks, all validators, envelope and silhouette numbers and writes two pictures to `K/🗑️generated/futuristic/<slug>/`: `<slug>-2d.png` (the drawing as the product paints it, all scales) and `<slug>-3d.png` (the contact sheets of all scales). It takes `slot.py` by itself. Look at both; they are also what the coordinator reviews, so leave those two files and no other previews.
- **Trust the painted 2D sheet, not the violet silhouettes.** The contact sheet draws shapes translucent; in the product an opaque plate in front hides glass and lights behind it (roof window, 1:200 and 1:500: the pane was painted over). Check in `<slug>-2d.png` that pane and signature light are visible in the view that should show them.
- **Paint order comes from the body, not from the library.** `Plant` ranks a 2D shape by its nearest point only; on everything that leans, legs and posts were painted over what hides them and marks sank below their own plate. End every script with `paint_order(s)` after `fine_lines(...)` (`from paint_order import paint_order`). It prints the visible area with a wrong swatch per view: the default pose should be below about 2 %; a high value in another pose comes from plates of one bone that turn over (the product cannot re-sort those), say so in the report.
- **Never restate the realistic solids.** `python3 "$K/🧰️futuristic/copies.py" <slug>` lists solids whose geometry equals a realistic one. Only a few plain bars may remain; pallets, trestles, frames and table legs are redrawn in style too.

# 🤪️ Style Notes: Goofy on Used and Reclaimed Assets

Read after `K/styles-brief.md`. Canon: `T2/🎚️goofy-scale-rules.md` (binding), registry `S/🗂️catalog/🎭️styles/goofy/🔣️.json`, library `T2/🧰️goofy/` (`board.py` → `c_kit.py` → `e_kit.py` → `objects_board.py`). Everything below was checked against those files and the 125 published used/reclaimed goofy siblings on 2026-12-23; the skeleton was run.

## Palette (the only seven swatches; `TONE` of `board.py` knows no other)

`cherry` #e5002d · `sunflower` #ffc81e · `sky` #2fa8f0 · `grass` #3fbf4a · `cream` #fff6e0 · `ink` #1b1622 · `shade` #8c6a55 (cocoa, the single shadow tone). Contour is the registry ink #1b1622 on paper #fffdf5, one round brush line (`paint.outline.factor` 2.5), flat fill, unlit 3D. `tone` is set by the library. `material` is always an id of the asset's own `materials` (take them from `K/reports/<slug>.md`).

| Material | Swatch as the siblings paint it |
|---|---|
| Old timber | weathered, greyed, waxed dark: `shade`; fresh cut, replacement board, varnish, pallet: `sunflower`; orange pine or painted fronts: `cherry`; end grain: `cream` |
| Rusty steel | the rusted part or rust bloom: `cherry` (on a dark part `shade`); mill scale flakes: `sunflower` |
| Zinc, galvanised, aluminium | `sky`; pale or anodised: `cream`; fins and shadowed wells: `shade` |
| Glass | `sky`; a crack is an `ink` hose on it |
| Stone, concrete, brick | sandstone, light stone, fresh break: `cream`; concrete, weathered stone: `shade`; brick, clay tile: `cherry` |
| Ceramic, porcelain, enamel | `cream` |
| Brass, copper | brass: `sunflower` (worn mouth or inside: `shade`); copper: `cherry`; silver plate: `cream` |
| Painted sheet metal | the paint's nearest primary: `grass`, `cherry`, `sky`; white goods and faded powder coat: `cream` |
| Plastics, rubber | black, tyres, wheels: `ink`; white: `cream`; grey: `shade`; coloured cases keep their primary |

Touching parts of one swatch merge in unlit 3D: alternate the swatch (one `sunflower` board among `shade` ones) or let a `shade` part separate them.

## Distortion within the limits

Two limits, both printed by the preview. (1) **5 % per view** is "3D vs 2D rendition edge deviation": it is 0.0 % by construction when every part is typed once with a `Kit` call, because solid and the three views share the same loft sections. Never add a flat `blob`/`ell`/`cap` without its solid. (2) **25 % per axis** against the realistic body of the same scale (`style-envelope`); the siblings stay within about 1 %: keep the outer box on `k.data["real"][str(scale)]["box3d"]` (and `box2d`) and exaggerate inside it. The goofy means: fat hoses and rails (radius × 1.0 / 1.2 / 1.5 of the 1:50 radius at 1:100 / 200 / 500), tapered hoses (`r0` ≠ `r1`), swollen knobs, bells, wheels and handles (up to × 2 when they carry the identity), soap-bar boxes for every flat-sided part (`Board.box`: super-ellipse exponent 7, ends drawn in to 0.97; the scale rules say "no corner", this soap bar is how all used siblings obey it), bulging `egg` outlines for cases and bodies, a crooked scroll or leaning post. Ground contacts stay on y = 0: swelling moves a centre up.

## Traces of use (each one a filled round part of its own, never a stroke, never a texture)

| Trace | How | Sibling |
|---|---|---|
| Rust bloom | flat `bead`, radius normal to the face 0.003 to 0.02 m, `cherry` (on dark parts `shade`), on the bone of its part; a rusted foot is the whole hose in `cherry` | `reclaimed-steel-column.py`, `used-park-armchair.py`, `used-backrest-park-bench.py` |
| Patch, replacement | the whole replaced part in the fresh swatch (`sunflower` board, `cream` porcelain knob) | `used-backrest-park-bench.py`, `used-chest-of-drawers.py` |
| Dent | no sibling draws one; no negative forms exist, so: a `shade` flat `bead` on the face, or one row of the `egg` drawn in by hand (then check the envelope) | none |
| Peeling paint, scuff, chip | 1 to 3 `cream` (bare ground) flat beads or short tapered hoses over the paint swatch; peeling as such has no sibling, the bare-steel chips are the model | `used-park-armchair.py` (chips), `used-chest-of-drawers.py` (scratches), `reclaimed-granite-kerbs.py` (mortar chips) |
| Crack | `ink` hose | `used-park-noticeboard.py` (glass), `used-recliner-chair.py` |
| Sticker, tape, moss, graffiti | flat `bead` in a primary, `grass` bead, `cream` ropes | `used-cello.py`, `used-backrest-park-bench.py` |

A flat mark sits 1 to 5 mm proud of its face, on the face the view sees: elevation looks at the −z side, front at +x, plan from above (observed on the bench). Count per scale about 3 / 2 to 3 / 1 to 2 / 1, the last one swollen; the one trace that tells the story survives 1:500.

## The four scales

Thresholds from the scale rules, `c` = contour in metres (0.025 / 0.04 / 0.06 / 0.10; small figure 0.015 / 0.02 / 0.03 / 0.05): a coloured part ≥ 2 c in its smaller dimension, an ink mark ≥ 1 c; below that swell (≤ × 2), merge into the same-swatch neighbour, or drop. In the used siblings shapes per view equal solids (every part typed once).

| | 1:50 character | 1:100 toy | 1:200 pictogram | 1:500 confetti |
|---|---|---|---|---|
| Keeps | every part, fittings, strings, 3 traces | all parts, repeated items about two thirds, no handles and screws | main masses, one of each repeated kind swollen, 1 to 2 traces | 2 to 4 masses, every bone that moves alone, ≥ 2 swatches, 1 trace |
| Forms | `egg` with 8 to 13 sections, `box`, `rope`, `bead` | `egg` with 6 to 8 sections | 5 sections, beads, ropes | beads, ropes, one `box` or `egg` for the main body |
| Solids, used siblings (median; range) | 26; 9 to 106 | 23; 8 to 90 | 21; 7 to 89 | 18; 6 to 65 |
| Rule of thumb | 100 % | 60 to 75 % | 40 to 60 % | 25 to 50 % |

The siblings generalise too little (median 18 of 26 at 1:500): aim for the rule of thumb. Same swatch on the same part and same bone at every scale; no part at a coarse scale that 1:50 lacks.

## Library calls (metres at rest: ahead x, up y, left z; one call = solid + elevation, front and plan)

- `Board(folder_slug, scale)` (`objects_board.py`): sets the small-figure pen itself; `k.pen = …` overrides (never below 0.04 at any scale: that is 0.1 mm, the thinnest contour that prints; some older siblings go lower, do not copy them).
- `k.box(id, bone, sw, mat, x, y, z, rx, ry, rz)` soap bar by centre and half sizes.
- `k.egg(id, bone, sw, mat, along, rows, exponent=2, cz=0.0)` stack of round sections; along `"y"` rows are (up, centre ahead, radius ahead, radius left), `"x"` (ahead, centre up, radius up, radius left), `"z"` (left, centre ahead, radius ahead, radius up).
- `k.bar(id, bone, sw, mat, p, q, r, r1=None)` hose between two points; `k.bead(id, bone, sw, mat, c, r)` ball or flat disc by centre and three radii; `k.bend(id, bone, sw, mat, points)` bent hose of (x, y, z, radius); `k.wheel(id, bone, sw, mat, c, rx, ry, half)` fat disc about the lateral axis.
- In the frame of a bone (lids, leaves, flaps that swing): `k.own(id, bone, sw, mat, rows)`, `k.own_rope`, `k.own_bead`, `k.own_wheel`. `k.frame(bone)[0]` is the bone origin.
- Finish: `k.carried()` (parts painted where the default pose puts them), optional `k.near[id].update(e=…, f=…, p=…)` to paint a part nearer, `k.finish()` (paint order far to near), `k.write(decisions_2d, decisions_3d, notes, created=…)` writes that one scale and keeps the others.

```python
"""🪟 Goofy <title>: every number placed by hand (rest-pose metres: ahead, up, left)."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/<slug>"


def character(k):
    k.box("crate", "crate", "shade", "<material-id>", 0.60, 0.30, 0.0, 0.60, 0.20, 0.40)
    k.bar("strap", "crate", "sky", "<material-id>", (0.10, 0.52, 0.0), (1.10, 0.52, 0.0), 0.02)
    k.bead("rust", "crate", "cherry", "<material-id>", (0.80, 0.35, -0.403), (0.09, 0.06, 0.004))
    return text("…", "…"), text("…", "…"), text("…", "…"), text("…", "…")


def toy(k): ...
def pictogram(k): ...
def confetti(k): ...


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
```

File `K/🧰️goofy/<slug>.py`; `SLUG` is `<folder>/<slug>` with the `folder` of `K/assign.json`; it writes `S/🗂️catalog/<folder>/<slug>/🎭️styles/goofy/🔣️.json`. Run `python3 "$K/slot.py" python3 "$K/🧰️goofy/<slug>.py" [50 100 200 500]` (it fetches the bone frames itself through `repo tools exec`). Dry run without touching the catalog: prefix `STAFFAGE_STYLE_OUT=<folder>` and preview with `--rendition <file>`. The preview writes into `<out>/goofy/`, so pass `--out "$K/🗑️generated"`. The siblings use one `build` with `pick(a, b, c, d)` per scale; here each scale is its own hand-typed function, as in `T2/🧰️goofy/street-lamp.py`.

## Siblings to imitate

| Collection | Script in `T2/🧰️goofy/` | Why |
|---|---|---|
| reclaimed-components | `reclaimed-steel-stair.py` (also `reclaimed-oak-beam.py`, `reclaimed-cast-iron-column.py`) | bearers, slings on their own bones, repeated members thinned per scale, rust |
| used-household-objects | `used-chest-of-drawers.py` | moving parts on own bones, replacement part, scratches, explicit small pen |
| used-park-objects | `used-backrest-park-bench.py` | footings below ground, painted and rusted iron, fresh board, moss, graffiti |
| used-instruments | `used-trumpet.py` for brass and woodwind, `used-cello.py` for cases and strings | tube as chained hoses, bell as `egg`, case with lining and stickers |
| used-hvac-components | `used-air-water-heat-pump-monobloc.py`, `used-wall-hung-gas-boiler.py` | cream casing on pallet, fan blades on the fan bone, ports, straps |

## Validator pitfalls

- `style-swatch-unknown` / `KeyError` in `paint`: only the seven swatches. `style-material-unknown`, `style-bone-unknown`: copy ids from the report, never from a sibling.
- `style-range-invalid`, `style-volumes-mismatch`: never write the file by hand; `write` takes `validRange` from the asset and writes both halves of a scale. Run all four scales.
- `style-envelope`: re-measure per scale against that scale's realistic box; swelling at 1:500 is what breaks it (swell inwards and upwards, not outwards). Parts below ground (footings) count.
- Silhouette > 5 % or a part missing in a view: a flat shape without solid, or one id used twice in a scale (the second silently replaces the first drawing but adds a second solid). Ids are unique per scale.
- `volume-loft-sections`: two `egg` rows at the same height, or a `bar` whose two points coincide (also divides by zero).
- Colour drowned in contour: a coloured part under 2 c. Small figures (largest extent under 0.8 / 1.0 / 1.2 / 2.5 m) need the thin pen; `Board` sets it, `write` then states `outlineMm`.
- Wrong paint order in a pose: never set `z` by hand; use `carried()`, `finish()` and `near` offsets, and check one pose and one clip at 1:50.
- A part that stays behind when the asset moves: it hangs on the wrong bone. One part per bone that moves alone at every scale; type swinging parts with the `own…` calls.
- `manifest-styles-mismatch` is expected until `python3 "$K/slot.py" $BUN "$K/publish.ts" <slug>` ran. A stale frame cache is rebuilt by the library when the asset is newer; rerun the script after the realistic file changed.
- `write` stops with "no realistic body" or "draws nothing" when the asset lacks that scale: report it, do not work around it.
- Solid pokes through a flat mark (no validator sees it, 2D hides it by paint order): a `bead` or `egg` under a flat mark or lid must top out below it, else the 3D shows a ring. Compare the 3D top view with the plan drawing at every scale (found on `reclaimed-washbasin` 1:500: belly top 0.438 above bowl 0.410).
- Contour drowns the colour (no validator sees it): look at all three coloured 2D views per scale. A figure just above a small-figure limit gets the full pen and looks heavier than one scale coarser: set `k.pen` by hand so that the contour never gets relatively heavier from 1:100 to 1:200 (found on `used-gasketed-plate-exchanger` 1:100). Thin rows seen from above need fattening or a thinner pen too (found on `used-picket-playground-fence` 1:500, plan all ink).
- Merged parts that move apart in a pose (no validator sees it; `python3 K/🧰️goofy/bones.py <slug>` lists bare bones, but not a bone that merely lost its legs or back): look at the pose that spreads the asset at 1:200 and 1:500 too (`look.ts --scale 200 --pose <id>`). Every chair, stand or lid that moves alone keeps a complete small figure of its own; in the stored pose its thin parts hide inside the fat ones of the neighbour (found on `used-music-stands-and-chairs`: seats without legs, stands as bare sticks in `played`).

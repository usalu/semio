# 🎚️ Futuristic: Scale Rules

How the futuristic style (holographic hard-surface, see `T1/🧾️futuristic-modelling-report.md` "Rules every asset obeys") generalises from 1:50 to
1:100, 1:200 and 1:500. Written by `futuristic-a` (chunk `00-approval`). Binding for every futuristic modeller, 2D and 3D alike.

The style never becomes round, soft or grey at a small scale: a futuristic figure at 1:500 is still a navy chamfered glyph with one cyan light.
What shrinks is the number of plates, never the chamfer, the navy/cyan/magenta contrast or the hovering part.

## 1. What every scale keeps

1. Straight edges and 45° chamfers only; round sections are octagons. True circles only for light rings and joint lights.
2. Navy mass + luminous accent: every asset shows at least one `cyan` (or `glow`) light at every scale.
3. The signature of the kind (table in 4) survives to 1:500.
4. Ink outline on every plate (pens of the registry, section 6); no shape without swatch; palette of the registry only.
5. 2D and 3D of one scale are one figure (silhouette deviation ≤ 5 %), envelope ≤ 6 % against the realistic asset **of the same scale**.
6. Only bones that the realistic representation of that scale uses (the generalised rig of that scale animates them); a plate that spans a joint is
   bound to the proximal bone in 2D and carries `weights` in 3D.
7. `validRange` = the realistic one of that scale (50: 20–75, 100: 75–150, 200: 150–350, 500: 350–1000). A scale whose realistic representation is
   `unavailable` (domestic cat at 1:500) gets **no** styled representation and no styled volume.

8. A part is never left out because another part hides it in the default pose (rear legs behind front legs, feet under a seat, a far arm): poses
   and clips reveal it, and the envelope must hold in every pose. Only parts that are too small for the scale go.
9. At 1:500 every shape and every solid has the role `body` (the lights too): the realistic pens of 1:500 draw no `detail`, `texture` or `glazing`,
   and a light that is not drawn leaves a glyph without its signature. At 1:200 no `texture`.

## 2. Smallest features (paper millimetres → model metres)

A feature below its limit is merged into its neighbour, widened to the limit, turned into a line, or dropped, in that order of preference.

| Feature | Paper | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|---|
| Plate, smaller side | 0.6 mm | 0.03 m | 0.06 m | 0.12 m | 0.30 m |
| Plate that is the whole limb / strut (may stay thinner, it is silhouette) | 0.25 mm | 0.0125 m | 0.025 m | 0.05 m | 0.125 m |
| Chamfer leg | 0.2 mm | 0.01 m | 0.02 m | 0.04 m | 0.10 m |
| Open seam (gap between plates over the dark core) | 0.2 mm | 0.01 m | 0.02 m | 0.04 m | — (none) |
| Emissive strip, width | 0.15 mm | 0.0075 m | 0.015 m | 0.03 m | 0.075 m |
| Emissive node / hub, diameter | 0.3 mm | 0.015 m | 0.03 m | 0.06 m | 0.15 m |
| Hover gap of the free part | 0.3 mm | 0.015 m | 0.03 m | 0.06 m | 0.15 m |
| Light ring, ring width | 0.25 mm | 0.0125 m | 0.025 m | 0.05 m | 0.125 m |

A chamfer that would fall below the limit is **enlarged to the limit** when the plate is at least three limits wide, otherwise the corner stays
square (a 2-limit plate with two chamfers would become a point). An emissive strip is widened to the limit (it glows, it may be over-wide) as long as
it stays inside its plate; otherwise it becomes an unfilled swatch line (`filled: false`, role `detail`).

## 3. The four levels

| | 1:50 plate level | 1:100 panel level | 1:200 module level | 1:500 glyph level |
|---|---|---|---|---|
| Plates | every plate, sub-plates, hinge pins | one shell per body part (per bone group); sub-plates, pins, breast plates merged into it | one module per rigid group (trunk, limb, canopy, hull, shaft) | 2–10 plates per view; one mass per silhouette part |
| Navy steps | three (`hull-deep`, `hull`, `hull-lift`) | three | two: `hull-deep` (core, base, far side) and `hull` (mass); `hull-lift` only for the one raised part that carries the signature | two: `hull` mass, `hull-deep` base/core; far limbs merge with near |
| Open seams | everywhere | only between modules (shaft segments, trunk rings, wing/door) where ≥ 0.02 m; the others become one cyan seam line or go | none; at most the one gap that makes the part hover | none |
| Cyan seam / construction lines | everywhere | at most one per shell | none | none |
| Emissive strips | all | function lights (visor, spine, belt, light bar, shaft line) | the signature light + at most two more | exactly the signature light |
| Magenta | one accent per asset, plus soles/hubs | the one accent (chevron, flank line, fin, fruit); hubs and soles go | the one accent as one strip or node at the limit | only where the accent is ≥ 0.075 m after widening (car flank line, tree fruit cluster); otherwise none |
| `glow` | light sources | light sources | light sources | the light source if it is the signature (lamp emitter) |
| Hover part | hovers | hovers | hovers (gap widened to 0.06 m inside the envelope) | hovers only if it is a silhouette part of ≥ 0.30 m (lamp blade, crown shard); small ones (tail tip, companion shard, light bars) dock or go |
| Glazing + `scanline` hatch | panes hatched | panes ≥ 4 mm paper keep the hatch, smaller panes plain | plain panes, no hatch | canopy / crown as one plain `visor` or `holo` plate |
| `texture` lines | facet lines | none | none | none |
| Hands | palm, thumb, index, finger block on their bones | one gauntlet wedge on `hand` (+ thumb only where the realistic scale draws it) | one block on `hand` | merged into the forearm plate |
| Shapes per view vs 1:50 (an asset under 25 shapes per view at 1:50 is already sparse and may stay above) | 100 % | 50–65 % | 25–35 % | 8–18 % |
| Solids vs 1:50 | 100 % | 45–60 % | 20–30 % | 8–15 % |
| `penMm` overrides for small assets | figure 0.13 / 0.09, chair 0.10 / 0.08, cat 0.08 / 0.07 | figure 0.11 / 0.08, chair 0.09 / 0.07, cat 0.07 / 0.06 | figure 0.09 / 0.07, chair 0.08 / 0.06, cat 0.06 / 0.05 | figure 0.08 / 0.06, chair 0.07 / 0.05 |

`penMm` overrides (body / detail) are for assets under about 2 m; larger assets use the registry pens.

## 4. Signature per kind (what is left at 1:500)

| Kind | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|
| Human | plated exo-suit, visor helmet, chevron, soles, companion shard | shells per limb segment, visor, chest seam + chevron, shard | trunk wedge, limb plates, helmet with cyan visor band, magenta chest node, shard | dark chamfered helmet with cyan visor band over a trunk shell, arm and forearm plates, thigh, shank and boot plates; no magenta, no shard |
| Animal | trunk shells, spine light, shields, strut legs, joint lights, visor, hovering tail tip | rump, loin and one chest shell, spine light, strut legs on every leg bone, visor, one tail segment per tail bone + hovering tip | hindbody and chest shell with a spine ridge, three plates a leg, head wedge with visor band, one tail segment per tail bone + tip | (if available) trunk wedge with spine light, head wedge, legs as two plates |
| Vegetation | pylon, struts, crystal shards in two depths, loose shards, fruit gems, pad | pylon, main struts, one shard per foliage bone in two depths, 6 loose shards, 7 fruit, pad | pylon, 3–4 struts, one faceted crown plate per foliage bone, 3 loose shards, 3 fruit | pylon and one faceted crown crystal (`holo`) with a darker keel (`visor`), a cyan belt round its middle, one magenta fruit gem |
| Furniture | strut legs, slab, split shield, edge light, hovering light bars | struts, slab with edge light, shield with slot, bars | struts, slab + magenta edge, shield, one bar | leg plates, back plate, and the seat slab itself as the cyan light |
| Vehicle | wedge hull, panels, canopy, belt light, flank line, light bars, light-ring wheels with rotor and hub | hull, three panels, canopy, belt, flank line, light bars, rings with hub | hull, canopy, belt light, magenta flank strip, open rings, head-light bar | hull wedge, canopy, light rings as cyan annuli, magenta flank line |
| Object (lamp, pole, sign) | plinth, sleeve, segmented shaft on core, gusset, hovering blade, emitter, fin | plinth, sleeve, three segments with one light line, gusset, blade, emitter, fin | plinth, shaft in two segments with light line, beam, blade, emitter | plinth, one tapered shaft, beam, hovering blade over a `glow` emitter band |

## 5. 3D at every scale

- Solids are `extrude` (chamfered or octagonal profiles, `taperTo` for facets) and `box`; `revolve` only for light rings; no `ellipsoid`, no `capsule`,
  no `loft` with soft exponents.
- 1:50: plates are chamfered in two planes where the drawing shows it (tiers). 1:100: one extrude per shell, a second tier only for the head and the
  crown. 1:200 and 1:500: one extrude per module, chamfered in the plane in which its character lives (side for vehicles, animals, helmets and
  trunks of people; front for a pelvis or a back shield; plan for plinths; crown crystals keep keel, body and crown tier at every scale), plus
  `taperTo` where the other view tapers. The 2D drawing shows the other two views honestly as the rectangles they are.
- Emissive solids stand 0.2 mm paper proud of their plate (0.01 / 0.02 / 0.04 / 0.10 m) so the hull outline does not swallow them; at 1:500 the light is
  a full-width band between two plates rather than a proud strip.
- Ground contacts on y = 0 in the default pose; nothing below ground in any pose of the realistic scale.
- Material: the asset material of the part the plate replaces (the same mapping as the 1:50 rendition of that asset).

## 5a. Lessons of chunk `00-approval`

- The shape and solid percentages of section 3 are targets for assets drawn richly at 1:50. Assets whose parts are bones (a cat: 12 leg bones, 5 tail
  bones) cannot go below one plate per bone the realistic scale uses; they land at 65–85 % (1:100) and 50–65 % (1:200). Say so in the report.
- A head (helmet, wedge head) keeps chamfers of about a quarter of its width at every scale, also below the chamfer limit: a square head is no longer
  futuristic.
- Parts that lie on the ground in a pose (tail, hock, forearm) must not be thickened on the side that touches it: widen away from the ground or keep
  the true width, otherwise the body dips below y = 0 (cat 1:200: tail 30 mm, hind foot shaved at the heel).
- A light that must show in two views is either a body of revolution about its bone (gauntlet band), a band through the part standing proud on
  every side (visor, crown belt), or it is drawn in one view only and left out of the other; never two different lights pretending to be one.
- Write the crown of a plant as one table of crystals (bone, swatch, extent ahead / up / left, plan chamfer) and let drawing and model read the same
  table: three tiers of 0.38 m with `taperTo` 0.72 give 45° facets in both elevations.

## 6. Registry change needed (coordinator)

`S/🗂️catalog/🎭️styles/futuristic/🔣️.json` has pens for `"50"` only; `validateRendition` refuses 100/200/500 with `style-range-invalid` until the
registry carries them. Proposed (same ratio between roles as 1:50, thinning like the realistic pens but never below 0.05 mm):

```json
"pens": {
  "50":  { "body": 0.18, "detail": 0.13, "texture": 0.09, "glazing": 0.13, "ground": 0.18 },
  "100": { "body": 0.15, "detail": 0.11, "texture": 0.08, "glazing": 0.11, "ground": 0.15 },
  "200": { "body": 0.13, "detail": 0.09, "texture": 0.07, "glazing": 0.09, "ground": 0.13 },
  "500": { "body": 0.11, "detail": 0.08, "texture": 0.06, "glazing": 0.08, "ground": 0.11 }
}
```

`look.outline.widthMm` 0.18 stays for all scales (paper millimetres). Until the registry is changed, validate with a patched copy of the style in
memory (`T2/🧰️futuristic/🧰️check.ts` does that and says so).

## Human figures at 1:500

For a human asset, use a 0.04 mm body pen and a 0.03 mm detail or glazing pen on the 1:500 drawing. Keep an existing ground role on its ground pen. Set the 1:500 volume's `outlineMm` to 0.04, including a volume-only figure such as the kneeling gardener. The glow outline factor is 1. At 1:500 the resulting stage shell offset is 0.020 m in model units. Assign the settings on each new human rendition, including later additions to the catalog. At a printed height of 3.5 mm the body line occupies approximately 1.1% of the figure height. The 0.18 mm style-level hull continues to serve the rest of the catalog.

## 7. Tools (futuristic, all scales)

The registry carries these pens since 03:40 (see `🧾️tools-ready.md`); section 6 is done.

`T2/🧰️futuristic/🧰️board.ts`: `Drawing(folder, scale, pens, notes)` and `Model(folder, scale, materials)`; `write()` replaces only
`representations[scale]` / `volumes[scale]` of the rendition file (creates the file for a new asset) and leaves every other scale byte-identical in
content. One hand-written file per asset `T2/🧰️futuristic/<slug>.ts` exporting one function `(scales) => void`. Commands (from `T2/🧰️futuristic`):
`sh ./🧰️run.sh ./🧰️atelier.ts <slug> [scale…]` writes, `sh ./🧰️run.sh ./🧰️check.ts <category/slug> --poses` validates every scale and every pose,
`sh ./🧰️sheet.sh <slug> both 100 200 500` renders one picture of the 2D sheets (real depiction, light and dark) and the 3D contact sheets,
`sh ./🧰️run.sh ./🛰️inspect.ts <category/slug> <scale> [--frames]` prints the realistic extents per part and the rest frames.

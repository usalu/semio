# 🌿️ Modelling guide: the seasons of a plant with the kit

Kit: `T/scripts/kit/🟦️.ts` (read its docstrings, they are the reference). Worked example: `T/scripts/kit/common-ash.ts`. Your script: `T/scripts/<asset>.ts`, importing from `./kit/🟦️.ts`, run with `node`. It writes `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`; pass a path as the first argument to write a draft elsewhere (`T/🗑️generated/<you>/x.json`).

## 1. Start from the plant

```ts
const plant = readPlant("common-ash");            // wood and foliage from the thermal regions `bark` / `foliage`
plant.levels[50].wood     // axes: { id, bone, path (world), radii }
plant.levels[50].masses   // crown masses: { id, bone, centre, axes, radii }
plant.crown               // { centre, radius, base, top } of the foliage
calendar(plant)           // stage ids, titles, descriptions of 🌱️habitat: your specification
```

Everything is world rest frame (x ahead, y up, z left, metres); the kit writes bone-local. Chance comes only from `rnd("key")`. Print `plant.levels[s].wood.map(w => w.id)` once and look at the plant's 1:50 sheet before you decide anything: which wood is real limb, which is a straight helper stick into a crown mass, which masses are leaves, which blossom.

**Tissues** are the solids of the asset you switch per stage: one per leaf material (sun and shade separately, they colour differently), one for authored blossom or fruit, and one for wood you replace: `{ id: "sticks", materials: ["ash-bark-young"], ids: ["tw-"], pivot: "base" }` with `share 0` in every stage hides the straight sticks the grown twigs replace. Tissues must be disjoint and every stage lists every tissue.

## 2. Wood: `grow`, then `ends`

Space colonisation (Runions et al. 2007): points fill the union of the crown masses, the existing wood is the start, branches step towards the points near them. The bare crown gets the leafed outline by construction and every limb runs on beyond its blunt end.

```ts
const habit: Habit = { seed: "ash", spacingM: 0.62, stepM: 0.22, killM: 0.5, inertia: 0.8, light: 0.12,
  hostRadiusM: 0.12, tipRadiusM: 0.008, maxLengthM: 4.2, reachM: 1.9, coneDeg: 70, slender: 28, lateralShare: 0.6,
  tip: "upturned", tipLift: 0.16, tipShare: 0.45, lofts: 300, minLengthM: 0.4 };
const grown = grow(plant, 50, habit, { from: (w) => !w.id.startsWith("tw-") });   // Twig[], longest first
const forks = ends(plant, 50, grown, { seed: "ash", phyllotaxis: "opposite", nodes: 1, everyM: 0.3, angleDeg: 42, lengthM: 0.34, radiusM: 0.005, lift: 0.3, keep: 0.6 });
const twigs = [...grown, ...forks];
twigSolids(plant, twigs, { material: "ash-bark-young", tone: 0.42, prefix: "twig" });   // one loft a branch; an opposite pair of `ends` is one loft
```

What the numbers do (tune in this order, with the sketcher of section 6):

| Want | Turn |
|---|---|
| finer or coarser branching | `spacingM` (points), `killM` (≈ 0.8 × spacing; larger is sparser), `lofts` (budget, longest first), `minLengthM` |
| crown not filled to the outline, far masses empty | `reachM` up (but too large gives long parallel strands along the surface), `maxLengthM` up, `coneDeg` up |
| loops, strands across the crown, zigzag | `reachM` down, `inertia` up, `turnDeg` down |
| threads on stout limbs | `lateralShare` up, `slender` down (length over base diameter), `tipRadiusM` up, `hostRadiusM` (the thickest wood that sprouts: lower it and the trunk stays clean) |
| ascending / weeping / upturned ends | `light` (+ up, − down), `tip` with `tipLift`, `tipShare` |
| hollow interior (old beech, yew, hedge) | `hollow` 0.3 to 0.6 |

`ends` is where the species shows: ash and horse chestnut few, stout, opposite (`nodes: 1`, 5 to 8 mm radius); maple opposite and finer; beech, lime, elm, hornbeam `distichous` and thin; oak clustered at the tip (`alternate`, `nodes: 3`, `everyM: 0.04`); birch and willow many thin hanging ones (`lift` negative); pine and spruce `whorled`. Short shoots of cherry, apple, larch, ginkgo are places (`nodes`, section 3), not solids, unless they print.

Per scale you call `grow` again with coarser numbers, never a thinned copy: spacing, step and kill grow about with the feature (ash: 0.62 / 0.85 / 1.2 / 1.9 m), `tipRadiusM` is at least half the feature (the feature is 0.2 mm on paper: 10, 20, 40, 100 mm, so ends are 10, 20, 40, 100 mm thick or more), budget about 350 to 500 lofts at 1:50, 150 at 1:100, 70 at 1:200, 25 at 1:500. Write into `decisions` what each scale keeps.

## 3. Places and organs

```ts
const tipSites = tips(plant, twigs);                                   // shoot ends
const sides = nodes(plant, twigs, { everyM: 0.1, phyllotaxis: "opposite", angleDeg: 62, lastM: 0.3 });   // along the outer 30 cm
take(sides, 120, "chance", { least: 0.25, seed: "keys" })              // 120 of them, evenly, not deep inside; "exposure": outermost first
```

One example each (all take `plant, scale, sites, spec`; `spec` carries `material`, `tone`, `prefix`):

```ts
buds(plant, 50, tipSites, { ...black, prefix: "bud", lengthM: 0.012, widthM: 0.009 })            // pressed: 1 lays them to the twig, across: a pair
catkins(plant, 50, tipSites, { ...yellow, prefix: "catkin", lengthM: 0.06, widthM: 0.008, count: 3, hang: 1 })
blossom(plant, 50, sides, { ...pink, prefix: "flower", form: "cluster", double: true, petals: 24, flowerM: 0.05, count: 3, lengthM: 0.04, hang: 0.8 })
//   forms: single, double (1:50 flowers with petals) | cluster | panicle (tiers) | umbel | raceme | mass (one ellipsoid, 1:100 and coarser)
fruit(plant, 50, sides, { ...brown, prefix: "keys", form: "keys", sizeM: 0.036, widthM: 0.0085, count: 9, stalkM: 0.03, hang: 0.92 })
//   forms: drupe, pome, berry | nut (+husk) | samara | keys | cone (ridges) | pod | capsule | berries (tiers) | head | mass
leaves(plant, 50, tipSites, { ...young, prefix: "tuft", blade: outline({ kind: "pinnate", lengthM: 0.24, widthM: 0.13, leaflets: 9 }), count: 4, stepDeg: 90, spreadDeg: 52 })
//   outline kinds: simple (pointed), lobed (lobes, depth), pinnate (leaflets), palmate (lobes, depth); needles: { lengthM, widthM } for a tuft
litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 7.4, rings: 44, leafM: 0.085, widthM: 0.03 })   // carpet: true at 1:200, 1:500
snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown], masses: evergreenMasses, depthM: 0.05 })
```

Herbs, grasses, vines: `culms` (dead stalks, a share snapped), `stubs` (cut back), `shoots` (emerging spears), `rosette` (blades about a centre), `vine` (a twining stem through world points, returned as a `Twig`, so `nodes`, `buds`, `fruit`, `twigSolids` work on it). They take a `Clump` (`bone`, `centre`, `radiusM`, `count`, `heightM`, `thicknessM`); take centre and radius from `plant.levels[s].masses`.

Rules of thumb: organs under the feature of a scale are raised to it (buds up to 1.6 times, else left out: return `[]` is a decision, write it down). At 1:50 flowers and fruit are single things; at 1:100 a cluster is one `mass`; at 1:200 fewer, larger masses; at 1:500 mostly nothing: the colour of the tissue carries it. `repeat` makes a whole cluster one solid (petals of a flower, keys of a bunch, a ring of fallen leaves): prefer forms that do.

## 4. The file

```ts
const parts = [ part("twigs", { en, de }, "base", massKg, { 50: […], 100: […], 200: […], 500: […] }, decisions, "limb-bark"), … ];
stage(plant, "dormant", { "sun-leaves": look(0), sticks: look(0) }, { twigs: look(1), keys: look([0.45, 0.3]) }, notes)
look(share, size, material)        // each a number or [begin, end]; material a slug or [from, to]
tint("ash-bud", { en, de }, "#26221f")        // seasonal material with a daylight colour
writeSeason(plant, season); census(plant, season, 50)   // file and solids per stage
```

`Season` needs: `poses` (season-free titles of the poses that make sense all year, the default pose among them), `materials`, `colours` (a daylight colour for every material of the asset), `tissues`, `parts`, `stages` (exactly the calendar stages; `stage()` takes the title from the calendar and refuses a wrong id), `weather`, `swatches` (every seasonal and asset material to a swatch of each of the five style palettes in `S/🗂️catalog/🎭️styles/<style>/🔣️.json`). The end of a stage equals the begin of the next: write the courses so. A share drops solids by hash, evenly; `size` scales about `pivot` (`base` for what grows from a twig, `centre` for masses).

## 5. Checks and commands

```sh
node T/scripts/<asset>.ts T/🗑️generated/<you>/x.json                      # census per stage and scale, file size (limit 3 MB)
T/scripts/kit/sketch.sh <asset> <json> 50 <name> twigs,buds all           # 1 s: wood and round organs only → T/🗑️generated/kit/<name>.png
T/scripts/kit/sheet.sh <asset> <json|-> 50 elevation dormant,leaf-out <name> --width 2000   # the real sheet → T/🗑️generated/kit/<name>/ ; "-" = the catalog file
cd R; "$T/render.sh" check --asset <id> --season <json> --static --attach   # file rules and what hangs in the air; without --static every stage through the pipeline
```

Shape the wood with the sketcher (elevation, front, plan), only then render sheets, and only through `T/render.sh` (`sheet.sh` uses it; `brief.md`, Rendering and checking): never start node or bun on the preview or the check yourself. Your generator and the sketcher run directly. Copy `sketch.sh` / `sheet.sh` for another output folder. The check wants the largest and the middle extent of every solid at or above the feature (10, 20, 40, 100 mm) unless it is `slender` or `sheet`; the kit raises organs to it. `node T/scripts/kit/vectors.ts x.json && ~/Library/Caches/semio/staffage-oracles/geometry/bin/python T/scripts/kit/check.py x.json` checks the kit's own geometry against scipy.

## 6. Traps

- A lobe or stick of the asset that your parts replace must be hidden by a tissue, or the old stick shows through the new crown.
- `orders`, `pipe`, `lengthRatio` and the first `grow(plant, scale, habit, pick)` are gone: the kit changed to space colonisation. Re-read the `Habit` docstring.
- More than about 700 solids in a stage at 1:50 takes minutes to draw and the site must stay fast: watch `census`, lower `lofts`, use `take`, and remember the asset's own solids count.
- Threads on thick limbs, sticks without taper, blunt ends, tufts with empty space between, strands along the crown surface are the five ways a grown crown fails. Look for each in the sketch.
- Thin things pass only as declared sheets (the kit sets `sheet`) or slender axes; an axis declared `slender` is drawn as a pale outline, so the kit declares it only under 10 mm: keep `tipRadiusM` at half the feature or more and twigs are drawn solid.
- Every part solid must touch the plant or an attached part: an organ sits on a `Site`, its base sunk in the twig. Do not place organs at free points.
- Stage ids and titles belong to the habitat calendar. Never invent one; report a missing stage.
- Solid ids must be unique per scale across the asset and all parts: `writeSeason` refuses duplicates; give every call its own `prefix`.
- Colours: pale and broken, from descriptions of the species (ash bark is pale warm grey, its buds matt black); never pure.
- The static rule "touch neither the plant nor an attached part" tests each part alone against the asset, so organs on your twigs part and litter on the ground are listed there (reported to engine-season); `--attach`, which tests each stage as a whole, is the one that counts. A fruit or flower `stalkM` without a `stalk` dress is ignored so that nothing hangs free.

## 7. Done means

1. Validator clean (`--static`, then the full run for at least the stages you changed last).
2. Census: every stage at 1:50 under about 700 solids, file under 3 MB.
3. You have LOOKED at: all stages at 1:50 in elevation, front, plan, axonometric; all stages at 1:100, 1:200, 1:500 in elevation and plan; snow on the bare stage and on one leafed stage; one stage in one style.
4. For each picture: an arborist names species and month; twigs leave wood without a jump in thickness; blossom and fruit sit where the species carries them; the bare crown has the outline of the leafed one; nothing floats, nothing is uniform or mechanical.
5. `decisions` of every part say what each scale keeps; sources of the botanical facts are in your report with URL.

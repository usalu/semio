/** 🌳️ The seasons of the European beech (Fagus sylvatica): `node european-beech.ts [out.json]` writes `🗂️catalog/🌳️vegetation/european-beech/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m01.md`: smooth silver-grey limbs that run out into long, slender, sweeping shoots, the lower ones sagging with lifted ends, the upper ones steeply ascending; flat herringbone sprays of thin side shoots; long spindle-shaped copper-brown buds; tan dead leaves kept on the low branches; leaves flushing from the low crown upwards and colouring from the top and outside inwards.
 *
 * The long shoots grow from the limbs of the asset into its leaf clouds, the flat sprays stand on them in two ranks.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — centre lines of the polyhedron limbs, swatches
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { writeSeason, along, blossom, buds, catkins, census, fruit, grow, litter, look, mul, nodes, part, readPlant, rnd, SCALES, outward, turn, add, snow, square, stage, sub, take, tint, tips, twigSolids, unit, UP, type Habit, type Scale, type Site, type Twig, type Wood } from "../kit/🟦️.ts";
import { carriers, drifts, looks, rooted } from "../f01/lib.ts";
import { strewn } from "../r4/crown.ts";
import { blade } from "../r8/leaf.ts";
import { keepSwatches, meshes, woodOf } from "../r8/asset.ts";
import { BEECH } from "../r9a/palm.ts";
import { summer, tissuesOf, unfold, walked } from "../r9a/year.ts";
import { kept, swatchesFor, tubed } from "./lib.ts";

const plant = tubed(readPlant("european-beech"));
const limbsOf = (s: Scale): Wood[] => [...plant.levels[s].wood];
const long: Habit = { seed: "beech-shoot", spacingM: 0.9, stepM: 0.26, killM: 0.62, inertia: 0.76, light: 0.05, hostRadiusM: 0.14, tipRadiusM: 0.005, maxLengthM: 4.6, reachM: 2.3, coneDeg: 58, turnDeg: 15, forkDeg: 40, slender: 46, lateralShare: 0.6, tip: "upturned", tipLift: 0.07, tipShare: 0.3, lofts: 230, minLengthM: 0.7 };
const longs: Record<Scale, Habit> = { 50: long, 100: { ...long, spacingM: 1.1, stepM: 0.32, killM: 0.8, tipRadiusM: 0.01, lofts: 130 }, 200: { ...long, spacingM: 1.6, stepM: 0.45, killM: 1.2, tipRadiusM: 0.02, slender: 30, lofts: 80, minLengthM: 1 }, 500: { ...long, spacingM: 2.4, stepM: 0.7, killM: 2, reachM: 4, maxLengthM: 6, tipRadiusM: 0.05, slender: 16, lofts: 34, minLengthM: 1.6, hostRadiusM: 0.3 } };
const own = woodOf("european-beech");
const shoots = Object.fromEntries(SCALES.map((s) => { const wood = own[s]; if (wood !== undefined) return [s, wood]; const sprung = kept(`beech-shoots-${s}`, [longs[s], limbsOf(s).map((w) => [w.path[0], w.path.at(-1)])], () => grow(plant, s, longs[s])); return [s, rooted(plant, s, [...sprung, ...(s > 100 ? [] : carriers(plant, s, [...limbsOf(s), ...sprung], { seed: "beech-carrier", deeper: 0.36, tipRadiusM: longs[s].tipRadiusM! }))])]; })) as unknown as Record<Scale, Twig[]>;
const twigs = shoots;

const wood = { material: "beech-bark-young", tone: 0.5 };
const copper = { material: "beech-bud", tone: 0.34 };
const tan = { material: "beech-leaf-kept", tone: 0.6 };
const fresh = { material: "beech-leaf-unfolding", tone: 0.8 };
const tassel = { material: "beech-tassel", tone: 0.74 };
const husk = { material: "beech-cupule", tone: 0.4 };
const fallen = { material: "beech-litter", tone: 0.5 };
const white = { material: "beech-snow", tone: 0.96 };

const low = (sites: readonly Site[], belowM: number): Site[] => sites.filter((s) => s.p[1] < belowM);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "distichous", angleDeg: 48, lastM, from: 0.25, to: 0.95 });
const onShoots = (s: Scale, everyM: number, lastM: number) => nodes(plant, shoots[s], { everyM, phyllotaxis: "distichous", angleDeg: 48, lastM, from: 0.3, to: 0.97 });
const mass = (s: Scale, sites: readonly Site[], dress: { material: string; tone: number }, prefix: string, sizeM: number, hang = 0.2) => blossom(plant, s, sites, { ...dress, prefix, form: "mass", flowerM: sizeM * 0.7, lengthM: sizeM, widthM: sizeM * 0.7, hang });

/** 🍂️ Two dry leaves hanging from a shoot, one solid each: both on the last 5 cm of the shoot itself, where the coarse body the attachment rule tests still follows its bow; the stalk end runs through the shoot, so that the leaf holds on it. */
const dry = (s: 50 | 100, count: number, size: number) => meshes(plant, { ...tan, prefix: "kept" }, take(low(tips(plant, shoots[s]), 8.6), count, "chance", { seed: "kept" }).flatMap((site) => [0, 1].map((k) => { const shoot = shoots[s].find((t) => `${t.key}/tip` === site.key)!; const run = shoot.path.slice(1).reduce((sum, q, i) => sum + Math.hypot(...sub(q, shoot.path[i]!)), 0); const foot = along(shoot.path, shoot.radii, run - 0.015 - 0.035 * k).p; const way = unit(add(add(mul(site.axis, 0.5), mul(UP, -0.7)), mul(turn(square(site.axis, UP), site.axis, 6.28 * rnd(`${site.key}/${k}`)), 0.7))); return { bone: site.bone, mesh: blade(sub(foot, mul(way, 0.035)), way, outward(plant, site.p), size * (0.8 + 0.4 * rnd(`${site.key}/${k}/s`)), BEECH.outline, 0.03, 0.3, BEECH.core) }; })));

const parts = [
  part("shoots", { en: "Long sweeping shoots that carry the leaf clusters", de: "Lange, geschwungene Triebe, die die Laubbüschel tragen" }, "base", 620, {
    50: twigSolids(plant, shoots[50], { ...wood, prefix: "shoot" }),
    100: twigSolids(plant, shoots[100], { ...wood, prefix: "shoot" }),
    200: twigSolids(plant, shoots[200], { ...wood, prefix: "shoot" }),
    500: twigSolids(plant, shoots[500], { ...wood, prefix: "shoot" }),
  }, { en: "1:50 and 1:100: long, slender main shoots that sweep out of the limbs, and from them side shoots by turns left and right in one lying plane, the layers of the beech; ends of 21 to 24 mm and 30 to 34 mm; 1:200 and 1:500: long shoots grown into every leaf cloud, ends of 40 and 100 mm.", de: "1:50 und 1:100: lange, schlanke Haupttriebe, die aus den Ästen schwingen, und daran Seitentriebe abwechselnd links und rechts in einer liegenden Ebene, die Lagen der Buche; Enden von 21 bis 24 mm und 30 bis 34 mm; 1:200 und 1:500: lange Triebe in jede Laubwolke gewachsen, Enden von 40 und 100 mm." }, "limb-bark"),
  part("buds", { en: "Long, spindle-shaped, copper-brown buds", de: "Lange, spindelförmige, kupferbraune Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(tips(plant, twigs[50]), 240, "chance", { least: 0.1, seed: "bud" }), { ...copper, prefix: "bud", lengthM: 0.2, widthM: 0.045, pressed: 0.15 }),
    100: buds(plant, 100, take(tips(plant, twigs[100]), 130, "chance", { least: 0.1, seed: "bud" }), { ...copper, prefix: "bud", lengthM: 0.28, widthM: 0.065, pressed: 0.15 }),
  }, { en: "The mark of the bare beech, therefore drawn at ten times its size. 1:50: the end bud of 240 shoots as a slender spindle of 20 by 4.5 cm (true 20 by 3 mm); 1:100: 130 of 28 by 6.5 cm; coarser scales: below the printable feature.", de: "Das Kennzeichen der kahlen Buche, darum zehnmal so groß gezeichnet. 1:50: die Endknospe von 240 Trieben als schlanke Spindel von 20 auf 4,5 cm (wahr 20 auf 3 mm); 1:100: 130 von 28 auf 6,5 cm; gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("kept-leaves", { en: "Dry tan leaves kept on the low branches", de: "Trockenes, lohfarbenes Laub, das an den unteren Ästen bleibt" }, "base", 4, {
    50: dry(50, 46, 0.6),
    100: dry(100, 34, 0.72),
    200: mass(200, take(low(tips(plant, shoots[200]), 7), 34, "chance", { seed: "kept" }), tan, "kept", 0.34),
    500: mass(500, take(low(tips(plant, shoots[500]), 7), 12, "chance", { seed: "kept" }), tan, "kept", 0.6),
  }, { en: "1:50: two hanging, curled leaves drawn 60 cm at 46 shoot ends below 8.6 m; 1:100: two leaves drawn 72 cm at 34 ends; 1:200: 34 loose masses of 34 cm at low shoot ends; 1:500: 12 masses of 60 cm, the tan veil of the skirt.", de: "1:50: zwei hängende, eingerollte Blätter, 60 cm gezeichnet, an 46 Triebenden unter 8,6 m; 1:100: zwei Blätter, 72 cm gezeichnet, an 34 Enden; 1:200: 34 lockere Massen von 34 cm an tiefen Triebenden; 1:500: 12 Massen von 60 cm, der lohfarbene Schleier der Schleppe." }, "leaf-sun"),
  part("leaf-tufts", { en: "Soft pleated young leaves at the shoot ends", de: "Weiche, gefaltete junge Blätter an den Triebenden" }, "base", 12, {
    200: mass(200, take(onShoots(200, 0.6, 2.6), 200, "chance", { seed: "tuft" }), fresh, "tuft", 0.6, 0.3),
    500: mass(500, take(onShoots(500, 0.9, 3), 160, "chance", { seed: "tuft" }), fresh, "tuft", 1, 0.3),
  }, { en: "1:50 and 1:100: none, the leaf sprays of the plant itself unfold small and grow; 1:200: 200 masses of 60 cm along the long shoots; 1:500: 160 masses of 1 m, the pale veil over the bare wood.", de: "1:50 und 1:100: keine, die Blattfächer der Pflanze selbst entfalten sich klein und wachsen; 1:200: 200 Massen von 60 cm entlang der Langtriebe; 1:500: 160 Massen von 1 m, der helle Schleier über dem kahlen Holz." }, "leaf-sun"),
  part("tassels", { en: "Long-stalked yellowish tassels of male flowers", de: "Lang gestielte, gelbliche Büschel männlicher Blüten" }, "base", 2, {
    50: catkins(plant, 50, take(onShoots(50, 0.3, 1.2), 150, "chance", { least: 0.2, seed: "tassel" }), { ...tassel, prefix: "tassel", lengthM: 0.34, widthM: 0.075, count: 3, hang: 0.95, fanDeg: 28 }),
    100: mass(100, take(onShoots(100, 0.4, 1.2), 70, "chance", { least: 0.2, seed: "tassel" }), tassel, "tassel", 0.36, 1),
  }, { en: "1:50: three hanging tassels drawn 34 by 7.5 cm (true 5 cm with the stalk) at 150 nodes of the young shoots; 1:100: 70 hanging masses of 36 cm; 1:200 and 1:500: inconspicuous, below the printable feature.", de: "1:50: drei hängende Büschel, 34 auf 7,5 cm gezeichnet (wahr 5 cm mit Stiel), an 150 Knoten der jungen Triebe; 1:100: 70 hängende Massen von 36 cm; 1:200 und 1:500: unscheinbar, unter der druckbaren Größe." }, "leaf-sun"),
  part("cupules", { en: "Bristly cupules with the beechnuts", de: "Borstige Fruchtbecher mit den Bucheckern" }, "base", 9, {
    50: fruit(plant, 50, take(onShoots(50, 0.3, 1.4), 170, "chance", { least: 0.2, seed: "cupule" }), { ...husk, prefix: "cupule", form: "mass", sizeM: 0.2, widthM: 0.17, stalkM: 0, hang: 0.1 }),
    100: fruit(plant, 100, take(onShoots(100, 0.4, 1.4), 70, "chance", { least: 0.2, seed: "cupule" }), { ...husk, prefix: "cupule", form: "mass", sizeM: 0.26, widthM: 0.22, stalkM: 0, hang: 0.1 }),
  }, { en: "1:50: 170 upright cupules on the outer long shoots, drawn 20 by 17 cm (true 20 to 25 mm) so that they show between the leaves, one solid each; 1:100: 70, drawn 26 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: 170 aufrechte Fruchtbecher an den äußeren Langtrieben, 20 auf 17 cm gezeichnet (wahr 20 bis 25 mm), damit sie zwischen den Blättern sichtbar sind, je ein Körper; 1:100: 70, 26 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("litter", { en: "Carpet of fallen copper leaves", de: "Teppich aus kupferfarbenem Falllaub" }, "centre", 60, {
    50: [...strewn(plant, 50, { ...fallen, prefix: "litter", radiusM: 8.6, patches: 80, leaves: 14, leafM: 0.08, widthM: 0.05, spreadM: 1.6 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 10, count: 88, sizeM: 0.42, heightM: 0.07 })],
    100: [...strewn(plant, 100, { ...fallen, prefix: "litter", radiusM: 8.6, patches: 50, leaves: 9, leafM: 0.12, widthM: 0.075, spreadM: 1.6 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 10, count: 60, sizeM: 0.42, heightM: 0.07 })],
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 9.6, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 10, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 80 strewn handfuls of 14 leaves of 8 by 5 cm out to the drip line and 88 small drifts about 40 cm across and 7 cm high, the thick carpet as the elevations see it; 1:100: 50 handfuls of nine, the leaves drawn 12 cm, and 60 drifts; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 80 verstreute Handvoll von je 14 Blättern von 8 auf 5 cm bis zur Kronentraufe und 88 kleine, etwa 40 cm breite, 7 cm hohe Laubwehen, der dicke Teppich, wie ihn die Ansichten sehen; 1:100: 50 Handvoll von je neun, die Blätter 12 cm gezeichnet, und 60 Laubwehen; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 420, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbsOf(50), ...shoots[50]], depthM: 0.05, minRadiusM: 0.02 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbsOf(100), ...shoots[100]], depthM: 0.06, minRadiusM: 0.022 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: limbsOf(200), depthM: 0.08, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbsOf(500), depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and long shoot from 4 cm thick that rises less than 50 degrees; 1:100: the same at 6 cm; 1:200: on limbs from 6 cm; 1:500: on limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Langtrieb ab 4 cm Dicke, der flacher als 50 Grad steigt; 1:100: dasselbe mit 6 cm; 1:200: auf Ästen ab 6 cm; 1:500: auf Ästen ab 12 cm." }),
];

const leafy = tissuesOf(plant, "beech-leaf-sun", "beech-leaf-shade");
const bare = looks(leafy, () => look(0));
type Zone = "leaves-rim" | "leaves-outer" | "leaves-middle" | "leaves-inner" | "leaves-shade";
const z = (id: string): Zone => ({ "leaves-1": "leaves-rim", "leaves-2": "leaves-outer", "leaves-3": "leaves-middle" } as Record<string, Zone>)[id] ?? (id === "leaves-shade" ? "leaves-shade" : "leaves-inner");
const GREENS = ["beech-leaf-light", "beech-leaf-sun", "beech-leaf-mid", "beech-leaf-sun", "beech-leaf-light"] as const;
const L = "beech-leaf-late", T = "beech-leaf-turning", Y = "beech-leaf-yellow", O = "beech-leaf-orange", C = "beech-leaf-copper", R = "beech-leaf-russet";
/** 🍁️ The colours of the year, stop by stop: green, dull green, yellow-green, golden yellow, orange, copper, russet; every group of clouds walks them, one behind the other. */
const PATH = ["beech-leaf-sun", L, T, Y, O, C, R];

const season: Season = {
  asset: "european-beech",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots grown with the season kit from the limbs of the asset into its leaf clouds, sprays set on them in two ranks; organs and colours tuned by eye against descriptions of Fagus sylvatica through the year (sources in the ticket report of modeller m01).", de: "Triebe mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubwolken gewachsen, Fächer zweizeilig daran gesetzt; Organe und Farben nach Augenmaß an Beschreibungen von Fagus sylvatica im Jahreslauf abgestimmt (Quellen im Ticketbericht von Modellierer m01)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, gale: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("beech-twig-swell", { en: "Shoots under the red-brown haze of swelling buds", de: "Triebe im rotbraunen Schimmer schwellender Knospen" }, "#8a6a55"),
    tint("beech-bud", { en: "Copper-brown bud scales", de: "Kupferbraune Knospenschuppen" }, "#7c4f31"),
    tint("beech-bud-open", { en: "Loosened pale brown bud scales", de: "Gelockerte, hellbraune Knospenschuppen" }, "#a3774c"),
    tint("beech-leaf-unfolding", { en: "Unfolding silky pale green leaves", de: "Sich entfaltende, seidig hellgrüne Blätter" }, "#b7cf78"),
    tint("beech-leaf-may", { en: "Fresh light green May leaves", de: "Frisches, hellgrünes Mailaub" }, "#8fbb52"),
    tint("beech-leaf-late", { en: "Dull late-summer leaves", de: "Stumpfes Spätsommerlaub" }, "#4f6b31"),
    tint("beech-leaf-light", { en: "Summer leaves turned to the light", de: "Dem Licht zugewandtes Sommerlaub" }, "#5a8a3f"),
    tint("beech-leaf-mid", { en: "Summer leaves half in the shade", de: "Sommerlaub im Halbschatten" }, "#4a7a36"),
    tint("beech-leaf-turning", { en: "Leaves turning yellow-green", de: "Gelbgrün umfärbendes Laub" }, "#a3b041"),
    tint("beech-leaf-yellow", { en: "Golden yellow autumn leaves", de: "Goldgelbes Herbstlaub" }, "#d3ac36"),
    tint("beech-leaf-orange", { en: "Orange autumn leaves", de: "Oranges Herbstlaub" }, "#c27f32"),
    tint("beech-leaf-copper", { en: "Glowing copper-brown autumn leaves", de: "Leuchtend kupferbraunes Herbstlaub" }, "#a55f2c"),
    tint("beech-leaf-russet", { en: "Russet leaves about to fall", de: "Rostbraunes Laub kurz vor dem Fall" }, "#8e4f29"),
    tint("beech-leaf-kept", { en: "Dry tan leaves kept over winter", de: "Trockenes, lohfarbenes Winterlaub" }, "#b58a58"),
    tint("beech-leaf-dry", { en: "Leaves scorched by drought", de: "Von Trockenheit versengtes Laub" }, "#9b8648"),
    tint("beech-leaf-frost", { en: "Young leaves browned by late frost", de: "Vom Spätfrost gebräuntes junges Laub" }, "#7a6238"),
    tint("beech-tassel", { en: "Yellowish male flower tassels", de: "Gelbliche männliche Blütenbüschel" }, "#c9be76"),
    tint("beech-tassel-spent", { en: "Spent brownish tassels", de: "Verblühte, bräunliche Büschel" }, "#9c8552"),
    tint("beech-cupule-green", { en: "Green bristly cupules", de: "Grüne, borstige Fruchtbecher" }, "#7f9a52"),
    tint("beech-cupule", { en: "Brown woody cupules", de: "Braune, holzige Fruchtbecher" }, "#6d4b31"),
    tint("beech-litter", { en: "Fallen copper-brown leaves", de: "Kupferbraunes Falllaub" }, "#9b5f34"),
    tint("beech-litter-old", { en: "Bleached leaf litter of last year", de: "Ausgebleichte Laubstreu des Vorjahres" }, "#a58563"),
    tint("beech-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "beech-bark": "#9c9e98", "beech-bark-young": "#8b8880", "beech-wood": "#d8c4a2", "beech-leaf-sun": "#3f6b2f", "beech-leaf-shade": "#35592d" },
  tissues: [
    ...leafy,
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { shoots: look(1), buds: look(1), "kept-leaves": look([1, 0.85]), cupules: look([0.35, 0.2], 1, "beech-cupule"), litter: look([1, 0.75], 1, ["beech-litter", "beech-litter-old"]) }, { en: "Bare: smooth grey limbs, long sweeping shoots with flat sprays and slender copper buds; tan leaves rustle on the low branches, empty cupules hang on.", de: "Kahl: glatte graue Äste, lange geschwungene Triebe mit flachen Fächern und schlanken Kupferknospen; an den unteren Ästen raschelt lohfarbenes Laub, leere Fruchtbecher bleiben hängen." }),
    stage(plant, "bud-swell", bare, { shoots: look(1, 1, ["beech-bark-young", "beech-twig-swell"]), buds: look(1, [1, 1.45], ["beech-bud", "beech-bud-open"]), "kept-leaves": look([0.85, 0.55]), cupules: look([0.2, 0.1], 1, "beech-cupule"), litter: look([0.75, 0.6], 1, "beech-litter-old") }, { en: "The buds lengthen and loosen; the fine twigs take a warm red-brown haze.", de: "Die Knospen strecken und lockern sich; das feine Geäst bekommt einen warmen rotbraunen Schimmer." }),
    stage(plant, "leaf-out", unfold(["beech-leaf-unfolding", "beech-leaf-may"], 0.2, 0.6), { shoots: look(1, 1, ["beech-twig-swell", "beech-bark-young"]), buds: look([1, 0, 0], 1.45, "beech-bud-open"), "kept-leaves": look([0.55, 0, 0]), cupules: look([0.1, 0], 1, "beech-cupule"), "leaf-tufts": look([0, 1, 1], [0.4, 0.8, 1], ["beech-leaf-unfolding", "beech-leaf-may"]), tassels: look([0, 0.8], [0.3, 0.7]), litter: look([0.6, 0.45], 1, "beech-litter-old") }, { en: "Within days: limp, silky, pale green leaves hang along every shoot like a veil, the limbs still showing through; the last dry leaves are pushed off.", de: "Binnen Tagen: schlaffe, seidige, hellgrüne Blätter hängen wie ein Schleier an jedem Trieb, das Geäst scheint noch durch; das letzte dürre Laub wird abgestoßen." }),
    stage(plant, "flowering", looks(leafy, () => look(1, [0.6, 0.8, 1], "beech-leaf-may")), { shoots: look(1), "leaf-tufts": look([1, 0.6, 0], 1, "beech-leaf-may"), tassels: look([0.8, 0.3, 0], [0.7, 1], ["beech-tassel", "beech-tassel-spent"]), litter: look([0.45, 0.3], 1, "beech-litter-old") }, { en: "The leaf clusters fill out from the inside and the crown closes in light green; yellowish tassels hang among the young leaves and soon drop.", de: "Die Laubbüschel wachsen von innen her aus und die Krone schließt sich hellgrün; gelbliche Büschel hängen zwischen dem jungen Laub und fallen bald ab." }),
    stage(plant, "full-leaf", summer("beech-leaf-may", GREENS, "beech-leaf-shade"), { shoots: look(1), cupules: look([0, 1], [0.4, 1], "beech-cupule-green"), litter: look([0.3, 0.15], 1, "beech-litter-old") }, { en: "The authored summer crown: a dense, dark, glossy dome; green bristly cupules swell on the outer shoots.", de: "Die gezeichnete Sommerkrone: eine dichte, dunkle, glänzende Kuppel; an den äußeren Trieben schwellen grüne, borstige Fruchtbecher." }),
    stage(plant, "fruit-ripe", walked(PATH, 0, 1.5, { shade: "beech-leaf-shade", greens: GREENS }), { shoots: look(1), cupules: look(1, 1, ["beech-cupule-green", "beech-cupule"]), litter: look([0.15, 0.1], 1, "beech-litter-old") }, { en: "Cupules turn brown and open; the foliage dulls.", de: "Die Fruchtbecher werden braun und öffnen sich; das Laub wird stumpf." }),
    stage(plant, "autumn-colour", walked(PATH, 2.8, 6.3, { shade: "beech-leaf-shade", greens: GREENS }), { shoots: look(1), cupules: look([1, 0.8], 1, "beech-cupule"), litter: look([0.1, 0.4], 1, ["beech-litter-old", "beech-litter"]) }, { en: "Yellow, then orange and glowing copper, from the outer crown inwards; the inner and lower leaves stay yellow-green longest.", de: "Gelb, dann orange und leuchtend kupfern, von der äußeren Krone nach innen; das innere und untere Laub bleibt am längsten gelbgrün." }),
    stage(plant, "leaf-fall", walked(PATH, 6.3, 8, { shade: "beech-leaf-shade", fall: true }), { shoots: look(1), buds: look([0, 0, 1]), "kept-leaves": look([0, 0, 1], 1, ["beech-leaf-copper", "beech-leaf-kept"]), cupules: look([0.8, 0.35], 1, "beech-cupule"), litter: look([0.4, 1], 1, "beech-litter") }, { en: "The copper leaves come down from the outside and the top and pile into a thick carpet; on the low branches the dry leaves stay.", de: "Das Kupferlaub fällt von außen und oben her und häuft sich zum dicken Teppich; an den unteren Ästen bleibt das dürre Laub." }),
  ],
  weather: {
    snow: { tissues: looks(leafy, (id) => (z(id) === "leaves-shade" ? { share: 1, size: 1 } : { share: 1, size: 1, material: "beech-snow" })), parts: ["snow"], notes: { en: "Snow ridges on limbs and long shoots; foliage, where there is any, whitens and the shade leaves stay dark.", de: "Schneegrate auf Ästen und Langtrieben; Laub, wo vorhanden, wird weiß, das Schattenlaub bleibt dunkel." } },
    drought: { tissues: looks(leafy, (id) => ({ share: { "leaves-rim": 0.55, "leaves-outer": 0.75, "leaves-middle": 0.85, "leaves-inner": 0.9, "leaves-shade": 0.9 }[z(id)], size: 0.93, ...(z(id) === "leaves-shade" ? {} : { material: "beech-leaf-dry" }) })), parts: [], notes: { en: "Beech suffers early: leaves scorch brown and fall from the top and the outside of the crown inwards.", de: "Die Buche leidet früh: das Laub verbräunt und fällt vom Wipfel und von außen nach innen." } },
    frost: { tissues: looks(leafy, (id) => ({ share: { "leaves-rim": 0.9, "leaves-outer": 0.8, "leaves-middle": 0.7, "leaves-inner": 0.6, "leaves-shade": 0.8 }[z(id)], size: 0.88, ...(z(id) === "leaves-inner" || z(id) === "leaves-middle" || z(id) === "leaves-shade" ? { material: "beech-leaf-frost" } : {}) })), parts: [], notes: { en: "A late frost browns the soft young leaves, worst on the low branches in the cold air near the ground.", de: "Spätfrost bräunt das weiche junge Laub, am stärksten an den unteren Ästen in der Kaltluft am Boden." } },
  },
  swatches: keepSwatches("european-beech", swatchesFor({ "beech-bark": "bark-pale", "beech-bark-young": "bark", "beech-wood": "wood", "beech-leaf-sun": "green", "beech-leaf-shade": "green", "beech-twig-swell": "brown", "beech-bud": "copper", "beech-bud-open": "brown", "beech-leaf-unfolding": "green-pale", "beech-leaf-may": "green-pale", "beech-leaf-late": "green", "beech-leaf-light": "green-pale", "beech-leaf-mid": "green", "beech-leaf-turning": "yellow", "beech-leaf-yellow": "yellow", "beech-leaf-orange": "orange", "beech-leaf-copper": "copper", "beech-leaf-russet": "copper", "beech-leaf-kept": "straw", "beech-leaf-dry": "straw", "beech-leaf-frost": "dark", "beech-tassel": "straw", "beech-tassel-spent": "brown", "beech-cupule-green": "green-pale", "beech-cupule": "brown", "beech-litter": "copper", "beech-litter-old": "straw", "beech-snow": "snow" }) as never),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

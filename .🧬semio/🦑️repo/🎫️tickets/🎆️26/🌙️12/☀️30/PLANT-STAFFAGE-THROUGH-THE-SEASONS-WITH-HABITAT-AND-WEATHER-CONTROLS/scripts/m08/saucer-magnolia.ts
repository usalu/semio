/** 🌸️ The seasons of the saucer magnolia (Magnolia × soulangeana): `node saucer-magnolia.ts [out.json]` writes `🗂️catalog/🌳️vegetation/saucer-magnolia/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m08.md`: a low, wide frame of smooth silver-grey stems, stout sparse shoots that sweep out and turn up at their ends, each ending in an upright flower bud in grey-green fur; goblets open on the bare wood, leaves follow, a few knobby pink cones in autumn.
 * The authored goblets stay the flowers (so that frost can brown them); a shoot is grown to the foot of every one of them.
 *
 * @see ../kit/🟦️.ts — the kit
 * Finished by eye (f02): stouter, fewer shoots and limb ends that run on to a point; the leaves come as tufts at the shoot ends and the lobes close only towards the end of the late flowering; the crown turns and thins in three groups of masses.
 *
 * @see ./lib.ts — shoots to the authored blossom
 * @see ../f02/lib.ts — limb ends, leaf coat, groups of masses
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, ends, exposure, fruit, GOLDEN, grow, leaves, litter, look, add, mul, nodes, outward, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, rnd, unit, type Site, type Twig, type Vec } from "../kit/🟦️.ts";
import { blade, bloomsOf, endSite, rooted, slender, spurs, swatchTable, woodTwigs } from "./lib.ts";
import { cloud, leaders, turning, reaching, unreached } from "../f02/lib.ts";

const plant = readPlant("saucer-magnolia");

const habit: Habit = { seed: "magnolia", spacingM: 0.56, stepM: 0.18, killM: 0.46, inertia: 0.88, light: 0.28, hostRadiusM: 0.09, tipRadiusM: 0.008, maxLengthM: 2.6, reachM: 1.5, coneDeg: 90, turnDeg: 13, slender: 16, lateralShare: 0.66, tip: "upturned", tipLift: 0.1, tipShare: 0.5, lofts: 200, minLengthM: 0.3 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.7, stepM: 0.25, killM: 0.6, tipRadiusM: 0.01, lofts: 120, minLengthM: 0.45, reachM: 1.6, maxLengthM: 2.8 },
  200: { ...habit, spacingM: 0.78, stepM: 0.34, killM: 0.7, tipRadiusM: 0.02, lofts: 60, minLengthM: 0.7, reachM: 2.2, maxLengthM: 3.4 },
  500: { ...habit, spacingM: 1.05, stepM: 0.5, killM: 0.95, tipRadiusM: 0.05, lofts: 24, minLengthM: 1, hostRadiusM: 0.2, reachM: 3.4, maxLengthM: 5, slender: 16 },
};
const led = Object.fromEntries(SCALES.map((s) => [s, leaders(plant, s, { seed: "magnolia", minRadiusM: s === 500 ? 0.06 : 0.02, slender: 14, light: 0.5, out: 0.2, tipRadiusM: habits[s].tipRadiusM, wander: 0.1 })])) as unknown as Record<Scale, Twig[]>;
const sprung = Object.fromEntries(SCALES.map((s) => [s, rooted(plant.levels[s].wood, [...led[s], ...grow(plant, s, habits[s])])])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, s > 100 ? sprung[s]! : [...sprung[s]!, ...reaching(plant, s, sprung[s]!, { seed: "magnolia", tipRadiusM: habits[s].tipRadiusM, depth: 0.45, sweep: 0.4 })]])) as unknown as Record<Scale, Twig[]>;
const [EARLY, MID, LATE] = turning(plant, "magnolia-leaf-sun", 3, "magnolia", 0.35) as [string[], string[], string[]];
const blooms = Object.fromEntries(SCALES.map((s) => [s, bloomsOf(plant, s, "magnolia-tepal")])) as unknown as Record<Scale, ReturnType<typeof bloomsOf>>;
const HEART: Record<Scale, number> = { 50: 14, 100: 9, 200: 6, 500: 3 };
const heart = (s: Scale): { key: string; p: Vec; axis: Vec }[] => Array.from({ length: HEART[s] }, (_, i) => {
  const [turnAt, t] = [i * GOLDEN + 0.7, (i + 0.5) / HEART[s]];
  const r = 0.25 + 0.95 * Math.sqrt(t);
  return { key: `heart-${i}`, p: [plant.crown.centre[0] + r * Math.cos(turnAt), 5.6 - 1.2 * t ** 1.4 - 0.25 * rnd(`heart/${i}`), plant.crown.centre[2] + r * Math.sin(turnAt)] as Vec, axis: unit([0.25 * Math.cos(turnAt), 1, 0.25 * Math.sin(turnAt)]) };
});
const reached = Object.fromEntries(SCALES.map((s) => [s, spurs(plant, [...plant.levels[s].wood, ...grown[s]], [...blooms[s].map((b) => ({ key: b.id, p: b.foot, axis: b.axis })), ...heart(s)], { seed: "spur", back: 0.5, sweep: 0.4, chain: true, maxM: 2.4, hostRadiusM: 0.09, baseRadiusM: s === 50 ? 0.014 : s === 100 ? 0.018 : s === 200 ? 0.03 : 0.06, tipRadiusM: habits[s].tipRadiusM, slender: 22 }).twigs.filter((t) => t.lengthM >= 5 * habits[s].tipRadiusM)])) as unknown as Record<Scale, Twig[]>;
const spurred = Object.fromEntries(SCALES.map((s) => [s, reached[s].filter((t) => !t.key.includes("heart-"))])) as unknown as Record<Scale, Twig[]>;
const hearted = Object.fromEntries(SCALES.map((s) => [s, reached[s].filter((t) => t.key.includes("heart-"))])) as unknown as Record<Scale, Twig[]>;
const forked = { 50: ends(plant, 50, grown[50], { seed: "magnolia", phyllotaxis: "alternate", nodes: 2, everyM: 0.17, angleDeg: 52, lengthM: 0.2, radiusM: 0.005, lift: 0.5, keep: 0.3 }), 100: ends(plant, 100, grown[100], { seed: "magnolia", phyllotaxis: "alternate", nodes: 1, everyM: 0.22, angleDeg: 52, lengthM: 0.28, radiusM: 0.01, lift: 0.5, keep: 0.5 }), 200: [], 500: [] } as Record<Scale, Twig[]>;
const limbs500 = woodTwigs(plant.levels[200].wood.filter((w) => !plant.levels[500].ids.has(w.id)));
const leaders500 = spurs(plant, plant.levels[200].wood, plant.levels[500].masses.filter((m) => !m.id.includes("core")).flatMap((m) => [0, 1, 2].map((k) => {
  const out = outward(plant, m.centre);
  const side = [-out[2], 0, out[0]] as Vec;
  const d = unit(add(add(mul(out, [0.75, 0.2, 0.35][k]!), mul(side, [0, 0.55, -0.6][k]!)), [0, [0.25, 0.8, 0.5][k]!, 0]));
  return { key: `${m.id}-${k}`, p: add(m.centre, [d[0] * m.radii[0] * 0.8, d[1] * m.radii[1] * 0.8, d[2] * m.radii[2] * 0.8]), axis: unit(add(d, [0, 0.8, 0])) };
})), { seed: "leader", back: 0.45, turn: 0.5, chain: true, maxM: 4, hostRadiusM: 0.09, baseRadiusM: 0.022, tipRadiusM: 0.008, slender: 26 }).twigs;
const twigs = { ...Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...reached[s], ...forked[s]]])), 500: [...limbs500, ...leaders500] } as unknown as Record<Scale, Twig[]>;
const bloomSites = (s: Scale): Site[] => spurred[s].map((t) => endSite(plant, t, (p) => exposure(plant, p)));
const freeTips = (s: Scale): Site[] => tips(plant, [...grown[s], ...hearted[s], ...forked[s]]);
const sides = (s: Scale, everyM: number): Site[] => nodes(plant, [...grown[s], ...reached[s]], { everyM, phyllotaxis: "alternate", angleDeg: 70, lastM: 0.45, from: 0.3, to: 0.9 });

const wood = { material: "magnolia-bark-young", tone: 0.5, prefix: "twig" };
const fur = { material: "magnolia-bud", tone: 0.62 };
const pink = { material: "magnolia-tepal-bud", tone: 0.55 };
const pale = { material: "magnolia-tepal", tone: 0.85 };
const deep = { material: "magnolia-tepal-bud", tone: 0.55 };
const GOBLETS: Record<Scale, readonly [number, number]> = { 50: [110, 130], 100: [60, 70], 200: [35, 35], 500: [0, 0] };
const upright = (sites: readonly Site[]): Site[] => sites.map((site) => ({ ...site, out: unit(add(mul(site.out, 0.45), [0, 1, 0])), axis: site.axis }));
const flowering = (s: Scale): Site[] => [...take(freeTips(s), GOBLETS[s][0], "chance", { seed: "goblet" }), ...upright(take(nodes(plant, [...grown[s], ...reached[s]], { everyM: s === 50 ? 0.22 : s === 100 ? 0.32 : 0.5, phyllotaxis: "alternate", angleDeg: 62, from: 0.2, to: 0.9 }), GOBLETS[s][1], "chance", { seed: "goblet-side" }))];
const young = { material: "magnolia-leaf-young", tone: 0.7 };
const cone = { material: "magnolia-fruit", tone: 0.5 };
const shed = { material: "magnolia-tepal-fallen", tone: 0.88 };
const fallen = { material: "magnolia-litter", tone: 0.5 };
const white = { material: "magnolia-snow", tone: 0.96 };

const leaf = blade({ lengthM: 0.13, widthM: 0.07, widest: 0.62, stalk: 0.1 });
const leafCoarse = blade({ lengthM: 0.16, widthM: 0.09, widest: 0.62, stalk: 0.08 });

const parts = [
  part("twigs", { en: "Stout shoots, swept out and turned up at the ends", de: "Kräftige, ausladende Triebe mit aufgebogenen Enden" }, "base", 38, {
    50: twigSolids(plant, twigs[50], wood),
    100: twigSolids(plant, twigs[100], wood),
    200: twigSolids(plant, twigs[200], wood),
    500: slender(twigSolids(plant, twigs[500], wood)),
  }, { en: "1:50: branches of 12 mm at the ends through every leaf mass, one shoot to the foot of each of the 72 goblets and short alternate spurs; 1:100: the same at 20 mm, wider apart, to 44 goblets; 1:200: leaders at 40 mm and shoots to 20 goblets; 1:500: the upper stems and limbs, which the plant leaves out at this scale, and three leaders into each crown mass at their true 2 to 16 cm, as slender outlines that close the outline of the bare crown.", de: "1:50: Zweige mit 12 mm an den Enden durch jede Laubmasse, je ein Trieb zum Fuß der 72 Kelche und kurze wechselständige Kurztriebe; 1:100: dasselbe mit 20 mm in weiterem Abstand, zu 44 Kelchen; 1:200: Leittriebe mit 40 mm und Triebe zu 20 Kelchen; 1:500: die oberen Stämme und Äste, die die Pflanze in diesem Maßstab auslässt, und je drei Leittriebe in jede Kronenmasse in wahren 2 bis 16 cm, als schlanke Umrisse, die den Umriss der kahlen Krone schließen." }, "limb-bark"),
  part("buds", { en: "Upright flower buds in grey-green fur", de: "Aufrechte Blütenknospen im graugrünen Pelz" }, "base", 0.5, {
    50: buds(plant, 50, [...bloomSites(50), ...take(freeTips(50), 70, "exposure")], { ...fur, prefix: "bud", lengthM: 0.027, widthM: 0.012 }),
    100: buds(plant, 100, [...bloomSites(100), ...take(freeTips(100), 40, "exposure")], { ...fur, prefix: "bud", lengthM: 0.036, widthM: 0.0212 }),
  }, { en: "1:50: a bud of 27 by 12 mm at the end of every flowering shoot and of the 70 most exposed other shoots; 1:100: buds drawn 36 by 21 mm on 84 shoot ends; 1:200 and 1:500: below the printable feature.", de: "1:50: eine Knospe von 27 auf 12 mm am Ende jedes Blütentriebs und der 70 freiesten übrigen Triebe; 1:100: Knospen, 36 auf 21 mm gezeichnet, an 84 Triebenden; 1:200 und 1:500: unter der druckbaren Größe." }),
  part("opening", { en: "Tepals pushing purple-pink out of the split bud", de: "Purpurrosa Blütenblätter, die aus der geplatzten Knospe drängen" }, "base", 1.5, {
    50: fruit(plant, 50, bloomSites(50), { ...pink, prefix: "opening", form: "cone", sizeM: 0.075, widthM: 0.034, hang: 0, ridges: 0 }),
    100: fruit(plant, 100, bloomSites(100), { ...pink, prefix: "opening", form: "cone", sizeM: 0.085, widthM: 0.04, hang: 0, ridges: 0 }),
    200: fruit(plant, 200, bloomSites(200), { ...pink, prefix: "opening", form: "cone", sizeM: 0.11, widthM: 0.06, hang: 0, ridges: 0 }),
  }, { en: "1:50: a pointed bud of 75 by 34 mm on the foot of every goblet; 1:100: 85 by 40 mm; 1:200: 11 by 6 cm on the 20 goblet shoots; 1:500: carried by the flowers part.", de: "1:50: eine spitze Knospe von 75 auf 34 mm auf dem Fuß jedes Kelchs; 1:100: 85 auf 40 mm; 1:200: 11 auf 6 cm an den 20 Kelchtrieben; 1:500: vom Teil Blüten getragen." }, "flower"),
  part("flowers", { en: "Goblet flowers as one mark each", de: "Kelchblüten als je ein Zeichen" }, "base", 4, {
    500: blossom(plant, 500, tips(plant, leaders500), { ...pale, prefix: "flower", form: "mass", flowerM: 0.14, lengthM: 0.17, widthM: 0.13, hang: 0 }),
  }, { en: "1:50, 1:100 and 1:200: empty, the authored goblets of the plant are the flowers; 1:500, where the plant has none: one upright mass of 17 by 13 cm on each of the 24 leaders.", de: "1:50, 1:100 und 1:200: leer, die gezeichneten Kelche der Pflanze sind die Blüten; 1:500, wo die Pflanze keine hat: je eine aufrechte Masse von 17 auf 13 cm auf den 24 Leittrieben." }, "flower"),
  part("goblets", { en: "Goblet flowers all over the crown", de: "Kelchblüten über die ganze Krone" }, "base", 12, {
    50: [...blossom(plant, 50, flowering(50), { ...deep, prefix: "cup", form: "mass", flowerM: 0.1, lengthM: 0.085, widthM: 0.105, hang: 0 }), ...blossom(plant, 50, flowering(50), { ...pale, prefix: "tepals", form: "mass", flowerM: 0.13, lengthM: 0.17, widthM: 0.13, hang: 0 })],
    100: [...blossom(plant, 100, flowering(100), { ...deep, prefix: "cup", form: "mass", flowerM: 0.11, lengthM: 0.095, widthM: 0.115, hang: 0 }), ...blossom(plant, 100, flowering(100), { ...pale, prefix: "tepals", form: "mass", flowerM: 0.15, lengthM: 0.19, widthM: 0.15, hang: 0 })],
    200: blossom(plant, 200, flowering(200), { ...pale, prefix: "tepals", form: "mass", flowerM: 0.2, lengthM: 0.24, widthM: 0.2, hang: 0 }),
  }, { en: "1:50: 240 upright goblets beside the 72 of the plant, on the free shoot ends and close on the middle and lower branches (their short spurs are below the printable feature), all round the crown: each a deep purple-pink cup of 10 cm at the base and the pale tepals of 17 by 13 cm above it, one organ; 1:100: 130 goblets of 19 by 15 cm; 1:200: 70 pale goblets of 24 by 20 cm; 1:500: carried by the flowers part. Weather cannot mark parts: frost browns the goblets of the plant only.", de: "1:50: 240 aufrechte Kelche neben den 72 der Pflanze, an den freien Triebenden und dicht an den mittleren und unteren Ästen (ihre Kurztriebe liegen unter der druckbaren Grösse), rund um die Krone: jeder ein tief purpurrosa Becher von 10 cm am Grund und darüber die blassen Blütenblätter von 17 auf 13 cm, ein Organ; 1:100: 130 Kelche von 19 auf 15 cm; 1:200: 70 blasse Kelche von 24 auf 20 cm; 1:500: vom Teil Blüten getragen. Wetter kann Teile nicht zeichnen: Frost bräunt nur die Kelche der Pflanze." }, "flower"),
  part("leaf-tufts", { en: "Obovate leaves at the shoot ends", de: "Verkehrt-eiförmige Blätter an den Triebenden" }, "base", 14, {
    50: leaves(plant, 50, [...take(freeTips(50), 90, "exposure"), ...take(bloomSites(50), 30, "chance", { seed: "tuft" })], { ...young, prefix: "tuft", blade: leaf, count: 4, stepDeg: 137.5, spreadDeg: 48 }),
    100: leaves(plant, 100, [...take(freeTips(100), 80, "exposure"), ...take(bloomSites(100), 20, "chance", { seed: "tuft" })], { ...young, prefix: "tuft", blade: leafCoarse, count: 3, stepDeg: 137.5, spreadDeg: 50 }),
  }, { en: "1:50: four alternate leaves of 13 by 7 cm, broadest above the middle, at 120 shoot ends; 1:100: three leaves drawn 16 by 9 cm at 100 ends; 1:200 and 1:500: the crown masses alone carry the leaves, a leaf of 13 cm is below the printable feature.", de: "1:50: vier wechselständige Blätter von 13 auf 7 cm, über der Mitte am breitesten, an 120 Triebenden; 1:100: drei Blätter, 16 auf 9 cm gezeichnet, an 100 Enden; 1:200 und 1:500: allein die Kronenmassen tragen das Laub, ein Blatt von 13 cm liegt unter der druckbaren Größe." }, "leaf-sun"),
  part("leaf-coat", { en: "Young foliage closing the crown", de: "Junges Laub, das die Krone schliesst" }, "centre", 40, Object.fromEntries(SCALES.map((s) => [s, cloud(plant, plant.levels[s].masses, { ...young, prefix: "coat" }, 0.96)])), { en: "The crown masses of the plant once more, 4 % smaller, as the foliage that closes lobe by lobe while the last tepals fall; every scale takes its own masses. In full leaf the masses of the plant take over.", de: "Die Kronenmassen der Pflanze ein zweites Mal, 4 % kleiner, als das Laub, das sich Lappen um Lappen schliesst, während die letzten Blütenblätter fallen; jeder Massstab nimmt seine eigenen Massen. Im vollen Laub übernehmen die Massen der Pflanze." }, "leaf-sun"),
  part("cones", { en: "Knobby fruit cones", de: "Knorrige Fruchtzapfen" }, "base", 1.2, {
    50: fruit(plant, 50, take(sides(50, 0.2), 20, "chance", { least: 0.3, seed: "cone" }), { ...cone, prefix: "cone", form: "cone", sizeM: 0.055, widthM: 0.024, hang: 0.55, ridges: 4, stalkM: 0.012 }),
    100: fruit(plant, 100, take(sides(100, 0.3), 16, "chance", { least: 0.3, seed: "cone" }), { ...cone, prefix: "cone", form: "cone", sizeM: 0.065, widthM: 0.03, hang: 0.55, ridges: 3, stalkM: 0.012 }),
  }, { en: "1:50: 20 nodding cones of 55 by 24 mm with four rows of knobs at side buds of the outer shoots (the hybrid sets little fruit); 1:100: 16 cones of 65 by 30 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: 20 nickende Zapfen von 55 auf 24 mm mit vier Höckerreihen an Seitenknospen der äußeren Triebe (die Hybride fruchtet spärlich); 1:100: 16 Zapfen von 65 auf 30 mm; 1:200 und 1:500: unter der druckbaren Größe." }, "flower"),
  part("tepal-litter", { en: "Shed tepals under the crown", de: "Abgefallene Blütenblätter unter der Krone" }, "centre", 3, {
    50: litter(plant, 50, { ...shed, prefix: "tepal", radiusM: 3.5, rings: 44, leafM: 0.09, widthM: 0.045, density: 0.3, thicknessM: 0.012 }),
    100: litter(plant, 100, { ...shed, prefix: "tepal", radiusM: 3.3, rings: 17, leafM: 0.11, widthM: 0.06, density: 0.22 }),
    200: litter(plant, 200, { ...shed, prefix: "tepal", radiusM: 1.7, rings: 9, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...shed, prefix: "tepal", radiusM: 2.2, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered groups of tepals of 9 by 4.5 cm; 1:100: groups drawn 11 by 6 cm; 1:200: nine patches; 1:500: one disc under the crown.", de: "1:50: verstreute Gruppen aus Blütenblättern von 9 auf 4,5 cm; 1:100: Gruppen, 11 auf 6 cm gezeichnet; 1:200: neun Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 12, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 31, leafM: 0.13, widthM: 0.07, density: 0.3, thicknessM: 0.014 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 18, leafM: 0.15, widthM: 0.08, density: 0.22 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 1.8, rings: 10, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 2.4, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered groups of leaves of 13 by 7 cm; 1:100: groups drawn 15 by 8 cm; 1:200: ten patches; 1:500: one disc under the crown.", de: "1:50: verstreute Gruppen aus Blättern von 13 auf 7 cm; 1:100: Gruppen, 15 auf 8 cm gezeichnet; 1:200: zehn Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of stems and shoots", de: "Schnee auf der Oberseite von Stämmen und Trieben" }, "centre", 60, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50], ...reached[50]], depthM: 0.04, minRadiusM: 0.008 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.05, minRadiusM: 0.012 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.06, minRadiusM: 0.02 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood, depthM: 0.1, minRadiusM: 0.04 }),
  }, { en: "1:50: a ridge of 4 cm on every stretch of stem, branch and shoot from 16 mm that rises less than 50 degrees; 1:100: on wood from 24 mm; 1:200: from 4 cm; 1:500: on the stems.", de: "1:50: ein 4 cm hoher Grat auf jedem Abschnitt von Stamm, Ast und Trieb ab 16 mm, der flacher als 50 Grad steigt; 1:100: auf Holz ab 24 mm; 1:200: ab 4 cm; 1:500: auf den Stämmen." }),
];

const none = look(0);
const crown = <T>(early: T, mid: T = early, late: T = mid, shade: T = late) => ({ "early-leaves": early, "mid-leaves": mid, "late-leaves": late, "shade-leaves": shade });
const bare = { ...crown(none), blooms: none };
const BACK = [0, 0, 1, 1, 1, 1, 1, 1, 1];
const FADE = [1, 0.995, 0.99, 0.985, 0.98, 0.98, 0.98, 0.98, 0.98];
const season: Season = {
  asset: "saucer-magnolia",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the stems of the asset through its leaf masses and to the foot of each authored goblet, tuned by eye against descriptions of Magnolia × soulangeana in winter, flower, leaf and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Stämmen des Assets durch seine Laubmassen und zum Fuß jedes gezeichneten Kelchs gewachsen und nach Augenmaß an Beschreibungen von Magnolia × soulangeana im Winter, in Blüte, Laub und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "late-bloom": { en: "Calm", de: "Windstille" }, "bloom-breeze": { en: "Breeze", de: "Brise" }, "spring-gale": { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature saucer magnolia (Magnolia × soulangeana) of four smooth grey stems from one root crown, low and wider than high, with stout shoots that turn up at their ends; upright goblet flowers of 14 cm, white inside and flushed purple-pink outside, open on the bare wood before the obovate leaves.", de: "Eine ausgewachsene Tulpen-Magnolie (Magnolia × soulangeana) aus vier glatten grauen Stämmen aus einem Wurzelstock, niedrig und breiter als hoch, mit kräftigen, an den Enden aufgebogenen Trieben; aufrechte, kelchförmige Blüten von 14 cm, innen weiß und außen purpurrosa überhaucht, öffnen sich am kahlen Holz vor den verkehrt-eiförmigen Blättern." },
  materials: [
    tint("magnolia-bud", { en: "Grey-green furry bud scales", de: "Graugrün bepelzte Knospenschuppen" }, "#a6a78f"),
    tint("magnolia-tepal-bud", { en: "Purple-pink outside of closed tepals", de: "Purpurrosa Außenseite geschlossener Blütenblätter" }, "#b9779b"),
    tint("magnolia-tepal-spent", { en: "Limp, browning tepals", de: "Schlaffe, bräunende Blütenblätter" }, "#cdb09f"),
    tint("magnolia-tepal-frost", { en: "Tepals browned by frost", de: "Vom Frost gebräunte Blütenblätter" }, "#8b6547"),
    tint("magnolia-tepal-fallen", { en: "Shed tepals, white and pink, bruising to brown", de: "Abgefallene Blütenblätter, weiß und rosa, braun fleckend" }, "#ecd2da"),
    tint("magnolia-tepal-rotten", { en: "Shed tepals gone brown", de: "Braun gewordene abgefallene Blütenblätter" }, "#9a7a5c"),
    tint("magnolia-leaf-young", { en: "Unfolding light green leaves", de: "Austreibende hellgrüne Blätter" }, "#a3bd62"),
    tint("magnolia-leaf-fresh", { en: "Fresh mid-green leaves", de: "Frische mittelgrüne Blätter" }, "#6f9a48"),
    tint("magnolia-leaf-late", { en: "Dull late-summer leaves", de: "Stumpfe Spätsommerblätter" }, "#5c7440"),
    tint("magnolia-leaf-lime", { en: "Leaves turning, yellow-green", de: "Sich verfärbendes Laub, gelbgrün" }, "#a4ae56"),
    tint("magnolia-leaf-yellow", { en: "Pale yellow autumn leaves", de: "Blassgelbe Herbstblätter" }, "#c9b961"),
    tint("magnolia-leaf-ochre", { en: "Ochre autumn leaves", de: "Ockerfarbene Herbstblätter" }, "#b89a55"),
    tint("magnolia-leaf-snowed", { en: "Foliage under snow", de: "Laub unter Schnee" }, "#dde5e0"),
    tint("magnolia-leaf-tan", { en: "Tan-brown autumn leaves", de: "Lohbraune Herbstblätter" }, "#a37f4d"),
    tint("magnolia-leaf-dry", { en: "Leaves scorched at the margins in drought", de: "Bei Trockenheit vom Rand her versengte Blätter" }, "#8f8a50"),
    tint("magnolia-leaf-frost", { en: "Young leaves blackened by frost", de: "Vom Frost geschwärzte junge Blätter" }, "#4a4132"),
    tint("magnolia-fruit-green", { en: "Green unripe fruit cones", de: "Grüne unreife Fruchtzapfen" }, "#8ea45e"),
    tint("magnolia-fruit", { en: "Pink-red ripe fruit cones", de: "Rosarote reife Fruchtzapfen" }, "#b6585c"),
    tint("magnolia-fruit-dry", { en: "Dry brown fruit cones", de: "Trockene braune Fruchtzapfen" }, "#6f5140"),
    tint("magnolia-litter", { en: "Fallen leaves, tan to dark brown", de: "Falllaub, lohbraun bis dunkelbraun" }, "#8c6a44"),
    tint("magnolia-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "magnolia-bark": "#a9a69e", "magnolia-bark-young": "#9a9084", "magnolia-wood": "#d8c9a3", "magnolia-leaf-sun": "#547d3d", "magnolia-leaf-shade": "#3f6334", "magnolia-tepal": "#e6c3d0" },
  tissues: [
    { id: "early-leaves", title: { en: "Leaf masses that turn first, outside and on top", de: "Laubmassen, die zuerst färben, aussen und oben" }, materials: ["magnolia-leaf-sun"], ids: EARLY, pivot: "centre" },
    { id: "mid-leaves", title: { en: "Leaf masses that turn next", de: "Laubmassen, die danach färben" }, materials: ["magnolia-leaf-sun"], ids: MID, strokes: ["fol-1-", "fol-2-", "fol-3-", "fol-4-", "fol-l"], pivot: "centre" },
    { id: "late-leaves", title: { en: "Leaf masses low and inside, last to turn", de: "Laubmassen unten und innen, zuletzt gefärbt" }, materials: ["magnolia-leaf-sun"], ids: LATE, pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaves of the inner crown", de: "Schattenlaub der inneren Krone" }, materials: ["magnolia-leaf-shade"], regions: ["leaf-shade"], strokes: ["fol-core"], pivot: "centre" },
    { id: "blooms", title: { en: "Goblet flowers", de: "Kelchblüten" }, materials: ["magnolia-tepal"], regions: ["flower"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), cones: look([0.15, 0], 1, "magnolia-fruit-dry"), litter: look([1, 0.3]) }, { en: "Bare silver-grey frame; every stout shoot ends in an upright furry bud.", de: "Kahles silbergraues Gerüst; jeder kräftige Trieb endet in einer aufrechten, pelzigen Knospe." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look(1, [1, 1.7]), opening: look([0, 0.9], [0.4, 1]), litter: look([0.3, 0.1]) }, { en: "The furry buds swell and split; purple-pink tips push out.", de: "Die Pelzknospen schwellen und platzen; purpurrosa Spitzen drängen heraus." }),
    stage(plant, "flowering", { ...bare, blooms: look([0.12, 1]) }, { twigs: look(1), buds: look([1, 0.2], 1.7), opening: look([0.9, 0.05]), flowers: look([0.2, 1], [0.6, 1]), goblets: look([0, 0.5, 1, 1, 1]), litter: look([0.1, 0]) }, { en: "The bare crown is covered with upright goblets, deep purple-pink at the base and pale above, on every shoot end and along the middle and lower branches.", de: "Die kahle Krone ist bedeckt mit aufrechten Kelchen, am Grund tief purpurrosa und darüber blass, an jedem Triebende und entlang der mittleren und unteren Äste." }),
    stage(plant, "late-flowering", { ...crown(none), blooms: look([1, 0.75, 0.5, 0.3, 0.12], 1, ["magnolia-tepal", "magnolia-tepal-spent"]) }, { twigs: look(1), buds: look([0.2, 0, 0], 1.7), flowers: look([1, 0.1], 1, ["magnolia-tepal", "magnolia-tepal-spent"]), "leaf-tufts": look([0.2, 0.7, 1, 1, 1], [0.35, 0.45, 0.55, 0.6, 0.65], ["magnolia-leaf-young", "magnolia-leaf-fresh"]), goblets: look([1, 0.75, 0.5, 0.3, 0.1]), "leaf-coat": look([0, 0, 0, 0, 0, 1, 1, 1, 1], [0.4, 0.4, 0.4, 0.4, 0.4, 0.5, 0.65, 0.82, 1], ["magnolia-leaf-young", "magnolia-leaf-fresh"]), "tepal-litter": look([0.2, 0.7, 1, 1, 1], 1, ["magnolia-tepal-fallen", "magnolia-tepal-spent"]) }, { en: "The goblets open flat and half of them have shed their tepals, which lie pink and white under the crown, while light green leaves unfold in tufts at the shoot ends; towards the end the lobes close.", de: "Die Kelche öffnen sich flach, die Hälfte hat ihre Blütenblätter schon abgeworfen, die rosa und weiss unter der Krone liegen, während an den Triebenden hellgrüne Blätter in Büscheln austreiben; gegen Ende schliessen sich die Lappen." }),
    stage(plant, "full-leaf", { ...crown(look(BACK, [1.02, 1], ["magnolia-leaf-fresh", "magnolia-leaf-sun"]), look(BACK, [1.02, 1], ["magnolia-leaf-fresh", "magnolia-leaf-sun"]), look(BACK, [1.02, 1], ["magnolia-leaf-fresh", "magnolia-leaf-sun"]), look(BACK, [1.02, 1], ["magnolia-leaf-fresh", "magnolia-leaf-shade"])), blooms: look([0.12, 0, 0, 0, 0], 1, "magnolia-tepal-spent") }, { twigs: look(1), "leaf-tufts": look([1, 0.8, 0.6], [0.65, 1], ["magnolia-leaf-fresh", "magnolia-leaf-sun"]), goblets: look([0.1, 0, 0, 0, 0]), "leaf-coat": look([1, 1, 1, 0, 0, 0, 0, 0, 0], 1, "magnolia-leaf-fresh"), "tepal-litter": look([1, 0.4, 0, 0, 0], 1, ["magnolia-tepal-spent", "magnolia-tepal-rotten"]), cones: look([0, 0, 0.3, 0.7], [0.3, 0.8], "magnolia-fruit-green") }, { en: "Dense obovate leaves, mid to dark green; no flowers, green cones form.", de: "Dichtes, verkehrt-eiförmiges Laub, mittel- bis dunkelgrün; keine Blüten, grüne Zapfen entstehen." }),
    stage(plant, "fruit-ripe", { ...crown(look(1, 1, ["magnolia-leaf-sun", "magnolia-leaf-late"]), look(1, 1, ["magnolia-leaf-sun", "magnolia-leaf-late"]), look(1, 1, ["magnolia-leaf-sun", "magnolia-leaf-late"]), look(1)), blooms: none }, { twigs: look(1), "leaf-tufts": look(0.6, 1, ["magnolia-leaf-sun", "magnolia-leaf-late"]), cones: look([0.7, 1], [0.8, 1.1], ["magnolia-fruit-green", "magnolia-fruit"]), buds: look([0, 1], [0.5, 0.85]) }, { en: "Knobby cones turn pink-red among duller leaves; next year's furry buds are set.", de: "Knorrige Zapfen färben sich rosarot im stumpferen Laub; die Pelzknospen fürs nächste Jahr sind angelegt." }),
    stage(plant, "autumn-colour", { ...crown(look([1, 1, 0.9, 0.8, 0.7], FADE, ["magnolia-leaf-late", "magnolia-leaf-lime", "magnolia-leaf-yellow", "magnolia-leaf-ochre", "magnolia-leaf-tan"]), look(1, FADE, ["magnolia-leaf-late", "magnolia-leaf-late", "magnolia-leaf-lime", "magnolia-leaf-yellow", "magnolia-leaf-ochre"]), look(1, FADE, ["magnolia-leaf-late", "magnolia-leaf-late", "magnolia-leaf-late", "magnolia-leaf-lime", "magnolia-leaf-yellow"]), look([1, 0.9, 0.8], FADE, ["magnolia-leaf-shade", "magnolia-leaf-late", "magnolia-leaf-lime", "magnolia-leaf-yellow"])), blooms: none }, { twigs: look(1), "leaf-tufts": look([0.6, 0.45], 1, ["magnolia-leaf-late", "magnolia-leaf-lime", "magnolia-leaf-yellow"]), cones: look([1, 0.5], 1.1, ["magnolia-fruit", "magnolia-fruit-dry"]), buds: look(1, [0.85, 1]), litter: look([0, 0.1, 0.3]) }, { en: "Pale yellow low and inside, ochre between, already tan brown outside and on top.", de: "Unten und innen blassgelb, dazwischen ocker, aussen und oben schon lohbraun." }),
    stage(plant, "leaf-fall", { ...crown(look([0.7, 0.35, 0.1, 0, 0], [0.98, 0.9], "magnolia-leaf-tan"), look([1, 0.7, 0.35, 0.1, 0], [0.98, 0.9], ["magnolia-leaf-ochre", "magnolia-leaf-tan"]), look([1, 0.9, 0.6, 0.25, 0.05], [0.98, 0.9], ["magnolia-leaf-yellow", "magnolia-leaf-ochre", "magnolia-leaf-tan"]), look([0.8, 0.5, 0.2, 0, 0], [0.98, 0.9], ["magnolia-leaf-yellow", "magnolia-leaf-ochre", "magnolia-leaf-tan"])), blooms: none }, { twigs: look(1), "leaf-tufts": look([0.45, 0.3, 0.15, 0.05, 0], 1, ["magnolia-leaf-yellow", "magnolia-leaf-ochre", "magnolia-leaf-tan"]), cones: look([0.5, 0.15], 1.1, "magnolia-fruit-dry"), buds: look(1), litter: look([0.3, 0.8, 1]) }, { en: "Large brown leaves drop from the top down and cover the ground; the grey frame with its furry buds shows again.", de: "Grosse braune Blätter fallen von oben nach unten und bedecken den Boden; das graue Gerüst mit seinen Pelzknospen erscheint wieder." }),
  ],
  weather: {
    snow: { tissues: { ...crown({ share: 1, size: 1, material: "magnolia-leaf-snowed" }), blooms: { share: 0.85, size: 1, material: "magnolia-snow" } }, parts: ["snow"], notes: { en: "Snow ridges on stems and shoots; wet snow on an open crown whitens the goblets, pales the leaves and knocks some flowers off.", de: "Schneegrate auf Stämmen und Trieben; Nassschnee auf offener Krone macht die Kelche weiss, lässt das Laub erblassen und schlägt einige Blüten ab." } },
    drought: { tissues: { ...crown({ share: 0.85, size: 0.94, material: "magnolia-leaf-dry" }, { share: 0.9, size: 0.95, material: "magnolia-leaf-dry" }, { share: 0.8, size: 0.95, material: "magnolia-leaf-dry" }, { share: 0.6, size: 0.95, material: "magnolia-leaf-dry" }), blooms: { share: 0.8, size: 0.9, material: "magnolia-tepal-spent" } }, parts: [], notes: { en: "The shallow roots dry out: leaves scorch from the margins, hang and thin from the inside; flowers go limp early.", de: "Die flachen Wurzeln trocknen aus: die Blätter versengen vom Rand her, hängen und lichten sich von innen; die Blüten erschlaffen früh." } },
    frost: { tissues: { blooms: { share: 0.9, size: 0.86, material: "magnolia-tepal-frost" }, ...crown({ share: 0.8, size: 0.9, material: "magnolia-leaf-frost" }, { share: 0.85, size: 0.92, material: "magnolia-leaf-frost" }, { share: 0.9, size: 0.95, material: "magnolia-leaf-frost" }, { share: 1, size: 1 }) }, parts: [], notes: { en: "A frost night turns the open tepals brown and limp overnight and blackens unfolding leaves; the wood is unharmed.", de: "Eine Frostnacht macht die offenen Blütenblätter über Nacht braun und schlaff und schwärzt austreibendes Laub; das Holz bleibt unversehrt." } },
  },
  swatches: swatchTable({
    "magnolia-bark": ["neutral-tint-pale", "hull", "shade", "tone-light", "cream"],
    "magnolia-bark-young": ["neutral-tint", "hull-lift", "shade", "tone-dark", "brown-black"],
    "magnolia-wood": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "magnolia-leaf-sun": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "magnolia-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "magnolia-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "magnolia-tepal": ["alizarin-pale", "magenta", "cream", "white", "cream"],
    "magnolia-bud": ["neutral-tint-pale", "hull-lift", "shade", "tone-light", "mustard"],
    "magnolia-tepal-bud": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "magnolia-tepal-spent": ["burnt-sienna-pale", "hull-lift", "cream", "tone-light", "mustard"],
    "magnolia-tepal-frost": ["burnt-sienna", "hull-deep", "shade", "tone-dark", "brown-black"],
    "magnolia-tepal-fallen": ["alizarin-pale", "magenta", "cream", "white", "cream"],
    "magnolia-tepal-rotten": ["burnt-sienna-pale", "hull", "shade", "tone-light", "mustard"],
    "magnolia-leaf-young": ["sap-green-pale", "cyan", "grass", "white", "mustard"],
    "magnolia-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "magnolia-leaf-late": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "magnolia-leaf-yellow": ["yellow-ochre-pale", "glow", "sunflower", "tone-light", "mustard"],
    "magnolia-leaf-ochre": ["yellow-ochre", "hull-lift", "sunflower", "tone-light", "mustard-flat"],
    "magnolia-leaf-snowed": ["paper", "glow", "cream", "white", "cream"],
    "magnolia-leaf-tan": ["yellow-ochre", "hull-lift", "shade", "tone-dark", "burnt-orange"],
    "magnolia-leaf-dry": ["yellow-ochre", "hull", "sunflower", "tone-light", "mustard-flat"],
    "magnolia-leaf-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "magnolia-fruit-green": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "magnolia-fruit": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "magnolia-fruit-dry": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "magnolia-litter": ["burnt-sienna", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "magnolia-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

console.log("grown", SCALES.map((s) => `${s}: ${grown[s].length} + ${reached[s].length} + ${forked[s].length}`).join(", "));
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
console.log("masses no wood reaches at 1:50:", unreached(plant, 50, twigs[50]).join(" ") || "none");

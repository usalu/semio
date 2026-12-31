/** 💠️ The seasons of the bigleaf hydrangea (Hydrangea macrophylla, mophead): `node hydrangea.ts [out.json]` writes `🗂️catalog/🌳️vegetation/hydrangea/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m08.md`: stiff, pale brown, hardly branched canes from the crown, fat green buds in opposite pairs and at the cane ends, last year's heads dry and papery on top; the heads open green, colour, fade to antique tones and dry where they stand.
 * The authored heads stay the flower heads all year (frost, drought and snow act on them); a stalk is grown into every one of them.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — shoots to the authored blossom
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blob, blossom, buds, census, culms, exposure, grow, leaves, litter, look, mul, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig, UP } from "../kit/🟦️.ts";
import { faceSites } from "../q3-b/asset.ts";
import { tufts as heads } from "../r3/lib.ts";
import { withStyles } from "../f01/lib.ts";
import { strewn } from "../r4/crown.ts";
import { woodOf } from "../r8/asset.ts";
import { dealtTo } from "../r8/crown.ts";
import { bloomsOf, endSite, rooted, slender, spurs, swatchTable, woodTwigs } from "./lib.ts";
import { keepSwatches } from "../r8/asset.ts";

const plant = readPlant("hydrangea");

const habit: Habit = { seed: "hydrangea", spacingM: 0.27, stepM: 0.1, killM: 0.22, inertia: 0.82, light: 0.3, hostRadiusM: 0.03, tipRadiusM: 0.005, maxLengthM: 0.7, reachM: 0.6, coneDeg: 70, slender: 22, lateralShare: 0.7, tip: "straight", lofts: 46, minLengthM: 0.16 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.36, stepM: 0.14, killM: 0.3, tipRadiusM: 0.01, lofts: 24, minLengthM: 0.24 },
  200: { ...habit, spacingM: 0.42, stepM: 0.18, killM: 0.36, tipRadiusM: 0.02, lofts: 14, minLengthM: 0.3, reachM: 1, maxLengthM: 1.1 },
  500: habit,
};
const cane = (w: { readonly id: string }): boolean => w.id.startsWith("c");
const stems500 = woodTwigs(plant.levels[200].wood.filter(cane));
const own = woodOf("hydrangea");
const grown = { ...Object.fromEntries(([50, 100, 200] as const).map((s) => [s, own[s] ?? rooted(plant.levels[s].wood, grow(plant, s, habits[s]))])), 500: [] } as unknown as Record<Scale, Twig[]>;
const blooms = Object.fromEntries(SCALES.map((s) => [s, bloomsOf(plant, s, "hydrangea-sepal")])) as unknown as Record<Scale, ReturnType<typeof bloomsOf>>;
const stalked = { ...Object.fromEntries(([50, 100, 200] as const).map((s) => [s, s <= 100 ? [] : spurs(plant, [...plant.levels[s].wood.filter(cane), ...grown[s]], blooms[s].map((b) => ({ key: b.id, p: b.centre, axis: b.axis })), { seed: "stalk", back: 0.4, turn: 0.7, maxM: 1.2, hostRadiusM: 0.03, baseRadiusM: s === 50 ? 0.007 : s === 100 ? 0.011 : 0.02, tipRadiusM: habits[s].tipRadiusM, slender: 26 }).twigs])), 500: spurs(plant, plant.levels[200].wood.filter(cane), Array.from({ length: 9 }, (_, i) => ({ key: `top-${i}`, p: [0.02 + 0.62 * Math.sqrt((i + 0.5) / 9) * Math.cos(i * 2.4), 1.5 - 0.34 * ((i + 0.5) / 9), 0.62 * Math.sqrt((i + 0.5) / 9) * Math.sin(i * 2.4)] as const, axis: [0, 1, 0] as const })), { seed: "stalk", back: 0.4, turn: 0.6, maxM: 2, hostRadiusM: 0.03, baseRadiusM: 0.008, tipRadiusM: 0.005, slender: 30 }).twigs } as unknown as Record<Scale, Twig[]>;
const twigs = { ...Object.fromEntries(([50, 100, 200] as const).map((s) => [s, [...grown[s], ...stalked[s]]])), 500: [...stems500, ...stalked[500]] } as unknown as Record<Scale, Twig[]>;
/** 💙️ Further heads on the faces of the mound, away from the authored ones, each on a stalk of its own. */
const far = (p: Site["p"], from: readonly Site["p"][], byM: number): boolean => from.every((o) => Math.hypot(p[0] - o[0], p[1] - o[1], p[2] - o[2]) >= byM);
const sideHeads = Object.fromEntries(([50, 100, 200] as const).map((s) => {
  const taken: Site["p"][] = blooms[s].map((b) => b.centre);
  const free = s <= 100 ? [] : faceSites(plant, s, "hydrangea-leaf-sun", { seed: "head", per: 14, lift: 0.35, sink: 0.12 }).filter((site) => site.p[1] > 0.5).filter((site) => far(site.p, taken, { 50: 0.25, 100: 0.3, 200: 0.36 }[s]) && taken.push(site.p) > 0).slice(0, { 50: 34, 100: 24, 200: 16 }[s]);
  const stalks = spurs(plant, [...plant.levels[s].wood.filter(cane), ...grown[s]], free.map((site) => ({ key: site.key, p: site.p, axis: site.out })), { seed: "side", back: 0.4, turn: 0.7, maxM: 1.2, hostRadiusM: 0.03, baseRadiusM: s === 50 ? 0.007 : s === 100 ? 0.011 : 0.02, tipRadiusM: habits[s].tipRadiusM, slender: 26 }).twigs;
  return [s, { stalks, taken }];
})) as unknown as Record<50 | 100 | 200, { readonly stalks: Twig[]; readonly taken: Site["p"][] }>;
const ballsOf = (s: 50 | 100 | 200, radiusM: number) => heads(plant, sideHeads[s].stalks.map((t) => endSite(plant, t, (p) => exposure(plant, p))), { ...sepal, prefix: "ball", seed: "ball", radii: [radiusM * 0.72, radiusM, radiusM], out: 0.3, broad: 0.06, fine: 0.2, segments: 18, rings: 9 });
const headSites = (s: Scale): Site[] => stalked[s].map((t) => endSite(plant, t, (p) => exposure(plant, p)));
const freeTips = (s: Scale): Site[] => tips(plant, grown[s]);
const pairs = (s: Scale, everyM: number): Site[] => [...nodes(plant, [...(s === 500 ? stems500 : woodTwigs(plant.levels[s].wood.filter(cane))), ...grown[s]], { everyM, phyllotaxis: "opposite", angleDeg: 50, from: s >= 200 ? 0.5 : 0.2, to: 0.92 }), ...nodes(plant, stalked[s], { everyM, phyllotaxis: "opposite", angleDeg: 50, from: 0.15, to: 0.7 })];
const budNodes = (s: Scale, everyM: number): Site[] => pairs(s, everyM).filter((_, i) => (i >> 1) % 2 === 0);
const leafNodes = (s: Scale, everyM: number): Site[] => pairs(s, everyM).filter((_, i) => (i >> 1) % 2 === 1);

const bark = { material: "hydrangea-bark", tone: 0.6, prefix: "cane" };
const bud = { material: "hydrangea-bud", tone: 0.6 };
const young = { material: "hydrangea-leaf-young", tone: 0.7 };
const sepal = { material: "hydrangea-sepal", tone: 0.86 };
const fallen = { material: "hydrangea-litter", tone: 0.45 };
const white = { material: "hydrangea-snow", tone: 0.96 };

const tufts = (s: Scale, sites: readonly Site[], radiusM: number) => sites.map((site, i) => blob(plant, site.bone, add(site.p, mul(site.out, radiusM * 0.7)), site.out, UP, [radiusM, radiusM * 0.6, radiusM], { ...young, prefix: "pair" }, i + 1));
const basal = (s: Scale, count: number, thicknessM: number) => culms(plant, s, { ...bark, prefix: "basal", bone: plant.asset.rig.root, centre: [0, 0.03, 0], radiusM: 0.11, count, heightM: 1.02, thicknessM, leanDeg: 24, broken: 0 });

const parts = [
  part("canes", { en: "Stiff, hardly branched canes and the stalks of the heads", de: "Steife, kaum verzweigte Ruten und die Stiele der Bälle" }, "base", 2.4, {
    50: [...twigSolids(plant, twigs[50], bark), ...basal(50, 16, 0.011)],
    100: [...twigSolids(plant, twigs[100], bark), ...basal(100, 9, 0.02)],
    200: [...twigSolids(plant, [...twigs[200], ...sideHeads[200].stalks], bark), ...basal(200, 5, 0.04)],
    500: slender(twigSolids(plant, twigs[500], bark)),
  }, { en: "1:50: stiff opposite shoots of 12 mm on the canes, the heads and leaf pairs on their ends, and 16 younger canes of 11 mm from the crown; 1:100: the same wider apart at 21 mm and 9 basal canes; 1:200: stalks to 6 heads and 5 basal canes at 40 mm; 1:500: the ten canes, which the plant leaves out at this scale, and nine stalks at their true 1 to 2.5 cm, as slender outlines.", de: "1:50: steife, gegenständige Triebe von 12 mm an den Ruten, an ihren Enden die Bälle und Blattpaare, und 16 jüngere Ruten von 11 mm aus dem Wurzelstock; 1:100: dieselben weiter gestellt mit 21 mm und 9 Bodenruten; 1:200: Stiele zu 6 Bällen und 5 Bodenruten mit 40 mm; 1:500: die zehn Ruten, die die Pflanze in diesem Maßstab auslässt, und neun Stiele in wahren 1 bis 2,5 cm, als schlanke Umrisse." }, "stem-bark"),
  part("buds", { en: "Fat green buds at the cane ends and in opposite pairs", de: "Dicke grüne Knospen an den Rutenenden und in gegenständigen Paaren" }, "base", 0.1, {
    50: buds(plant, 50, [...freeTips(50), ...take(budNodes(50, 0.08), 90, "chance", { seed: "bud" })], { ...bud, prefix: "bud", lengthM: 0.038, widthM: 0.02 }),
    100: buds(plant, 100, freeTips(100), { ...bud, prefix: "bud", lengthM: 0.028, widthM: 0.0212 }),
  }, { en: "1:50: a pointed bud of 15 mm (drawn 38 by 20 mm) at the end of every shoot and 90 side buds in opposite pairs; 1:100: end buds only, drawn 28 by 21 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: eine spitze Knospe von 15 mm (gezeichnet 38 auf 20 mm) am Ende jedes Triebs und 90 Seitenknospen in gegenständigen Paaren; 1:100: nur Endknospen, 28 auf 21 mm gezeichnet; 1:200 und 1:500: unter der druckbaren Größe." }),
  part("heads", { en: "Flower heads as one mark each", de: "Blütenbälle als je ein Zeichen" }, "base", 1, {
    200: ballsOf(200, 0.13),
    500: blossom(plant, 500, tips(plant, stalked[500]), { ...sepal, prefix: "head", form: "mass", flowerM: 0.18, lengthM: 0.17, widthM: 0.2, hang: 0 }),
  }, { en: "1:50 and 1:100: none, the heads of the plant itself stand on the shoot ends all year; 1:200: up to 16 of 26 cm; 1:500, where the plant has none: nine balls of 20 cm on the stalks.", de: "1:50 und 1:100: keine, die Bälle der Pflanze selbst stehen das ganze Jahr an den Triebenden; 1:200: bis zu 16 von 26 cm; 1:500, wo die Pflanze keine hat: neun Bälle von 20 cm auf den Stielen." }, "flowers"),
  part("leaf-pairs", { en: "Broad toothed leaves in opposite pairs", de: "Breite gezähnte Blätter in gegenständigen Paaren" }, "base", 3, {
    200: tufts(200, take(pairs(200, 0.2), 40, "chance", { seed: "leaf" }), 0.075),
    500: tufts(500, take(pairs(500, 0.3), 16, "chance", { seed: "leaf" }), 0.13),
  }, { en: "1:50 and 1:100: none, the leaf pairs of the plant itself unfold small and grow; 1:200: one flat tuft of 15 cm for a pair at 40 places; 1:500: 16 tufts of 26 cm on the canes, so that the leafing mound is not bare while its leaf lobes are still away.", de: "1:50 und 1:100: keine, die Blattpaare der Pflanze selbst entfalten sich klein und wachsen; 1:200: je ein flaches Büschel von 15 cm für ein Paar an 40 Stellen; 1:500: 16 Büschel von 26 cm an den Ruten, damit der austreibende Hügel nicht kahl ist, solange seine Laubballen noch fehlen." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the shrub", de: "Falllaub unter dem Strauch" }, "centre", 1.5, {
    50: strewn(plant, 50, { ...fallen, prefix: "litter", radiusM: 0.95, patches: 16, leaves: 5, leafM: 0.14, widthM: 0.09, spreadM: 0.26 }),
    100: strewn(plant, 100, { ...fallen, prefix: "litter", radiusM: 0.95, patches: 10, leaves: 4, leafM: 0.17, widthM: 0.11, spreadM: 0.28 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 0.6, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 0.7, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 16 handfuls of leaves of 14 by 9 cm; 1:100: 10 handfuls, drawn 17 by 11 cm; 1:200: six patches; 1:500: one disc under the shrub.", de: "1:50: 16 Handvoll Blätter von 14 auf 9 cm; 1:100: 10 Handvoll, 17 auf 11 cm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe unter dem Strauch." }),
  part("snow", { en: "Snow on leaning canes", de: "Schnee auf geneigten Ruten" }, "centre", 4, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...stalked[50]], depthM: 0.03, minRadiusM: 0.005, maxSlopeDeg: 60 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...stalked[100]], depthM: 0.04, minRadiusM: 0.008, maxSlopeDeg: 60 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: plant.levels[200].wood.filter((w) => !cane(w)), depthM: 0.05, maxSlopeDeg: 60 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood, depthM: 0.1, maxSlopeDeg: 60 }),
  }, { en: "1:50: a ridge of 3 cm on the root crown and on every stretch of cane and stalk that rises less than 60 degrees; 1:100: the same, 4 cm; 1:200 and 1:500: on the root crown; the caps on the heads are the whitened heads themselves.", de: "1:50: ein 3 cm hoher Grat auf dem Wurzelstock und auf jedem Abschnitt von Rute und Stiel, der flacher als 60 Grad steigt; 1:100: dasselbe, 4 cm; 1:200 und 1:500: auf dem Wurzelstock; die Hauben auf den Bällen sind die weiß gewordenen Bälle selbst." }),
];

const none = look(0);
const leafless = { "crest-leaves": none, "top-leaves": none, "low-leaves": none, "skirt-leaves": none, "shade-leaves": none };
const leafy = { "crest-leaves": look(1, 1, "hydrangea-leaf-lit"), "top-leaves": look(1, 1, "hydrangea-leaf-mid"), "low-leaves": look(1, 1, "hydrangea-leaf-lit"), "skirt-leaves": look(1), "shade-leaves": look(1) };
const season: Season = {
  asset: "hydrangea",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the canes of the asset through its leaf lobes and into each authored head, tuned by eye against descriptions of Hydrangea macrophylla in winter, leaf, flower and fading (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ruten des Assets durch seine Laubballen und in jeden gezeichneten Ball gewachsen und nach Augenmaß an Beschreibungen von Hydrangea macrophylla im Winter, in Laub, Blüte und beim Verblühen abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "flowering-calm": { en: "Calm", de: "Windstille" }, "flowering-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Gust front", de: "Böenfront" } },
  summary: { en: "A mature bigleaf hydrangea (Hydrangea macrophylla) of the mophead type: ten canes arch out of the crown into a dense mound 1.5 m high and 1.9 m wide, clothed to the ground in broad toothed leaves and topped by about thirty ball-shaped flower heads that dry where they stand.", de: "Eine ausgewachsene Bauernhortensie (Hydrangea macrophylla) vom Typ Ballhortensie: zehn Ruten wölben sich aus dem Wurzelstock zu einem dichten Hügel von 1,5 m Höhe und 1,9 m Breite, bis zum Boden mit breiten gezähnten Blättern bekleidet und von etwa dreißig ballförmigen Blütenständen gekrönt, die am Strauch eintrocknen." },
  materials: [
    tint("hydrangea-head-dry-lit", { en: "Papery tan winter heads, in the light", de: "Papierne, lohfarbene Winterbälle, im Licht" }, "#d2c0a6"),
    tint("hydrangea-sepal-lit", { en: "Blue sepals, in the light", de: "Blaue Kelchblätter, im Licht" }, "#b3c0e0"),
    tint("hydrangea-head-antique-lit", { en: "Fading sepals, greenish flushed wine red, in the light", de: "Verblühende Kelchblätter, grünlich mit weinrotem Hauch, im Licht" }, "#beb3ab"),
    tint("hydrangea-head-brown-lit", { en: "Sepals dried brown, in the light", de: "Braun eingetrocknete Kelchblätter, im Licht" }, "#b19d89"),
    tint("hydrangea-head-turning-lit", { en: "Pale cream-green sepals taking their first blue, in the light", de: "Blass cremegrüne Kelchblätter mit erstem Blau, im Licht" }, "#cbd6cc"),
    tint("hydrangea-head-greenish-lit", { en: "Sepals fading to pale green, in the light", de: "Zu Blassgrün verblassende Kelchblätter, im Licht" }, "#c5cfbc"),
    tint("hydrangea-head-green-lit", { en: "Green flower buds of the young head, in the light", de: "Grüne Blütenknospen des jungen Balls, im Licht" }, "#c1cda0"),
    tint("hydrangea-leaf-lit", { en: "Leaves in the light", de: "Blätter im Licht" }, "#58904b"),
    tint("hydrangea-leaf-mid", { en: "Leaves half in the light", de: "Blätter im Halblicht" }, "#4a7f40"),
    tint("hydrangea-bud", { en: "Fat green buds", de: "Dicke grüne Knospen" }, "#8a9a55"),
    tint("hydrangea-head-green", { en: "Green flower buds of the young head", de: "Grüne Blütenknospen des jungen Balls" }, "#a4b673"),
    tint("hydrangea-head-turning", { en: "Pale cream-green sepals taking their first blue", de: "Blass cremegrüne Kelchblätter mit erstem Blau" }, "#b3c2b4"),
    tint("hydrangea-head-greenish", { en: "Sepals fading to pale green", de: "Zu Blassgrün verblassende Kelchblätter" }, "#a9b89c"),
    tint("hydrangea-head-antique", { en: "Fading sepals, greenish flushed wine red", de: "Verblühende Kelchblätter, grünlich mit weinrotem Hauch" }, "#9f8f84"),
    tint("hydrangea-head-brown", { en: "Sepals dried brown", de: "Braun eingetrocknete Kelchblätter" }, "#8c6f52"),
    tint("hydrangea-head-dry", { en: "Papery tan winter heads", de: "Papierne, lohfarbene Winterbälle" }, "#bda27c"),
    tint("hydrangea-head-frost", { en: "Heads browned by frost", de: "Vom Frost gebräunte Bälle" }, "#7a6048"),
    tint("hydrangea-head-limp", { en: "Limp, greying heads in drought", de: "Schlaffe, vergrauende Bälle bei Trockenheit" }, "#a3a5b0"),
    tint("hydrangea-leaf-young", { en: "Bright green unfolding leaves", de: "Hellgrüne austreibende Blätter" }, "#93b858"),
    tint("hydrangea-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrüne junge Blätter" }, "#6f9c48"),
    tint("hydrangea-leaf-yellow", { en: "Pale yellow autumn leaves", de: "Blassgelbe Herbstblätter" }, "#c4b660"),
    tint("hydrangea-leaf-purple", { en: "Yellow autumn leaves patched reddish purple", de: "Gelbe, rötlich-purpurn gefleckte Herbstblätter" }, "#b48a5c"),
    tint("hydrangea-leaf-wine", { en: "Autumn leaves flushed wine red", de: "Weinrot überlaufene Herbstblätter" }, "#9c6a58"),
    tint("hydrangea-leaf-lime", { en: "Autumn leaves still yellowish green", de: "Noch gelblich grüne Herbstblätter" }, "#a3ac58"),
    tint("hydrangea-leaf-scorched", { en: "Scorched brown-edged leaves in drought", de: "Versengte, braunrandige Blätter bei Trockenheit" }, "#8f8a52"),
    tint("hydrangea-leaf-black", { en: "Limp leaves blackened by cold nights", de: "Schlaffe, von kalten Nächten geschwärzte Blätter" }, "#6b5f42"),
    tint("hydrangea-leaf-frost", { en: "Soft top leaves nipped dark by late frost", de: "Vom Spätfrost dunkel verbrannte weiche Spitzenblätter" }, "#5c6140"),
    tint("hydrangea-leaf-dry", { en: "Wilted leaves in dry heat", de: "Welke Blätter bei trockener Hitze" }, "#7f8f52"),
    tint("hydrangea-litter", { en: "Fallen leaves, blackened and yellow", de: "Falllaub, geschwärzt und gelb" }, "#6e6240"),
    tint("hydrangea-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "hydrangea-bark": "#b39c7c", "hydrangea-wood": "#dccfa8", "hydrangea-leaf-sun": "#3f7038", "hydrangea-leaf-shade": "#335a30", "hydrangea-sepal": "#8fa3d2" },
  tissues: [
    ...withStyles(plant, dealtTo(plant, "hydrangea-leaf-sun", { en: "Broad leaf pairs", de: "Breite Blattpaare" }, ["crest-leaves", "top-leaves", "low-leaves", "skirt-leaves"]), ["crest-leaves", "top-leaves", "low-leaves", "skirt-leaves"]),
    { id: "shade-leaves", title: { en: "Shade leaves of the inner mound", de: "Schattenlaub im Inneren des Hügels" }, materials: ["hydrangea-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "heads", title: { en: "Flower heads", de: "Blütenbälle" }, materials: ["hydrangea-sepal"], ids: ["head-"], regions: ["flowers"], pivot: "centre" },
    { id: "florets", title: { en: "Florets of the heads in the light", de: "Blüten der Bälle im Licht" }, materials: ["hydrangea-sepal"], ids: ["floret-"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { ...leafless, heads: look([0.9, 0.7], 0.84, "hydrangea-head-dry"), florets: look([0.9, 0.7], 0.84, "hydrangea-head-dry-lit") }, { canes: look(1), buds: look(1, [1, 1.25]), heads: look([0.9, 0.7], 0.84, "hydrangea-head-dry"), litter: look([1, 0.3]) }, { en: "Bare pale brown canes with fat green buds; last year's heads stand on as dry, papery tan balls.", de: "Kahle hellbraune Ruten mit dicken grünen Knospen; die Bälle des Vorjahrs stehen als trockene, papierne, lohfarbene Kugeln." }),
    stage(plant, "leaf-out", { "crest-leaves": look([0, 0.4, 1], [0.25, 0.4, 0.62], ["hydrangea-leaf-young", "hydrangea-leaf-fresh"]), "top-leaves": look([0, 0.6, 1], [0.25, 0.4, 0.62], ["hydrangea-leaf-young", "hydrangea-leaf-fresh"]), "low-leaves": look([0, 0.7, 1], [0.25, 0.4, 0.62], ["hydrangea-leaf-young", "hydrangea-leaf-fresh"]), "skirt-leaves": look([0, 0.5, 1], [0.25, 0.4, 0.62], ["hydrangea-leaf-young", "hydrangea-leaf-fresh"]), "shade-leaves": look([0, 0.6, 1], [0.25, 0.4, 0.62], ["hydrangea-leaf-young", "hydrangea-leaf-fresh"]), heads: look([0.7, 0.2, 0], 0.84, "hydrangea-head-dry"), florets: look([0.7, 0.2, 0], 0.84, "hydrangea-head-dry-lit") }, { canes: look(1), buds: look([1, 0.3, 0], [1.25, 1.6]), heads: look([0.7, 0.2, 0], 0.84, "hydrangea-head-dry"), "leaf-pairs": look([0, 0.8, 1], [0.2, 0.55], ["hydrangea-leaf-young", "hydrangea-leaf-fresh"]), litter: look([0.3, 0]) }, { en: "Pairs of bright green toothed leaves unfold along the canes, small at first; the mound stays open and the canes show, the old heads drop.", de: "Paare hellgrüner, gezähnter Blätter entfalten sich entlang der Ruten, anfangs klein; der Hügel bleibt offen und die Ruten sind zu sehen, die alten Bälle fallen ab." }),
    stage(plant, "full-leaf", { "crest-leaves": look(1, [0.62, 0.85, 1, 1], ["hydrangea-leaf-fresh", "hydrangea-leaf-lit"]), "top-leaves": look(1, [0.62, 0.85, 1, 1], ["hydrangea-leaf-young", "hydrangea-leaf-mid"]), "low-leaves": look(1, [0.62, 0.85, 1, 1], ["hydrangea-leaf-young", "hydrangea-leaf-lit"]), "skirt-leaves": look(1, [0.62, 0.85, 1, 1], ["hydrangea-leaf-fresh", "hydrangea-leaf-sun"]), "shade-leaves": look(1, [0.62, 0.85, 1, 1], ["hydrangea-leaf-fresh", "hydrangea-leaf-shade"]), heads: look([0, 0.6, 1, 1], [0.44, 0.5, 0.56, 0.62], ["hydrangea-head-green", "hydrangea-head-turning"]), florets: look([0, 0.6, 1, 1], [0.44, 0.5, 0.56, 0.62], ["hydrangea-head-green-lit", "hydrangea-head-turning-lit"]) }, { canes: look(1), heads: look([0, 0.6, 1, 1], [0.44, 0.5, 0.56, 0.62], ["hydrangea-head-green", "hydrangea-head-turning"]), "leaf-pairs": look([1, 1, 0.6, 0.3], [0.55, 0.85, 1, 1], ["hydrangea-leaf-fresh", "hydrangea-leaf-sun"]) }, { en: "The leaves reach full size and the mound closes lobe by lobe into broad glossy foliage; flat green bud heads come at the tips and pale as their sepals spread.", de: "Die Blätter erreichen ihre volle Größe und der Hügel schließt sich Ballen für Ballen zu breitem, glänzendem Laub; an den Spitzen erscheinen flache grüne Knospenstände, die aufhellen, wenn sich ihre Kelchblätter spreizen." }),
    stage(plant, "flowering", { ...leafy, heads: look(1, [0.6, 0.9, 1, 1], ["hydrangea-head-turning", "hydrangea-sepal"]), florets: look(1, [0.6, 0.9, 1, 1], ["hydrangea-head-turning-lit", "hydrangea-sepal-lit"]) }, { canes: look(1), heads: look(1, [0.6, 0.9, 1, 1], ["hydrangea-head-turning", "hydrangea-sepal"]), "leaf-pairs": look(0.3, 1, "hydrangea-leaf-sun") }, { en: "The authored shrub: ball-shaped heads of blue sterile flowers top the dark green mound.", de: "Der gezeichnete Strauch: kugelige Bälle blauer Schaublüten krönen den dunkelgrünen Hügel." }),
    stage(plant, "fading", { ...leafy, heads: look(1, 1, ["hydrangea-sepal", "hydrangea-head-greenish", "hydrangea-head-antique"]), florets: look(1, 1, ["hydrangea-sepal-lit", "hydrangea-head-greenish-lit", "hydrangea-head-antique-lit"]) }, { canes: look(1), heads: look(1, 1, ["hydrangea-sepal", "hydrangea-head-greenish", "hydrangea-head-antique"]), "leaf-pairs": look(0.3, 1, "hydrangea-leaf-sun"), buds: look([0, 0.6], [0.5, 0.8]) }, { en: "The heads fade to greenish antique tones flushed wine red; the leaves stay green.", de: "Die Bälle verblassen zu grünlichen Antiktönen mit weinrotem Hauch; das Laub bleibt grün." }),
    stage(plant, "autumn-colour", { "crest-leaves": look(1, 1, ["hydrangea-leaf-lit", "hydrangea-leaf-lime", "hydrangea-leaf-yellow", "hydrangea-leaf-yellow", "hydrangea-leaf-purple"]), "top-leaves": look(1, 1, ["hydrangea-leaf-mid", "hydrangea-leaf-fresh", "hydrangea-leaf-lime", "hydrangea-leaf-yellow"]), "low-leaves": look(1, 1, ["hydrangea-leaf-lit", "hydrangea-leaf-lime", "hydrangea-leaf-yellow", "hydrangea-leaf-purple", "hydrangea-leaf-wine"]), "skirt-leaves": look(1, 1, ["hydrangea-leaf-sun", "hydrangea-leaf-sun", "hydrangea-leaf-fresh", "hydrangea-leaf-lime"]), "shade-leaves":look(1, 1, ["hydrangea-leaf-shade", "hydrangea-leaf-shade", "hydrangea-leaf-fresh", "hydrangea-leaf-lime"]), heads: look(1, [1, 0.92], ["hydrangea-head-antique", "hydrangea-head-brown"]), florets: look(1, [1, 0.92], ["hydrangea-head-antique-lit", "hydrangea-head-brown-lit"]) }, { canes: look(1), heads: look(1, [1, 0.92], ["hydrangea-head-antique", "hydrangea-head-brown"]), "leaf-pairs": look([0.3, 0.8], 1, ["hydrangea-leaf-sun", "hydrangea-leaf-lime", "hydrangea-leaf-yellow"]), buds: look([0.6, 1], [0.8, 1]), litter: look([0, 0.2]) }, { en: "Pale yellow leaves, patched reddish purple where the sun reaches, still greenish low in the skirt; the heads dry to brown.", de: "Blassgelbes Laub, in der Sonne rötlich-purpurn gefleckt, unten im Saum noch grünlich; die Bälle trocknen braun ein." }),
    stage(plant, "leaf-fall", { "crest-leaves": look([1, 0.7, 0.35, 0.1, 0], [1, 0.96, 0.9, 0.85], ["hydrangea-leaf-purple", "hydrangea-leaf-black"]), "top-leaves": look([1, 0.8, 0.5, 0.15, 0], [1, 0.96, 0.9, 0.85], ["hydrangea-leaf-yellow", "hydrangea-leaf-black"]), "low-leaves": look([1, 0.75, 0.4, 0.1, 0], [1, 0.96, 0.9, 0.85], ["hydrangea-leaf-wine", "hydrangea-leaf-black"]), "skirt-leaves": look([1, 0.85, 0.6, 0.2, 0], [1, 0.96, 0.9, 0.85], ["hydrangea-leaf-lime", "hydrangea-leaf-yellow"]), "shade-leaves": look([1, 0.7, 0.3, 0], [1, 0.96, 0.9, 0.85], "hydrangea-leaf-lime"), heads: look([1, 0.9], [0.92, 0.84], ["hydrangea-head-brown", "hydrangea-head-dry"]), florets: look([1, 0.9], [0.92, 0.84], ["hydrangea-head-brown-lit", "hydrangea-head-dry-lit"]) }, { canes: look(1), heads: look([1, 0.9], [0.92, 0.84], ["hydrangea-head-brown", "hydrangea-head-dry"]), "leaf-pairs": look([0.8, 0.8, 0.7, 0.4, 0], [1, 0.9, 0.8, 0.7], ["hydrangea-leaf-yellow", "hydrangea-leaf-black"]), buds: look(1), litter: look([0.2, 0.5, 0.9, 1]) }, { en: "After the first cold nights the leaves hang limp and blackened and drop, lobe after lobe; single pairs hold on along the canes, the brown balls stay.", de: "Nach den ersten kalten Nächten hängen die Blätter schlaff und geschwärzt und fallen, Ballen um Ballen; einzelne Paare halten sich an den Ruten, die braunen Bälle bleiben." }),
  ],
  weather: {
    snow: { tissues: { "crest-leaves": { share: 1, size: 1, material: "hydrangea-snow" }, "top-leaves": { share: 1, size: 1, material: "hydrangea-snow" }, heads: { share: 1, size: 1.06, material: "hydrangea-snow" }, florets: { share: 1, size: 1.06, material: "hydrangea-snow" } }, parts: ["snow"], looks: { heads: { share: 1, size: 1.06, material: "hydrangea-snow" } }, notes: { en: "Every dry head carries a cap of snow; ridges lie on the leaning canes.", de: "Jeder trockene Ball trägt eine Schneehaube; auf den geneigten Ruten liegen Grate." } },
    drought: { tissues: { "crest-leaves": { share: 1, size: 0.86, material: "hydrangea-leaf-dry" }, "top-leaves": { share: 1, size: 0.86, material: "hydrangea-leaf-dry" }, "low-leaves": { share: 1, size: 0.86, material: "hydrangea-leaf-dry" }, "skirt-leaves": { share: 1, size: 0.84, material: "hydrangea-leaf-scorched" }, "shade-leaves": { share: 0.7, size: 0.9 }, heads: { share: 1, size: 0.9, material: "hydrangea-head-limp" }, florets: { share: 1, size: 0.9, material: "hydrangea-head-limp" } }, parts: [], looks: { heads: { share: 1, size: 0.9, material: "hydrangea-head-limp" } }, notes: { en: "It wilts within hours in dry heat: leaves and heads hang limp and grey, the lower leaves scorch and drop.", de: "Sie welkt in trockener Hitze binnen Stunden: Laub und Bälle hängen schlaff und grau, die unteren Blätter versengen und fallen." } },
    frost: { tissues: { heads: { share: 0.45, size: 0.9, material: "hydrangea-head-frost" }, florets: { share: 0.45, size: 0.9, material: "hydrangea-head-frost" }, "crest-leaves": { share: 1, size: 0.92, material: "hydrangea-leaf-frost" }, "top-leaves": { share: 1, size: 0.96 } }, parts: [], looks: { heads: { share: 0.45, size: 0.9, material: "hydrangea-head-frost" } }, notes: { en: "Late frost kills the flower buds on the old wood and blackens the soft leaves: half the heads never come, the rest brown.", de: "Spätfrost tötet die Blütenknospen am alten Holz und schwärzt das weiche Laub: die Hälfte der Bälle bleibt aus, der Rest bräunt." } },
  },
  swatches: keepSwatches("hydrangea", swatchTable({
    "hydrangea-head-dry-lit": ["yellow-ochre-pale", "hull-lift", "cream", "tone-light", "mustard"],
    "hydrangea-sepal-lit": ["ultramarine-pale", "cyan", "sky", "white", "burnt-orange"],
    "hydrangea-head-antique-lit": ["neutral-tint-pale", "hull-lift", "cream", "tone-light", "burnt-orange-flat"],
    "hydrangea-head-brown-lit": ["burnt-sienna", "hull", "shade", "tone-dark", "brown-black"],
    "hydrangea-head-turning-lit": ["ultramarine-pale", "holo", "cream", "white", "cream"],
    "hydrangea-head-greenish-lit": ["sap-green-pale", "holo", "cream", "tone-light", "cream"],
    "hydrangea-head-green-lit": ["sap-green-pale", "holo", "grass", "white", "mustard"],
    "hydrangea-leaf-lit": ["sap-green-pale", "holo", "grass", "white", "teal"],
    "hydrangea-leaf-mid": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "hydrangea-bark": ["yellow-ochre-pale", "hull-lift", "shade", "tone-light", "mustard"],
    "hydrangea-wood": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "hydrangea-leaf-sun": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "hydrangea-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "hydrangea-sepal": ["ultramarine-pale", "cyan", "sky", "white", "burnt-orange"],
    "hydrangea-bud": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "hydrangea-head-green": ["sap-green-pale", "holo", "grass", "white", "mustard"],
    "hydrangea-head-turning": ["ultramarine-pale", "holo", "cream", "white", "cream"],
    "hydrangea-leaf-wine": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange-flat"],
    "hydrangea-leaf-lime": ["sap-green-pale", "glow", "sunflower", "tone-light", "mustard"],
    "hydrangea-leaf-scorched": ["yellow-ochre", "hull", "shade", "tone-dark", "mustard-flat"],
    "hydrangea-head-greenish": ["sap-green-pale", "holo", "cream", "tone-light", "cream"],
    "hydrangea-head-antique": ["neutral-tint-pale", "hull-lift", "cream", "tone-light", "burnt-orange-flat"],
    "hydrangea-head-brown": ["burnt-sienna", "hull", "shade", "tone-dark", "brown-black"],
    "hydrangea-head-dry": ["yellow-ochre-pale", "hull-lift", "cream", "tone-light", "mustard"],
    "hydrangea-head-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "hydrangea-head-limp": ["neutral-tint-pale", "hull", "cream", "tone-light", "cream"],
    "hydrangea-leaf-young": ["sap-green-pale", "cyan", "grass", "white", "mustard"],
    "hydrangea-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "hydrangea-leaf-yellow": ["yellow-ochre-pale", "glow", "sunflower", "tone-light", "mustard"],
    "hydrangea-leaf-purple": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "hydrangea-leaf-black": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "hydrangea-leaf-frost": ["sepia", "hull-deep", "shade", "tone-dark", "brown-black"],
    "hydrangea-leaf-dry": ["yellow-ochre", "hull", "sunflower", "tone-light", "mustard-flat"],
    "hydrangea-litter": ["sepia", "hull-deep", "shade", "tone-dark", "brown-black"],
    "hydrangea-snow": ["paper", "glow", "cream", "white", "cream"],
  })),
};

console.log("grown", SCALES.map((s) => `${s}: ${grown[s].length} + ${stalked[s].length}`).join(", "));
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

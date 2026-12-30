/** 🌰️ The seasons of the horse chestnut (Aesculus hippocastanum): `node horse-chestnut.ts [out.json]` writes `🗂️catalog/🌳️vegetation/horse-chestnut/🍂️season/🔣️.json`.
 *
 * Winter habit: few, very stout shoots in opposite pairs, swept up at the ends, each closed by one large sticky red-brown bud; limp young leaves that hang like folded umbrellas; upright white candles on the shoot ends; spiny husks, conkers on the ground; early yellow and rust brown, the lower crown first.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — tube wood, spindles, swatch table
 * @see https://en.wikipedia.org/wiki/Aesculus_hippocastanum — buds, panicles, fruit
 * @see https://www.woodlandtrust.org.uk/trees-woods-and-wildlife/british-trees/a-z-of-british-trees/horse-chestnut/ — twigs, buds, leaf scars
 * @see https://en.wikipedia.org/wiki/Horse-chestnut_leaf_miner — browning from the lower crown in summer
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blossom, buds, census, depthIn, ends, exit, fruit, leaves, len, litter, look, mix, mul, nodes, outline, outward, part, rnd, SCALES, smooth, snow, square, stage, sub, take, tint, tips, turn, twigSolids, unit, UP, writeSeason, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";
import { carriers, drifts, hullSites, rooted, withStyles, zoned } from "../f01/lib.ts";
import { readTubes, spindles, swatchTable } from "./lib.ts";

const plant = readTubes("horse-chestnut");

const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("tw-");
const leafMass = (m: { readonly material: string }): boolean => m.material.startsWith("chestnut-leaf");
const TIP_M: Record<Scale, number> = { 50: 0.009, 100: 0.01, 200: 0.02, 500: 0.05 };

/** 🕎️ One branch a straight shoot of the asset: from its foot on the limb through the centre of its leaf mass and on to the surface of the mass, turning outwards and up, bent by its own chance and tapered to a stout end. */
function swept(scale: Scale): Twig[] {
  const level = plant.levels[scale];
  return level.wood.filter((w) => !limbs(w)).map((w): Twig => {
    const [foot, heart] = [w.path[0]!, w.path[w.path.length - 1]!];
    const run = sub(heart, foot);
    const d = unit(run);
    const mass = level.masses.reduce((best, m) => (depthIn(m, heart) < depthIn(best, heart) ? m : best));
    const up = unit(add(add(mul(d, 0.45), mul(outward(plant, heart), 0.35)), mul(UP, 0.75)));
    const reach = Math.min(1.7, Math.max(0.5, exit(mass, heart, up, 1.07)));
    const side = turn(square(d, UP), d, rnd(`${w.id}/side`) * 6.283);
    const bow = len(run) * (0.05 + 0.05 * rnd(`${w.id}/bow`));
    const points: Vec[] = [foot, add(add(foot, mul(run, 0.35)), mul(side, bow)), add(add(foot, mul(run, 0.7)), mul(side, bow * 0.8)), heart, add(add(heart, mul(up, reach * 0.5)), mul(d, reach * 0.12)), add(heart, mul(unit(add(up, mul(UP, 0.35))), reach))];
    const r0 = Math.max(TIP_M[scale] * 1.5, Math.min(0.034, 0.014 + 0.0045 * (len(run) + reach)));
    const line = smooth(points, points.map((_, i) => r0 + (TIP_M[scale] - r0) * (i / (points.length - 1)) ** 0.8), 6);
    return { key: `swept/${w.id}`, bone: w.bone, order: 1, path: line.path, radii: line.values, lengthM: line.path.slice(1).reduce((sum, p, i) => sum + len(sub(p, line.path[i]!)), 0) };
  });
}
const sprung = Object.fromEntries(SCALES.map((s) => [s, swept(s)])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood.filter(limbs), ...sprung[s]], { seed: "chestnut-carrier", deeper: 0.42, tipRadiusM: TIP_M[s], pick: leafMass })])])) as unknown as Record<Scale, Twig[]>;
const forked = {
  50: ends(plant, 50, grown[50], { seed: "conker", phyllotaxis: "opposite", nodes: 1, everyM: 0.5, angleDeg: 50, lengthM: 0.5, radiusM: 0.0085, lift: 0.55, keep: 0.5 }),
  100: ends(plant, 100, grown[100], { seed: "conker", phyllotaxis: "opposite", nodes: 1, everyM: 0.6, angleDeg: 50, lengthM: 0.6, radiusM: 0.009, lift: 0.55, keep: 0.3 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "chestnut-bark-young", tone: 0.36, prefix: "twig" };
const sticky = { material: "chestnut-bud", tone: 0.22 };
const white = { material: "chestnut-candle", tone: 0.93 };
const young = { material: "chestnut-leaf-young", tone: 0.7 };
const husk = { material: "chestnut-husk", tone: 0.6 };
const conker = { material: "chestnut-conker", tone: 0.25 };
const fallen = { material: "chestnut-litter", tone: 0.5 };
const snowy = { material: "chestnut-snow", tone: 0.96 };

const ending = (s: Scale): Site[] => tips(plant, twigs[s]);
const candleSites = (s: Scale, count: number): Site[] => take(ending(s), count, "chance", { least: 0.3, seed: "candle" });
const pairs = (s: Scale, everyM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "opposite", angleDeg: 50, lastM: 0.7, from: 0.3, to: 0.9 }).filter((site) => site.key.endsWith(".0"));
const hand = outline({ kind: "palmate", lengthM: 0.27, widthM: 0.3, lobes: 7, depth: 0.9, stalk: 0.22 });
const handCoarse = outline({ kind: "palmate", lengthM: 0.26, widthM: 0.3, lobes: 5, depth: 0.85, stalk: 0.2 });
const tiered: readonly (readonly [number, number])[] = [[0, 0], [0.04, 0.3], [0.14, 1], [0.2, 0.72], [0.3, 0.92], [0.37, 0.62], [0.47, 0.76], [0.54, 0.5], [0.64, 0.6], [0.71, 0.36], [0.82, 0.4], [0.9, 0.2], [1, 0]];
const cone: readonly (readonly [number, number])[] = [[0, 0], [0.05, 0.5], [0.18, 1], [0.5, 0.72], [0.8, 0.4], [1, 0]];
const hanging = (sites: readonly Site[]): Site[] => sites.map((site) => ({ ...site, out: unit(mix(site.out, [site.out[0], -0.6, site.out[2]], 0.5)) }));

const handSites = take(ending(50), 190, "chance", { least: 0.2, seed: "hand" });

const parts = [
  part("twigs", { en: "Stout shoots in opposite pairs, swept up at the ends", de: "Dicke, gegenständige Triebe mit aufgebogenen Enden" }, "base", 420, {
    50: twigSolids(plant, twigs[50], wood),
    100: twigSolids(plant, twigs[100], wood),
    200: twigSolids(plant, twigs[200], wood),
    500: twigSolids(plant, twigs[500], wood),
  }, { en: "1:50: one swept branch into every leaf mass, running on to its surface and turned up, ending 18 mm thick as in the tree, and an opposite pair of side shoots near every second end; 1:100: the same branches with 20 mm ends and a pair near every third end; 1:200: the branches alone with 40 mm ends; 1:500: the branches of the coarser masses with 100 mm ends, which close the outline of the bare crown.", de: "1:50: ein geschwungener Ast in jede Laubmasse, der bis zu ihrer Oberfläche weiterläuft und sich aufrichtet, wie am Baum 18 mm dick endend, dazu nahe jedem zweiten Ende ein gegenständiges Paar Seitentriebe; 1:100: dieselben Äste mit 20-mm-Enden und einem Paar nahe jedem dritten Ende; 1:200: nur die Äste mit 40-mm-Enden; 1:500: die Äste der gröberen Massen mit 100-mm-Enden, die den Umriss der kahlen Krone schliessen." }, "limb-bark"),
  part("buds", { en: "Large sticky red-brown buds", de: "Grosse, klebrige rotbraune Knospen" }, "base", 1.2, {
    50: [...buds(plant, 50, take(ending(50), 180, "exposure"), { ...sticky, prefix: "bud", lengthM: 0.03, widthM: 0.016 }), ...buds(plant, 50, take(pairs(50, 0.22), 40, "chance", { seed: "side" }), { ...sticky, prefix: "side-bud", lengthM: 0.013, widthM: 0.009, across: true })],
    100: buds(plant, 100, take(ending(100), 170, "exposure"), { ...sticky, prefix: "bud", lengthM: 0.034, widthM: 0.018 }),
  }, { en: "1:50: the end bud of every shoot at 30 by 16 mm and opposite side buds of 13 mm as pairs along the outer 70 cm; 1:100: end buds alone, 34 mm long and raised to the printable 20 mm width; 1:200 and 1:500: below the printable feature.", de: "1:50: die Endknospe jedes Triebs mit 30 auf 16 mm und gegenständige Seitenknospen von 13 mm als Paare entlang der äusseren 70 cm; 1:100: nur Endknospen, 34 mm lang und auf die druckbare Breite von 20 mm angehoben; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("young-leaves", { en: "Limp young leaves hanging from the shoot ends", de: "Schlaff hängende junge Blätter an den Triebenden" }, "base", 60, {
    50: [...blossom(plant, 50, handSites, { ...young, prefix: "umbrella", form: "mass", flowerM: 0.34, lengthM: 0.52, widthM: 0.34, hang: 0.85 }), ...leaves(plant, 50, handSites, { ...young, prefix: "hand", blade: hand, count: 5, stepDeg: 137.5, spreadDeg: 34, droop: 0.86 })],
    100: leaves(plant, 100, take(ending(100), 90, "exposure"), { ...young, prefix: "hand", blade: handCoarse, count: 2, spreadDeg: 32, droop: 0.86 }),
    200: blossom(plant, 200, take(ending(200), 64, "exposure"), { ...young, prefix: "hand", form: "mass", flowerM: 0.3, lengthM: 0.44, widthM: 0.3, hang: 0.85 }),
    500: blossom(plant, 500, take(ending(500), 160, "chance", { seed: "hand" }), { ...young, prefix: "hand", form: "mass", flowerM: 0.6, lengthM: 0.95, widthM: 0.6, hang: 0.85 }),
  }, { en: "1:50: at 190 shoot ends five seven-fingered leaves of 27 cm hanging like a folded umbrella about a hanging body of 52 by 34 cm that stands for the limp leaflets between them (one organ); 1:100: one pair of five-fingered leaves of 26 cm; 1:200: one hanging mass of 44 cm a shoot end; 1:500: one hanging mass of 95 cm at every shoot end.", de: "1:50: an 190 Triebenden fünf siebenfingrige Blätter von 27 cm, hängend wie ein zugeklappter Schirm, um einen hängenden Körper von 52 auf 34 cm, der für die schlaffen Fiedern dazwischen steht (ein Organ); 1:100: ein Paar fünffingriger Blätter von 26 cm; 1:200: eine hängende Masse von 44 cm je Triebende; 1:500: eine hängende Masse von 95 cm an jedem Triebende." }, "leaf-sun"),
  part("candles", { en: "Upright flower candles on the shoot ends", de: "Aufrechte Blütenkerzen auf den Triebenden" }, "base", 40, {
    50: spindles(plant, candleSites(50, 120), { ...white, prefix: "spire", lengthM: 0.34, widthM: 0.14, upright: 0.8, profile: tiered, vary: 0.18 }),
    100: spindles(plant, candleSites(100, 80), { ...white, prefix: "spire", lengthM: 0.3, widthM: 0.13, upright: 0.8, profile: cone, vary: 0.18 }),
    200: spindles(plant, candleSites(200, 50), { ...white, prefix: "spire", lengthM: 0.42, widthM: 0.19, upright: 0.85, profile: cone, vary: 0.15 }),
    500: spindles(plant, candleSites(500, 24), { ...white, prefix: "spire", lengthM: 0.7, widthM: 0.32, upright: 0.9, profile: cone }),
  }, { en: "1:50: a cone of 34 by 14 cm (30 cm in the tree) with six tiers of flowers on 120 shoot ends, turned to the sky; 1:100: plain cones of 30 cm on 80 ends; 1:200: 50 cones drawn 42 cm; 1:500: 24 cones drawn 70 cm, the white specks that make the tree in May.", de: "1:50: ein Kegel von 34 auf 14 cm (am Baum 30 cm) mit sechs Blütenetagen auf 120 Triebenden, zum Himmel gerichtet; 1:100: glatte Kegel von 30 cm auf 80 Enden; 1:200: 50 Kegel, 42 cm gezeichnet; 1:500: 24 Kegel, 70 cm gezeichnet, die weissen Tupfen, die den Baum im Mai ausmachen." }, "flower-candles"),
  part("crown-candles", { en: "Flower candles on the face of the crown", de: "Blütenkerzen auf der Kronenoberfläche" }, "base", 60, {
    50: spindles(plant, take(hullSites(plant, 50, { seed: "candle", each: 3, sinkM: 0.08, pick: leafMass }), 260, "chance", { seed: "crown-candle" }), { ...white, prefix: "crown-spire", lengthM: 0.38, widthM: 0.16, upright: 0.75, profile: tiered, vary: 0.18 }),
    100: spindles(plant, take(hullSites(plant, 100, { seed: "candle", each: 2, sinkM: 0.08, pick: leafMass }), 150, "chance", { seed: "crown-candle" }), { ...white, prefix: "crown-spire", lengthM: 0.38, widthM: 0.17, upright: 0.75, profile: cone, vary: 0.18 }),
    200: spindles(plant, take(hullSites(plant, 200, { seed: "candle", each: 2, sinkM: 0.1, pick: leafMass }), 90, "chance", { seed: "crown-candle" }), { ...white, prefix: "crown-spire", lengthM: 0.46, widthM: 0.2, upright: 0.8, profile: cone, vary: 0.15 }),
    500: spindles(plant, take(hullSites(plant, 500, { seed: "candle", each: 2, sinkM: 0.15, pick: leafMass }), 40, "chance", { seed: "crown-candle" }), { ...white, prefix: "crown-spire", lengthM: 0.75, widthM: 0.34, upright: 0.85, profile: cone }),
  }, { en: "The candles as the eye meets them: standing on the outer surface of the leaf masses, where no other mass covers them, and shown once the masses have their full size. 1:50: up to 260 tiered cones of 38 by 16 cm (30 cm in the tree, drawn larger so that the white reads on the green); 1:100: 150 plain cones; 1:200: 90 cones drawn 46 cm; 1:500: 40 cones drawn 75 cm.", de: "Die Kerzen, wie das Auge sie trifft: auf der Aussenfläche der Laubmassen stehend, wo keine andere Masse sie verdeckt, und gezeigt, sobald die Massen ihre volle Grösse haben. 1:50: bis zu 260 gestufte Kegel von 38 auf 16 cm (am Baum 30 cm, grösser gezeichnet, damit das Weiss auf dem Grün lesbar ist); 1:100: 150 glatte Kegel; 1:200: 90 Kegel, 46 cm gezeichnet; 1:500: 40 Kegel, 75 cm gezeichnet." }, "flower-candles"),
  part("husks", { en: "Spiny green husks", de: "Stachelige grüne Fruchthüllen" }, "base", 30, {
    50: fruit(plant, 50, hanging(take(candleSites(50, 120), 90, "chance", { seed: "husk" })), { ...husk, prefix: "husk", form: "pome", sizeM: 0.058, widthM: 0.055, count: 2, stalkM: 0.012, hang: 0.55, spreadDeg: 40 }),
    100: fruit(plant, 100, hanging(take(candleSites(100, 80), 50, "chance", { seed: "husk" })), { ...husk, prefix: "husk", form: "pome", sizeM: 0.065, widthM: 0.06, count: 2, stalkM: 0.012, hang: 0.55, spreadDeg: 40 }),
    200: fruit(plant, 200, hanging(take(candleSites(200, 50), 30, "chance", { seed: "husk" })), { ...husk, prefix: "husk", form: "mass", sizeM: 0.1, widthM: 0.09, stalkM: 0, hang: 0.55 }),
  }, { en: "1:50: two husks of 5.8 cm on 90 of the shoot ends that flowered; 1:100: two husks of 6.5 cm on 50 ends; 1:200: one ball of 10 cm on 30 ends; 1:500: below the printable feature.", de: "1:50: zwei Hüllen von 5,8 cm an 90 der Triebenden, die geblüht haben; 1:100: zwei Hüllen von 6,5 cm an 50 Enden; 1:200: eine Kugel von 10 cm an 30 Enden; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("conkers", { en: "Conkers on the ground", de: "Kastanien am Boden" }, "centre", 25, {
    50: litter(plant, 50, { ...conker, prefix: "conker", radiusM: 8.6, rings: 26, leafM: 0.036, widthM: 0.034, thicknessM: 0.028, density: 0.1 }),
    100: litter(plant, 100, { ...conker, prefix: "conker", radiusM: 8.6, rings: 16, leafM: 0.04, widthM: 0.038, thicknessM: 0.03, density: 0.07 }),
    200: litter(plant, 200, { ...conker, prefix: "conker", radiusM: 8.4, rings: 9, leafM: 0.05, widthM: 0.05, thicknessM: 0.04, density: 0.05 }),
  }, { en: "1:50: conkers of 3.6 cm in 78 loose groups under the crown; 1:100: 48 groups of 4 cm; 1:200: nine rings drawn 5 cm; 1:500: below the printable feature.", de: "1:50: Kastanien von 3,6 cm in 78 lockeren Gruppen unter der Krone; 1:100: 48 Gruppen mit 4 cm; 1:200: neun Ringe, 5 cm gezeichnet; 1:500: unter der druckbaren Grösse." }),
  part("litter", { en: "Fallen brown leaflets under the crown", de: "Abgefallene braune Fiederblätter unter der Krone" }, "centre", 45, {
    50: [...litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 10, rings: 40, leafM: 0.19, widthM: 0.075, density: 0.5 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 9.4, count: 36, sizeM: 1.3, heightM: 0.08 })],
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 10, rings: 24, leafM: 0.22, widthM: 0.09, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 8.6, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 9, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 120 groups of leaflets of 19 by 7.5 cm and 36 drifts up to 1.3 m across and 8 cm high, which carry the litter in the elevations; 1:100: 72 groups of leaflets of 22 by 9 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 120 Gruppen aus Fiederblättern von 19 auf 7,5 cm und 36 bis 1,3 m breite, 8 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 72 Gruppen mit 22 auf 9 cm; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 420, {
    50: snow(plant, 50, { ...snowy, prefix: "snow", on: [...plant.levels[50].wood.filter(limbs), ...grown[50]], depthM: 0.06, minRadiusM: 0.016 }),
    100: snow(plant, 100, { ...snowy, prefix: "snow", on: [...plant.levels[100].wood.filter(limbs), ...grown[100]], depthM: 0.07, minRadiusM: 0.02 }),
    200: snow(plant, 200, { ...snowy, prefix: "snow", on: [...plant.levels[200].wood.filter(limbs), ...grown[200]], depthM: 0.08, minRadiusM: 0.035 }),
    500: snow(plant, 500, { ...snowy, prefix: "snow", on: [...plant.levels[500].wood.filter(limbs), ...grown[500]], depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 6 cm on every stretch of limb and branch from 32 mm that rises less than 50 degrees; 1:100: on wood from 40 mm; 1:200: from 70 mm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 6 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 32 mm, der flacher als 50 Grad steigt; 1:100: auf Holz ab 40 mm; 1:200: ab 70 mm; 1:500: auf den Ästen ab 12 cm." }),
];

const sunZones = zoned(plant, { id: "leaves", title: { en: "Sun leaf masses", de: "Sonnenlaub-Massen" }, material: "chestnut-leaf-sun" }, [{ id: "top", title: { en: "upper and outer crown", de: "obere und äussere Krone" }, share: 0.34 }, { id: "mid", title: { en: "middle crown", de: "mittlere Krone" }, share: 0.33 }, { id: "low", title: { en: "lower and inner crown, which browns first", de: "untere und innere Krone, die zuerst bräunt" }, share: 0.33 }], 0.35);
const LEAVES = ["leaves-low", "leaves-mid", "leaves-top", "shade-leaves"] as const;
const crown = (looks: readonly [ReturnType<typeof look>, ReturnType<typeof look>, ReturnType<typeof look>, ReturnType<typeof look>]) => ({ ...Object.fromEntries(LEAVES.map((id, i) => [id, looks[i]!])), "asset-candles": look(0), sticks: look(0) });
const all = (l: ReturnType<typeof look>) => crown([l, l, l, l]);
const bare = all(look(0));

/** 🍂️ The stations of the chestnut's early autumn: summer green, dulled green, yellowing from the margins, yellow, rusting, rust brown; the low and inner crown runs ahead. */
const S = "chestnut-leaf-summer", M = "chestnut-leaf-mined", V = "chestnut-leaf-turning", Y = "chestnut-leaf-yellow", A = "chestnut-leaf-tan", R = "chestnut-leaf-rust";
const season: Season = {
  asset: "horse-chestnut",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs and branches of the asset into its leaf masses and tuned by eye against descriptions of Aesculus hippocastanum in winter, leaf-out, flower, fruit and autumn (sources in the ticket report). The straight shoots and the candles of the asset are replaced by grown shoots and candles on their ends.", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen und Zweigen des Assets in seine Laubmassen gewachsen und nach Augenmass an Beschreibungen von Aesculus hippocastanum im Winter, im Austrieb, in Blüte, Frucht und Herbst abgestimmt (Quellen im Ticketbericht). Die geraden Triebe und die Kerzen des Assets sind durch gewachsene Triebe und Kerzen auf deren Enden ersetzt." } },
  poses: { "candle-bloom": { en: "Calm", de: "Windstill" }, "summer-breeze": { en: "Breeze", de: "Brise" }, gale: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature open-grown horse chestnut (Aesculus hippocastanum) of about 24 m: a short massive stem and a broad domed crown of heavy ascending limbs whose lowest ones sweep down and turn up again at their tips, with very stout shoots, large sticky buds and large palmate leaves.", de: "Eine ausgewachsene, frei stehende Rosskastanie (Aesculus hippocastanum) von etwa 24 m: ein kurzer, mächtiger Stamm und eine breite, gewölbte Krone aus schweren, aufstrebenden Ästen, deren unterste abwärts schwingen und sich an den Spitzen wieder aufrichten, mit sehr dicken Trieben, grossen klebrigen Knospen und grossen handförmigen Blättern." },
  materials: [
    tint("chestnut-bud", { en: "Glossy red-brown, sticky bud scales", de: "Glänzend rotbraune, klebrige Knospenschuppen" }, "#5e3324"),
    tint("chestnut-bud-burst", { en: "Bursting buds with pale woolly tips", de: "Aufbrechende Knospen mit hellen, wolligen Spitzen" }, "#9b8558"),
    tint("chestnut-leaf-young", { en: "Woolly light-green unfolding leaves", de: "Wollige, hellgrüne austreibende Blätter" }, "#a8b566"),
    tint("chestnut-leaf-fresh", { en: "Fresh spring green", de: "Frisches Frühlingsgrün" }, "#7c9f47"),
    tint("chestnut-leaf-summer", { en: "Dark summer green", de: "Dunkles Sommergrün" }, "#3f662f"),
    tint("chestnut-leaf-mined", { en: "Dulled late-summer leaves", de: "Stumpf gewordenes Spätsommerlaub" }, "#5f7636"),
    tint("chestnut-leaf-turning", { en: "Leaflets yellowing from the margins", de: "Von den Rändern her vergilbende Fiederblätter" }, "#8d9d3c"),
    tint("chestnut-leaf-yellow", { en: "Yellow autumn leaflets", de: "Gelbe Herbstblätter" }, "#c8a840"),
    tint("chestnut-leaf-tan", { en: "Leaflets rusting from the margins, yellow left in the middle", de: "Von den Rändern her rostende Fiederblätter, in der Mitte noch gelb" }, "#b07e36"),
    tint("chestnut-leaf-rust", { en: "Rust-brown autumn leaflets", de: "Rostbraune Herbstblätter" }, "#8f5a2e"),
    tint("chestnut-leaf-scorched", { en: "Leaves scorched by drought", de: "Von Trockenheit versengtes Laub" }, "#8b6a3b"),
    tint("chestnut-leaf-frost", { en: "Young leaves browned and blackened by late frost", de: "Vom Spätfrost gebräunte und geschwärzte junge Blätter" }, "#6a5c36"),
    tint("chestnut-candle-bud", { en: "Pale green candle buds", de: "Blassgrüne Kerzenknospen" }, "#cdd2a2"),
    tint("chestnut-candle-spent", { en: "Spent tan candles", de: "Verblühte, lohfarbene Kerzen" }, "#b79f72"),
    tint("chestnut-husk", { en: "Green spiny husk", de: "Grüne Stachelhülle" }, "#8ba44e"),
    tint("chestnut-husk-ripe", { en: "Yellow-brown splitting husk", de: "Gelbbraune, aufplatzende Hülle" }, "#a38a48"),
    tint("chestnut-conker", { en: "Mahogany conkers", de: "Mahagonibraune Kastanien" }, "#6b3220"),
    tint("chestnut-litter", { en: "Fallen leaflets, yellow-brown to rust", de: "Falllaub, gelbbraun bis rostbraun" }, "#8c6136"),
    tint("chestnut-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "chestnut-bark": "#5f574e", "chestnut-bark-young": "#70665a", "chestnut-wood": "#d6c39b", "chestnut-leaf-sun": "#5a8739", "chestnut-leaf-shade": "#446a32", "chestnut-candle": "#f0ebdd" },
  tissues: withStyles(plant, [
    ...sunZones,
    { id: "shade-leaves", title: { en: "Shade leaf masses", de: "Schattenlaub-Massen" }, materials: ["chestnut-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "sticks", title: { en: "Straight shoots into the leaf masses, replaced by the grown branches", de: "Gerade Triebe in die Laubmassen, durch die gewachsenen Zweige ersetzt" }, materials: ["chestnut-bark-young"], ids: ["tw-"], pivot: "base" },
    { id: "asset-candles", title: { en: "Candles of the asset, replaced by candles on the grown shoot ends", de: "Kerzen des Assets, durch Kerzen auf den gewachsenen Triebenden ersetzt" }, materials: ["chestnut-candle"], ids: ["candle-"], pivot: "base" },
  ], ["leaves-top", "leaves-mid", "leaves-low", "asset-candles"]),
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), litter: look([1, 0.15]), conkers: look([0.6, 0]) }, { en: "Bare: heavy limbs, few stout shoots swept up at the ends, each with one large glossy bud.", de: "Kahl: schwere Äste, wenige dicke, aufgebogene Triebe, jeder mit einer grossen glänzenden Knospe." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look(1, [1, 1.45], ["chestnut-bud", "chestnut-bud-burst"]), litter: look([0.15, 0]) }, { en: "The sticky buds swell, glisten and burst with pale woolly tips.", de: "Die klebrigen Knospen schwellen, glänzen und brechen mit hellen, wolligen Spitzen auf." }),
    stage(plant, "leaf-out", bare, { twigs: look(1), buds: look([1, 0.3, 0], 1.45, "chestnut-bud-burst"), "young-leaves": look([0, 0.8, 1], [0.3, 1], ["chestnut-leaf-young", "chestnut-leaf-fresh"]), candles: look([0, 1], [0.2, 0.7], "chestnut-candle-bud") }, { en: "Limp light-green hands hang from the shoot ends like folded umbrellas; the candle buds stand up between them.", de: "Schlaffe hellgrüne Hände hängen wie zugeklappte Schirme an den Triebenden; dazwischen richten sich die Kerzenknospen auf." }),
    stage(plant, "flowering", crown([look([0, 1, 1, 1, 1], [0.55, 0.85, 1, 1, 1], ["chestnut-leaf-fresh", "chestnut-leaf-sun"]), look([0, 1, 1, 1, 1], [0.55, 0.85, 1, 1, 1], ["chestnut-leaf-fresh", "chestnut-leaf-sun"]), look([0, 1, 1, 1, 1], [0.55, 0.85, 1, 1, 1], ["chestnut-leaf-fresh", "chestnut-leaf-sun"]), look([0, 1, 1, 1, 1], [0.55, 0.85, 1, 1, 1], ["chestnut-leaf-fresh", "chestnut-leaf-shade"])]), { twigs: look(1), "young-leaves": look([1, 0.35], 1, ["chestnut-leaf-fresh", "chestnut-leaf-sun"]), candles: look(1, [0.7, 1], ["chestnut-candle-bud", "chestnut-candle"]), "crown-candles": look([0, 0, 0, 0, 1, 1, 1, 1, 1], [0.6, 0.6, 0.6, 0.6, 1, 1, 1, 1, 1]) }, { en: "The leaf masses fill out within days; white candles stand on the shoot ends all over the fully leafed crown.", de: "Die Laubmassen wachsen in wenigen Tagen aus; weisse Kerzen stehen auf den Triebenden über der ganzen, voll belaubten Krone." }),
    stage(plant, "full-leaf", crown([look(1, 1, ["chestnut-leaf-sun", "chestnut-leaf-summer"]), look(1, 1, ["chestnut-leaf-sun", "chestnut-leaf-summer"]), look(1, 1, ["chestnut-leaf-sun", "chestnut-leaf-summer"]), look(1, 1, ["chestnut-leaf-shade", "chestnut-leaf-summer"])]), { twigs: look(1), "young-leaves": look(0.35, 1, ["chestnut-leaf-sun", "chestnut-leaf-summer"]), candles: look([1, 0], 1, ["chestnut-candle", "chestnut-candle-spent"]), "crown-candles": look([1, 0.4, 0, 0], 1, ["chestnut-candle", "chestnut-candle-spent"]), husks: look([0, 1], [0.25, 1]) }, { en: "A dense dark-green dome; the candles brown and drop, green spiny husks swell.", de: "Eine dichte, dunkelgrüne Kuppel; die Kerzen bräunen und fallen, grüne Stachelhüllen schwellen." }),
    stage(plant, "fruit-ripe", crown([look([1, 0.9], 1, [S, V, Y]), look(1, 1, [S, S, V]), look(1, 1, [S, M]), look([1, 0.9], 1, [S, M])]), { twigs: look(1), "young-leaves": look(0.35, 1, [S, M]), husks: look([1, 0.5], 1, ["chestnut-husk", "chestnut-husk-ripe"]), conkers: look([0, 1]) }, { en: "Husks yellow, split and drop conkers; the leaves brown from the margins, the lower crown first.", de: "Die Hüllen vergilben, platzen und lassen Kastanien fallen; das Laub bräunt von den Rändern her, die untere Krone zuerst." }),
    stage(plant, "autumn-colour", crown([look([0.9, 0.6], 1, [Y, A, R, R]), look([1, 0.85], 1, [V, Y, Y, A]), look([1, 0.9], 1, [M, V, Y, Y]), look([0.9, 0.6], 1, [M, V, Y])]), { twigs: look(1), "young-leaves": look([0.35, 0.25], 1, [M, V, Y]), husks: look([0.5, 0.1], 1, "chestnut-husk-ripe"), conkers: look(1), litter: look([0, 0.4]), buds: look([0, 0.7]) }, { en: "Early colour: rust brown below, yellow above; leaflets begin to drop.", de: "Frühe Färbung: unten rostbraun, oben gelb; erste Fiederblätter fallen." }),
    stage(plant, "leaf-fall", crown([look([0.6, 0], [1, 0.85], R), look([0.85, 0], [1, 0.85], [A, R]), look([0.9, 0], [1, 0.85], [Y, A, R]), look([0.6, 0], [1, 0.85], [Y, A, R])]), { twigs: look(1), "young-leaves": look([0.25, 0], 1, [Y, A, R]), husks: look([0.1, 0], 1, "chestnut-husk-ripe"), conkers: look([1, 0.6]), litter: look([0.4, 1]), buds: look([0.7, 1]) }, { en: "Brown leaflets and whole leaves drop; next year's sticky buds stand out on the stout shoots.", de: "Braune Fiederblätter und ganze Blätter fallen; die klebrigen Knospen fürs nächste Jahr treten an den dicken Trieben hervor." }),
  ],
  weather: {
    snow: { tissues: Object.fromEntries(LEAVES.map((id) => [id, { share: 1, size: 1, material: "chestnut-snow" }])), parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: Object.fromEntries(LEAVES.map((id, i) => [id, { share: [0.6, 0.75, 0.8, 0.55][i]!, size: 0.92, material: "chestnut-leaf-scorched" }])), parts: [], notes: { en: "Leaf margins scorch brown and leaves are shed early, the lower and inner crown first.", de: "Die Blattränder versengen braun und das Laub fällt früh, zuerst in der unteren und inneren Krone." } },
    frost: { tissues: Object.fromEntries(LEAVES.map((id, i) => [id, { share: [0.9, 0.8, 0.7, 0.95][i]!, size: 0.9, ...(i === 1 || i === 2 ? { material: "chestnut-leaf-frost" } : {}) }])), parts: [], notes: { en: "A late frost blackens the limp young leaves of the exposed middle and upper crown; the low and inner leaves are unharmed.", de: "Spätfrost schwärzt die schlaffen jungen Blätter der freien mittleren und oberen Krone; das untere und innere Laub bleibt unversehrt." } },
  },
  swatches: swatchTable({
    "chestnut-bark": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "chestnut-bark-young": ["neutral-tint", "hull", "shade", "black", "brown-black"],
    "chestnut-wood": ["yellow-ochre-pale", "hull-lift", "cream", "tone-light", "cream"],
    "chestnut-leaf-sun": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "chestnut-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "chestnut-candle": ["paper", "glow", "cream", "white", "cream"],
    "chestnut-bud": ["burnt-sienna", "magenta", "cherry", "black", "burnt-orange"],
    "chestnut-bud-burst": ["burnt-sienna-pale", "magenta", "sunflower", "tone-dark", "mustard"],
    "chestnut-leaf-young": ["sap-green-pale", "cyan", "grass", "tone-light", "mustard"],
    "chestnut-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "chestnut-leaf-summer": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "chestnut-leaf-mined": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "chestnut-leaf-turning": ["yellow-ochre-pale", "holo", "grass", "tone-light", "mustard-flat"],
    "chestnut-leaf-tan": ["burnt-sienna-pale", "magenta", "sunflower", "tone-light", "burnt-orange-flat"],
    "chestnut-leaf-yellow": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard"],
    "chestnut-leaf-rust": ["burnt-sienna", "magenta", "shade", "tone-dark", "burnt-orange"],
    "chestnut-leaf-scorched": ["burnt-sienna-pale", "magenta", "shade", "tone-dark", "burnt-orange-flat"],
    "chestnut-leaf-frost": ["sepia", "hull-deep", "ink", "black", "brown-black"],
    "chestnut-candle-bud": ["sap-green-pale", "holo", "cream", "tone-light", "cream"],
    "chestnut-candle-spent": ["yellow-ochre-pale", "hull-lift", "shade", "tone-dark", "mustard-flat"],
    "chestnut-husk": ["sap-green-pale", "cyan", "grass", "tone-light", "mustard"],
    "chestnut-husk-ripe": ["yellow-ochre", "cyan", "sunflower", "tone-dark", "mustard-flat"],
    "chestnut-conker": ["burnt-sienna", "magenta", "cherry", "black", "burnt-orange"],
    "chestnut-litter": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "burnt-orange-flat"],
    "chestnut-snow": ["shadow-blue", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

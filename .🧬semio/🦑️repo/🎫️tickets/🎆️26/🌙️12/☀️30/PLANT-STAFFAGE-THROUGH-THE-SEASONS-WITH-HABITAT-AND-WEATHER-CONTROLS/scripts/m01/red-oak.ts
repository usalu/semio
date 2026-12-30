/** 🌳️ The seasons of the northern red oak (Quercus rubra): `node red-oak.ts [out.json]` writes `🗂️catalog/🌳️vegetation/red-oak/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m01.md`: stout limbs that run out straighter and more steeply than those of the English oak, smooth olive-brown twigs with clusters of pointed red-brown buds, last year's acornlets on the bare twigs (the acorns ripen in the second autumn), pink-red young leaves with long yellow-green catkins, large bristle-lobed leaves, a deep red to orange-brown autumn from the top down and russet leaves that fall late.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { Vector2 } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { blossom, buds, catkins, census, ends, fruit, grow, leaves, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "../kit/🟦️.ts";
import { carriers, drifts, withStyles } from "../f01/lib.ts";
import { kept, swatchesFor } from "./lib.ts";
import { gnarled, shapeIds } from "../q2/lib.ts";

const authored = readPlant("red-oak");
const rank = (id: string): number => (/^l\d+-a$/u.test(id) ? 1 : /^l\d+-b$/u.test(id) || /^side-l\d+-a-/u.test(id) ? 2 : 3);
const sweep = gnarled(authored, { material: "red-oak-bark-young", tone: 0.42, prefix: "limb" }, {
  seed: "quercus-rubra",
  pick: (w) => w.material === "red-oak-bark-young" && w.id !== "fol-top",
  orderOf: (w) => rank(w.id),
  bend: { 50: { everyM: 1.5, kinkM: 0.1, bowM: 0.3 }, 100: { everyM: 1.5, kinkM: 0.1, bowM: 0.3 }, 200: { everyM: 1.8, kinkM: 0.1, bowM: 0.3 }, 500: { everyM: 2.2, kinkM: 0.1, bowM: 0.3 } },
  stoutM: 0.15,
  twistDeg: 25,
  insetM: (w) => (rank(w.id) === 1 ? 0.22 : 0),
});
const plant = sweep.plant;

const habit: Habit = { seed: "red-oak", spacingM: 0.7, stepM: 0.2, killM: 0.6, inertia: 0.88, light: 0.1, hostRadiusM: 0.2, tipRadiusM: 0.007, maxLengthM: 3, reachM: 1.3, coneDeg: 52, turnDeg: 12, forkDeg: 48, slender: 17, lateralShare: 0.7, tip: "upturned", tipLift: 0.06, tipShare: 0.4, lofts: 300, minLengthM: 0.5 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.8, stepM: 0.25, killM: 0.66, tipRadiusM: 0.01, lofts: 190, minLengthM: 0.6 },
  200: { ...habit, spacingM: 1.15, stepM: 0.36, killM: 1, tipRadiusM: 0.02, maxLengthM: 3.6, reachM: 1.9, lofts: 130, minLengthM: 1 },
  500: { ...habit, spacingM: 1.8, stepM: 0.5, killM: 1.5, tipRadiusM: 0.05, maxLengthM: 4, reachM: 2.6, hostRadiusM: 0.3, lofts: 55, minLengthM: 1.5 },
};
const sprung = Object.fromEntries(SCALES.map((s) => [s, kept(`red-oak-swept-twigs-${s}`, [habits[s], sweep.solids[s]], () => grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood, ...sprung[s]], { seed: "red-oak-carrier", deeper: 0.22, tipRadiusM: habits[s].tipRadiusM })]])) as unknown as Record<Scale, Twig[]>;
const forks = { 50: ends(plant, 50, grown[50], { seed: "red-oak", phyllotaxis: "alternate", nodes: 2, everyM: 0.1, angleDeg: 42, lengthM: 0.36, radiusM: 0.006, lift: 0.25, keep: 0.18, minLengthM: 0.7 }), 100: [], 200: [], 500: [] } as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forks[s]]])) as unknown as Record<Scale, Twig[]>;

/** 🍁️ The blade of a red oak leaf: four forward-pointing, pointed lobes a side with round sinuses halfway to the midrib, stalk at the origin, tip at [`lengthM`, 0]. */
function bristleLeaf(lengthM: number, widthM: number): Vector2[] {
  const [l, w] = [lengthM, widthM / 2];
  const h = Math.max(l * 0.012, 0.0006);
  const upper = [[0, h], [0.1 * l, h], [0.17 * l, 0.3 * w], [0.3 * l, 0.72 * w], [0.33 * l, 0.3 * w], [0.4 * l, 0.34 * w], [0.54 * l, w], [0.56 * l, 0.36 * w], [0.63 * l, 0.36 * w], [0.77 * l, 0.84 * w], [0.77 * l, 0.3 * w], [0.83 * l, 0.26 * w], [0.92 * l, 0.42 * w], [0.92 * l, 0.12 * w], [l, 0.0002]] as unknown as Vector2[];
  return [...upper, ...upper.slice().reverse().map(([x, y]) => [x, -y] as unknown as Vector2)].map(([x, y]) => [Math.round(x * 1e4) / 1e4, Math.round(y * 1e4) / 1e4] as unknown as Vector2);
}

const wood = { material: "red-oak-bark-young", tone: 0.42 };
const redBrown = { material: "red-oak-bud", tone: 0.34 };
const russet = { material: "red-oak-leaf-kept", tone: 0.5 };
const pink = { material: "red-oak-leaf-unfolding", tone: 0.7 };
const yellow = { material: "red-oak-catkin", tone: 0.78 };
const nut = { material: "red-oak-acorn", tone: 0.4 };
const saucer = { material: "red-oak-acorn-cup", tone: 0.5 };
const fallen = { material: "red-oak-litter", tone: 0.45 };
const white = { material: "red-oak-snow", tone: 0.96 };

const outer = (s: Scale, everyM: number, lastM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 50, lastM, from: 0.3, to: 0.97 });
const older = (s: Scale, everyM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 60, from: 0.45, to: 0.8 });
const mass = (s: Scale, sites: readonly Site[], dress: { material: string; tone: number }, prefix: string, sizeM: number, hang = 0.2) => blossom(plant, s, sites, { ...dress, prefix, form: "mass", flowerM: sizeM * 0.7, lengthM: sizeM, widthM: sizeM * 0.7, hang });

const tuftSites = [...take(tips(plant, twigs[50]), 130, "chance", { seed: "tuft" }), ...take(outer(50, 0.25, 0.8), 110, "chance", { seed: "tuft-node" })];

const parts = [
  part("limbs", { en: "Stout limbs that sweep up and out in place of the straight ones of the asset", de: "Kräftige, geschwungen aufstrebende Äste anstelle der geraden des Assets" }, "base", 0, sweep.solids, { en: "Every limb, its continuation and its side branches on their own bones and between their own ends, bowed by up to 30 cm and bent a little every 1.5 m (1:50, 1:100), 1.8 m (1:200) and 2.2 m (1:500): straighter than the English oak, but no two limbs alike.", de: "Jeder Ast, seine Fortsetzung und seine Seitenäste auf den eigenen Knochen und zwischen den eigenen Enden, um bis zu 30 cm gebogen und alle 1,5 m (1:50, 1:100), 1,8 m (1:200) und 2,2 m (1:500) leicht abgewinkelt: gerader als die Stieleiche, aber kein Ast wie der andere." }, "limb-bark"),
  part("twigs", { en: "Stout, straight, ascending branches and twigs", de: "Kräftige, gerade, aufstrebende Äste und Zweige" }, "base", 260, {
    50: twigSolids(plant, grown[50], { ...wood, prefix: "twig" }),
    100: twigSolids(plant, grown[100], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50: 300 branches of 0.5 to 3 m with ends of 14 mm, grown from the limbs of the asset into its leaf clusters and held to 12 degrees of turn a metre (the red oak branches straighter than the English oak); 1:100: 183 with ends of 20 mm; 1:200: 100 with 40 mm; 1:500: 27 with 100 mm that close the bare outline.", de: "1:50: 300 Äste von 0,5 bis 3 m mit Enden von 14 mm, aus den Starkästen des Assets in seine Laubbüschel gewachsen und auf 12 Grad Wendung je Meter begrenzt (die Roteiche verzweigt gerader als die Stieleiche); 1:100: 183 mit Enden von 20 mm; 1:200: 100 mit 40 mm; 1:500: 27 mit 100 mm, die den kahlen Umriss schließen." }, "limb-bark"),
  part("end-shoots", { en: "Forked shoots behind the twig ends", de: "Gabeltriebe hinter den Zweigenden" }, "base", 14, {
    50: twigSolids(plant, forks[50], { ...wood, prefix: "fork" }, false),
  }, { en: "1:50: two shoots of 36 cm, 10 cm apart, behind the end of every fifth twig; coarser scales: below the printable feature.", de: "1:50: zwei Triebe von 36 cm im Abstand von 10 cm hinter dem Ende jedes fünften Zweigs; gröbere Maßstäbe: unter der druckbaren Größe." }, "limb-bark"),
  part("buds", { en: "Clusters of pointed red-brown end buds", de: "Gehäufte, spitze, rotbraune Endknospen" }, "base", 0.5, {
    50: buds(plant, 50, take(tips(plant, twigs[50]), 110, "exposure"), { ...redBrown, prefix: "bud", lengthM: 0.016, widthM: 0.01 }),
  }, { en: "1:50: the cluster of pointed end buds (each 7 mm) of the 110 most exposed twigs as one pointed knob of 16 by 10 mm; coarser scales: below the printable feature.", de: "1:50: die gehäuften, spitzen Endknospen (je 7 mm) der 110 freiesten Zweige als ein spitzer Knoten von 16 auf 10 mm; gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("acornlets", { en: "Half-grown acorns of last year on the bare twigs", de: "Halbwüchsige Eicheln des Vorjahres an den kahlen Zweigen" }, "base", 0.4, {
    50: buds(plant, 50, take(older(50, 0.3), 60, "chance", { least: 0.35, seed: "acornlet" }), { ...saucer, prefix: "acornlet", lengthM: 0.01, widthM: 0.01, pressed: 0.2 }),
  }, { en: "1:50: 60 acornlets of 8 mm, drawn 10 mm, sitting close on last year's wood (red oak acorns take two years); coarser scales: below the printable feature.", de: "1:50: 60 Eichelansätze von 8 mm, 10 mm gezeichnet, dicht am vorjährigen Holz (Roteichen-Eicheln brauchen zwei Jahre); gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("kept-leaves", { en: "Russet leathery leaves that stay late", de: "Rostbraunes, ledriges Laub, das lange bleibt" }, "base", 3, {
    50: leaves(plant, 50, take(outer(50, 0.3, 0.7), 60, "chance", { most: 0.55, seed: "kept" }), { ...russet, prefix: "kept", blade: bristleLeaf(0.16, 0.1), count: 2, spreadDeg: 60, droop: 0.55 }),
    100: leaves(plant, 100, take(outer(100, 0.4, 0.7), 45, "chance", { most: 0.55, seed: "kept" }), { ...russet, prefix: "kept", blade: bristleLeaf(0.2, 0.13), count: 2, spreadDeg: 60, droop: 0.55 }),
    200: mass(200, take(tips(plant, grown[200]), 22, "chance", { most: 0.55, seed: "kept" }), russet, "kept", 0.32),
  }, { en: "1:50: two hanging leaves of 16 cm at 60 nodes of the inner and lower twigs; 1:100: two leaves drawn 20 cm at 45 nodes; 1:200: 22 loose masses of 32 cm; 1:500: too few to print.", de: "1:50: zwei hängende Blätter von 16 cm an 60 Knoten der inneren und unteren Zweige; 1:100: zwei Blätter, 20 cm gezeichnet, an 45 Knoten; 1:200: 22 lockere Massen von 32 cm; 1:500: zu wenige für den Druck." }, "leaf-sun"),
  part("leaf-tufts", { en: "Downy, drooping young leaves at the twig ends", de: "Flaumige, hängende junge Blätter an den Zweigenden" }, "base", 12, {
    50: [...tuftSites.map((site, i) => ({ ...blossom(plant, 50, [site], { ...pink, prefix: "core", form: "mass", flowerM: 0.13, lengthM: i % 2 === 0 ? 0.3 : 0.4, widthM: i % 2 === 0 ? 0.15 : 0.13, hang: i % 2 === 0 ? 0.45 : 0.8 })[0]!, id: `core-${String(i + 1).padStart(3, "0")}` })), ...leaves(plant, 50, tuftSites.filter((_, i) => i % 5 === 0), { ...pink, prefix: "tuft", blade: bristleLeaf(0.15, 0.1), count: 4, spreadDeg: 58, droop: 0.5 }).map((solid, i) => ({ ...solid, id: `tuft-${String(5 * i + 1).padStart(3, "0")}` }))],
    100: leaves(plant, 100, take(tips(plant, twigs[100]), 120, "chance", { seed: "tuft" }), { ...pink, prefix: "tuft", blade: bristleLeaf(0.16, 0.1), count: 3, spreadDeg: 58, droop: 0.4 }),
    200: mass(200, take(tips(plant, grown[200]), 100, "chance", { seed: "tuft" }), pink, "tuft", 0.34),
    500: mass(500, take(tips(plant, grown[500]), 50, "chance", { seed: "tuft" }), pink, "tuft", 0.65),
  }, { en: "1:50: at 130 twig ends and 110 nodes of the outer 80 cm a limp body for the downy, drooping leaves of the new shoot, by turns 30 by 15 cm half hanging and 40 by 13 cm hanging, at every fifth of them with four hanging bristle-lobed leaves drawn 15 cm (one organ); 1:100: three leaves drawn 16 cm at 120 ends; 1:200: 100 masses of 34 cm; 1:500: 27 masses of 65 cm.", de: "1:50: an 130 Zweigenden und 110 Knoten der äußeren 80 cm ein schlaffer Körper für das flaumige, hängende Laub des Neutriebs, abwechselnd 30 auf 15 cm halb hängend und 40 auf 13 cm hängend, an jedem fünften davon mit vier hängenden, grannig gelappten Blättern, 15 cm gezeichnet (ein Organ); 1:100: drei Blätter, 16 cm gezeichnet, an 120 Enden; 1:200: 100 Massen von 34 cm; 1:500: 27 Massen von 65 cm." }, "leaf-sun"),
  part("catkins", { en: "Long hanging yellow-green catkins", de: "Lange, hängende, gelbgrüne Kätzchen" }, "base", 3, {
    50: catkins(plant, 50, take(outer(50, 0.2, 0.5), 140, "chance", { least: 0.2, seed: "catkin" }), { ...yellow, prefix: "catkin", lengthM: 0.13, widthM: 0.022, count: 6, hang: 1, fanDeg: 34 }),
    100: mass(100, take(outer(100, 0.3, 0.4), 70, "chance", { least: 0.3, seed: "catkin" }), yellow, "catkin", 0.12, 1),
  }, { en: "1:50: bunches of six hanging catkins of 13 cm (true 8 to 13 cm), drawn 22 mm thick, at 140 nodes at the base of the new shoots; 1:100: 70 hanging masses of 12 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: Büschel aus sechs hängenden Kätzchen von 13 cm (wahr 8 bis 13 cm), 22 mm dick gezeichnet, an 140 Knoten am Grund der Neutriebe; 1:100: 70 hängende Massen von 12 cm; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("late-tufts", { en: "Last russet leaves in loose tufts along the branches", de: "Letztes rostbraunes Laub in lockeren Tuffs entlang der Zweige" }, "base", 6, {
    50: mass(50, take(outer(50, 0.3, 1.2), 150, "chance", { seed: "late" }), russet, "late", 0.5, 0.45),
    100: mass(100, take(outer(100, 0.4, 1.2), 110, "chance", { seed: "late" }), russet, "late", 0.55, 0.45),
    200: mass(200, take(outer(200, 0.5, 1.4), 70, "chance", { seed: "late" }), russet, "late", 0.7, 0.45),
  }, { en: "What a thinning cluster leaves behind. 1:50: 150 drooping tufts of 50 by 35 cm at nodes of the outer 1.2 m of the branches; 1:100: 110 of 55 cm; 1:200: 70 of 70 cm; 1:500: the shrinking clusters alone.", de: "Was ein sich lichtendes Büschel zurücklässt. 1:50: 150 hängende Tuffs von 50 auf 35 cm an Knoten der äußeren 1,2 m der Zweige, keine zwei gleich groß; 1:100: 110 von 55 cm; 1:200: 70 von 70 cm; 1:500: allein die schrumpfenden Büschel." }, "leaf-sun"),
  part("acorns", { en: "Stout acorns in flat saucer cups", de: "Gedrungene Eicheln in flachen, tellerförmigen Bechern" }, "base", 16, {
    50: fruit(plant, 50, take(older(50, 0.3), 60, "chance", { least: 0.35, seed: "acornlet" }), { ...nut, prefix: "acorn", form: "nut", sizeM: 0.036, widthM: 0.03, stalkM: 0, hang: 0.5, husk: { ...saucer, prefix: "cup" } }),
    100: fruit(plant, 100, take(older(100, 0.4), 50, "chance", { least: 0.35, seed: "acornlet" }), { ...nut, prefix: "acorn", form: "nut", sizeM: 0.034, widthM: 0.027, stalkM: 0, hang: 0.5 }),
  }, { en: "1:50: 60 acorns, drawn 36 by 30 mm (true 20 to 25 mm) so that they read under the leaves, in their flat cups, almost stalkless on the two-year-old wood where the acornlets sat; 1:100: 50 acorns drawn 34 mm, the cup merged; 1:200 and 1:500: below the printable feature.", de: "1:50: 60 Eicheln, 36 auf 30 mm gezeichnet (wahr 20 bis 25 mm), damit sie unter dem Laub lesbar sind, in ihren flachen Bechern, fast ungestielt am zweijährigen Holz, wo die Ansätze saßen; 1:100: 50 Eicheln, 34 mm gezeichnet, der Becher verschmolzen; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("litter", { en: "Fallen russet leaves", de: "Rostbraunes Falllaub" }, "centre", 45, {
    50: [...litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 9.4, rings: 30, leafM: 0.17, widthM: 0.11, density: 0.5 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 8.6, count: 34, sizeM: 1.2, heightM: 0.08 })],
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 9.4, rings: 20, leafM: 0.2, widthM: 0.13, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 8.4, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 8.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 90 groups of leaves of 17 by 11 cm out to the drip line and 34 drifts up to 1.2 m across and 8 cm high, which carry the litter in the elevations; 1:100: 60 groups, the leaves drawn 20 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 90 Gruppen aus Blättern von 17 auf 11 cm bis zur Kronentraufe und 34 bis 1,2 m breite, 8 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 60 Gruppen, die Blätter 20 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 360, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.05, minRadiusM: 0.018 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.06, minRadiusM: 0.022 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.08, minRadiusM: 0.035 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood, depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and branch from 36 mm thick that rises less than 50 degrees; 1:100: the same at 6 cm; 1:200: on wood from 7 cm; 1:500: on limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 36 mm Dicke, der flacher als 50 Grad steigt; 1:100: dasselbe mit 6 cm; 1:200: auf Holz ab 7 cm; 1:500: auf Ästen ab 12 cm." }),
];

type L = ReturnType<typeof look>;
const crown = (low: L, mid: L, top: L, shade: L, hearts: { low?: L; mid?: L; top?: L } = {}) => ({ "leaves-low": low, "leaves-mid": mid, "leaves-top": top, "hearts-low": hearts.low ?? low, "hearts-mid": hearts.mid ?? mid, "hearts-top": hearts.top ?? top, "leaves-shade": shade, "straight-limbs": look(0) });
const bare = crown(look(0), look(0), look(0), look(0));
const filling = [0.35, 0.65, 0.9, 1, 1, 1, 1];
const opening = [0, 0.6, 1, 1, 1, 1, 1];
const hollowing = [1, 0.5, 0, 0, 0];
const lingering = [1, 1, 0.75, 0.4, 0];
const shrinking = [1, 0.72, 0.52, 0.42, 0.36];
/** 🍂️ The stations of the red oak's autumn: dull green, yellow-green flush, golden bronze, amber, orange, scarlet, deep red (or orange-brown in the low crown), russet; the top runs ahead, the low and inner crown stop at orange-brown and amber. */
const G = "red-oak-leaf-late", F = "red-oak-leaf-flush", T = "red-oak-leaf-turning", A = "red-oak-leaf-amber", O = "red-oak-leaf-orange", S = "red-oak-leaf-scarlet", R = "red-oak-leaf-red", OB = "red-oak-leaf-orange-brown", U = "red-oak-leaf-russet";
const coming = (share: readonly number[]): L => look(share, 0.35, ["red-oak-leaf-gold", "red-oak-leaf-young"]);
const lobes = (from: number, to: number): string[] => Array.from({ length: to - from + 1 }, (_, i) => [2, 3, 4, 5, 6, 7, 8].map((k) => `fol-l${from + i}-l${k}$`)).flat();
const hearts = (from: number, to: number): string[] => Array.from({ length: to - from + 1 }, (_, i) => `fol-l${from + i}-l1$`);
const clusters = (from: number, to: number): string[] => Array.from({ length: to - from + 1 }, (_, i) => `fol-l${from + i}-sun$`);

const season: Season = {
  asset: "red-oak",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Branches grown with the season kit from the limbs of the asset into its leaf clusters; organs and colours tuned by eye against descriptions of Quercus rubra through the year (sources in the ticket report of modeller m01).", de: "Äste mit dem Jahreszeiten-Baukasten aus den Starkästen des Assets in seine Laubbüschel gewachsen; Organe und Farben nach Augenmaß an Beschreibungen von Quercus rubra im Jahreslauf abgestimmt (Quellen im Ticketbericht von Modellierer m01)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "An open-grown northern red oak (Quercus rubra) of about 70 years, 22 m high: a short, stout bole with the flat-ridged, fissured bark of the species divides from 3 m on into fourteen big, spreading limbs that carry a broad, round crown about 19 m wide.", de: "Eine frei gewachsene Roteiche (Quercus rubra) von etwa 70 Jahren, 22 m hoch: Ein kurzer, kräftiger Stamm mit der flachrippigen, gefurchten Borke der Art teilt sich ab 3 m in vierzehn große, ausladende Äste, die eine breite, runde Krone von etwa 19 m Breite tragen." },
  materials: [
    tint("red-oak-bud", { en: "Red-brown bud scales", de: "Rotbraune Knospenschuppen" }, "#7d4a36"),
    tint("red-oak-bud-swell", { en: "Lengthening buds with paler scale edges", de: "Sich streckende Knospen mit helleren Schuppenrändern" }, "#946a48"),
    tint("red-oak-leaf-unfolding", { en: "Unfolding pink-red downy leaves", de: "Austreibendes, rosarotes, flaumiges Laub" }, "#c98f78"),
    tint("red-oak-leaf-gold", { en: "Young leaves passing from red to gold", de: "Junges Laub im Übergang von Rot zu Gold" }, "#cdb468"),
    tint("red-oak-leaf-young", { en: "Yellowish green young leaves", de: "Gelblich grünes junges Laub" }, "#a9b962"),
    tint("red-oak-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpfes, dunkles Spätsommerlaub" }, "#4d6634"),
    tint("red-oak-leaf-flush", { en: "Leaves with a first yellow-green flush", de: "Laub mit erstem gelbgrünem Schimmer" }, "#82933b"),
    tint("red-oak-leaf-turning", { en: "Leaves turning golden bronze", de: "Goldbronzen umfärbendes Laub" }, "#a8923a"),
    tint("red-oak-leaf-amber", { en: "Amber-yellow leaves", de: "Bernsteingelbes Laub" }, "#c2923a"),
    tint("red-oak-leaf-orange", { en: "Orange leaves before they redden", de: "Oranges Laub vor dem Röten" }, "#c97a32"),
    tint("red-oak-leaf-red", { en: "Deep red autumn leaves", de: "Tiefrotes Herbstlaub" }, "#9c3b2d"),
    tint("red-oak-leaf-scarlet", { en: "Scarlet to orange autumn leaves", de: "Scharlachrotes bis oranges Herbstlaub" }, "#bb5a2f"),
    tint("red-oak-leaf-orange-brown", { en: "Orange-brown autumn leaves", de: "Orangebraunes Herbstlaub" }, "#aa7136"),
    tint("red-oak-leaf-russet", { en: "Russet leaves about to fall", de: "Rostbraunes Laub vor dem Fall" }, "#8b5a36"),
    tint("red-oak-leaf-kept", { en: "Dry russet leaves kept into winter", de: "Dürres, rostbraunes Winterlaub" }, "#96704b"),
    tint("red-oak-leaf-dry", { en: "Leaves browned at the margins by drought", de: "Von Trockenheit an den Rändern gebräuntes Laub" }, "#8f854a"),
    tint("red-oak-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärztes junges Laub" }, "#4f3b2c"),
    tint("red-oak-catkin", { en: "Yellow-green catkins", de: "Gelbgrüne Kätzchen" }, "#bcc46c"),
    tint("red-oak-catkin-spent", { en: "Spent brown catkins", de: "Verblühte braune Kätzchen" }, "#9b8855"),
    tint("red-oak-acorn-green", { en: "Green acorns of the second summer", de: "Grüne Eicheln des zweiten Sommers" }, "#8b9c58"),
    tint("red-oak-acorn", { en: "Red-brown ripe acorns", de: "Rotbraune reife Eicheln" }, "#7a4d30"),
    tint("red-oak-acorn-cup", { en: "Flat grey-brown cups", de: "Flache, graubraune Becher" }, "#8a7558"),
    tint("red-oak-litter", { en: "Fallen russet leaves", de: "Rostbraunes Falllaub" }, "#8c5d38"),
    tint("red-oak-litter-old", { en: "Leathery brown litter of last year", de: "Ledrige braune Laubstreu des Vorjahres" }, "#8b765c"),
    tint("red-oak-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "red-oak-bark": "#7b7872", "red-oak-bark-young": "#7c7663", "red-oak-wood": "#c9a184", "red-oak-leaf-sun": "#476b33", "red-oak-leaf-shade": "#3a592e" },
  tissues: withStyles(plant, [
    { id: "leaves-low", title: { en: "Leaf clusters of the five lowest limbs", de: "Laubbüschel der fünf untersten Äste" }, materials: ["red-oak-leaf-sun"], ids: lobes(1, 5), strokes: clusters(1, 5), pivot: "centre" },
    { id: "hearts-low", title: { en: "Big inner mass of each leaf cluster of the five lowest limbs", de: "Große innere Masse jedes Laubbüschels der fünf untersten Äste" }, materials: ["red-oak-leaf-sun"], ids: hearts(1, 5), pivot: "centre" },
    { id: "leaves-mid", title: { en: "Leaf clusters of the middle limbs", de: "Laubbüschel der mittleren Äste" }, materials: ["red-oak-leaf-sun"], ids: lobes(6, 10), strokes: clusters(6, 10), pivot: "centre" },
    { id: "hearts-mid", title: { en: "Big inner mass of each leaf cluster of the middle limbs", de: "Große innere Masse jedes Laubbüschels der mittleren Äste" }, materials: ["red-oak-leaf-sun"], ids: hearts(6, 10), pivot: "centre" },
    { id: "leaves-top", title: { en: "Leaf clusters of the upper limbs and the top", de: "Laubbüschel der oberen Äste und des Wipfels" }, materials: ["red-oak-leaf-sun"], ids: [...lobes(11, 14), ...[2, 3, 4, 5, 6, 7, 8].map((k) => `fol-top-l${k}$`)], strokes: [...clusters(11, 14), "fol-top-sun$"], pivot: "centre" },
    { id: "hearts-top", title: { en: "Big inner mass of each leaf cluster of the upper limbs and the top", de: "Große innere Masse jedes Laubbüschels der oberen Äste und des Wipfels" }, materials: ["red-oak-leaf-sun"], ids: [...hearts(11, 14), "fol-top-l1$"], pivot: "centre" },
    { id: "leaves-shade", title: { en: "Shade leaf clusters along the stem", de: "Schattenlaub-Büschel am Stamm" }, materials: ["red-oak-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "straight-limbs", title: { en: "Straight limbs of the asset, replaced by the sweeping ones", de: "Gerade Äste des Assets, durch die geschwungenen ersetzt" }, materials: ["red-oak-bark-young"], ids: sweep.hidden, pivot: "base" },
  ], ["leaves-low", "leaves-mid", "leaves-top", "hearts-low", "hearts-mid", "hearts-top"]),
  parts,
  stages: [
    stage(plant, "dormant", bare, { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look(1), acornlets: look(1), "kept-leaves": look([0.7, 0.3]), "late-tufts": look([0.25, 0, 0, 0], 0.7, [U, "red-oak-leaf-kept"]), litter: look([1, 0.75], 1, ["red-oak-litter", "red-oak-litter-old"]) }, { en: "Bare, broad and round: stout straight branches, knobs of pointed red-brown buds, acornlets on last year's twigs; some russet leaves hang on.", de: "Kahl, breit und rund: kräftige gerade Äste, Knoten spitzer rotbrauner Knospen, Eichelansätze an den vorjährigen Zweigen; etwas rostbraunes Laub bleibt hängen." }),
    stage(plant, "bud-swell", bare, { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look(1, [1, 1.45], ["red-oak-bud", "red-oak-bud-swell"]), acornlets: look(1), "kept-leaves": look([0.3, 0.05]), litter: look([0.75, 0.6], 1, "red-oak-litter-old") }, { en: "The buds fatten and lengthen to a centimetre.", de: "Die Knospen werden dick und strecken sich auf einen Zentimeter." }),
    stage(plant, "flowering", crown(coming([0, 0, 0, 0, 0.5]), coming([0, 0, 0, 0, 0.7]), coming([0, 0, 0, 0.3, 1]), look(0), { low: look(0), mid: look(0), top: look(0) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look([1, 0.3, 0], 1.45, "red-oak-bud-swell"), acornlets: look(1), "kept-leaves": look([0.05, 0]), "leaf-tufts": look([0, 1, 1, 1], [0.4, 0.9, 1, 1], ["red-oak-leaf-unfolding", "red-oak-leaf-unfolding", "red-oak-leaf-gold", "red-oak-leaf-young"]), catkins: look([0, 0.9, 1, 0.6], [0.4, 1, 1, 1], ["red-oak-catkin", "red-oak-catkin", "red-oak-catkin-spent"]), litter: look([0.6, 0.45], 1, "red-oak-litter-old") }, { en: "Pink-red, downy, drooping young leaves turn yellowish green; long catkins hang from the base of the new shoots.", de: "Rosarote, flaumige, hängende junge Blätter werden gelblich grün; lange Kätzchen hängen am Grund der Neutriebe." }),
    stage(plant, "full-leaf", crown(look([0.5, 1, 1, 1, 1], filling, ["red-oak-leaf-young", "red-oak-leaf-sun"]), look([0.7, 1, 1, 1, 1], filling, ["red-oak-leaf-young", "red-oak-leaf-sun"]), look(1, filling, ["red-oak-leaf-young", "red-oak-leaf-sun"]), look(opening, filling, ["red-oak-leaf-young", "red-oak-leaf-shade"]), { low: look(opening, filling, ["red-oak-leaf-young", "red-oak-leaf-sun"]), mid: look(opening, filling, ["red-oak-leaf-young", "red-oak-leaf-sun"]), top: look(opening, filling, ["red-oak-leaf-young", "red-oak-leaf-sun"]) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), "leaf-tufts": look([1, 0, 0, 0], 1, ["red-oak-leaf-young", "red-oak-leaf-sun"]), catkins: look([0.6, 0, 0, 0], 1, "red-oak-catkin-spent"), acornlets: look([1, 0]), acorns: look([0, 1], [0.45, 0.8], "red-oak-acorn-green"), litter: look([0.45, 0.2], 1, "red-oak-litter-old") }, { en: "The leaf clusters fill out to the authored summer crown: broad and round, of large matt dark green leaves; last year's acornlets swell.", de: "Die Laubbüschel wachsen zur gezeichneten Sommerkrone aus: breit und rund, aus großen, matt dunkelgrünen Blättern; die Eichelansätze des Vorjahres schwellen." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, ["red-oak-leaf-sun", G]), look(1, 1, ["red-oak-leaf-sun", "red-oak-leaf-sun", F]), look(1, 1, ["red-oak-leaf-sun", "red-oak-leaf-sun", F, T]), look(1, 1, ["red-oak-leaf-shade", G])), { limbs: look(1), twigs: look(1), "end-shoots": look(1), acorns: look([1, 0.3], [0.8, 1], ["red-oak-acorn-green", "red-oak-acorn"]), litter: look([0.2, 0.12], 1, "red-oak-litter-old") }, { en: "The stout acorns of the second year turn red-brown in their flat cups and drop; the top begins to bronze.", de: "Die gedrungenen Eicheln des zweiten Jahres werden in ihren flachen Bechern rotbraun und fallen; der Wipfel beginnt bronzen zu werden." }),
    stage(plant, "autumn-colour", crown(look(1, 1, [G, F, T, A, OB]), look(1, 1, [F, T, A, O, S]), look(1, 1, [T, A, O, S, R]), look(1, 1, [G, G, F, T, A]), { low: look(1, 1, [G, G, F, T, A]), mid: look(1, 1, [G, F, T, A, O]), top: look(1, 1, [F, T, A, O, S]) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), acorns: look([0.3, 0], 1, "red-oak-acorn"), litter: look([0.12, 0.3], 1, ["red-oak-litter-old", "red-oak-litter"]) }, { en: "Deep red in the top, scarlet and orange below, orange-brown in the low and inner crown.", de: "Tiefrot im Wipfel, scharlachrot und orange darunter, orangebraun in der unteren und inneren Krone." }),
    stage(plant, "leaf-fall", crown(look(lingering, shrinking, [OB, U]), look(lingering, shrinking, [S, U]), look(lingering, shrinking, [R, R, U]), look(hollowing, [1, 0.8, 0.6, 0.6, 0.6], [A, OB, U]), { low: look(hollowing, [1, 0.8, 0.6, 0.6, 0.6], [A, OB, U]), mid: look(hollowing, [1, 0.8, 0.6, 0.6, 0.6], [O, OB, U]), top: look(hollowing, [1, 0.8, 0.6, 0.6, 0.6], [S, R, U]) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look([0, 1]), acornlets: look([0, 1]), "kept-leaves": look([0, 0.7], 1, ["red-oak-leaf-russet", "red-oak-leaf-kept"]), "late-tufts": look([0, 0.7, 1, 0.8, 0.25], [0.7, 1, 1, 0.9, 0.7], [OB, U, U]), litter: look([0.3, 1], 1, "red-oak-litter") }, { en: "The leathery leaves turn russet and fall late; this year's acornlets and next year's buds show on the bare twigs.", de: "Das ledrige Laub wird rostbraun und fällt spät; an den kahlen Zweigen zeigen sich die Eichelansätze dieses Jahres und die Knospen fürs nächste." }),
  ],
  weather: {
    snow: { tissues: { "leaves-low": { share: 1, size: 1, material: "red-oak-snow" }, "leaves-mid": { share: 1, size: 1, material: "red-oak-snow" }, "leaves-top": { share: 1, size: 1, material: "red-oak-snow" }, "hearts-low": { share: 1, size: 1, material: "red-oak-snow" }, "hearts-mid": { share: 1, size: 1, material: "red-oak-snow" }, "hearts-top": { share: 1, size: 1, material: "red-oak-snow" }, "leaves-shade": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; foliage, where there is any, whitens.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiß." } },
    drought: { tissues: { "leaves-low": { share: 0.9, size: 0.96, material: "red-oak-leaf-dry" }, "leaves-mid": { share: 0.85, size: 0.95, material: "red-oak-leaf-dry" }, "leaves-top": { share: 0.75, size: 0.93, material: "red-oak-leaf-dry" }, "hearts-low": { share: 0.9, size: 0.96, material: "red-oak-leaf-dry" }, "hearts-mid": { share: 0.85, size: 0.95, material: "red-oak-leaf-dry" }, "hearts-top": { share: 0.75, size: 0.93, material: "red-oak-leaf-dry" }, "leaves-shade": { share: 0.8, size: 0.95 } }, parts: [], notes: { en: "Leaf margins brown and leaves are shed early, the top first.", de: "Die Blattränder bräunen, das Laub fällt früh, zuerst im Wipfel." } },
    frost: { tissues: { "leaves-low": { share: 0.65, size: 0.8, material: "red-oak-leaf-frost" }, "leaves-mid": { share: 0.75, size: 0.85, material: "red-oak-leaf-frost" }, "leaves-top": { share: 0.85, size: 0.9, material: "red-oak-leaf-frost" }, "hearts-low": { share: 0.65, size: 0.8, material: "red-oak-leaf-frost" }, "hearts-mid": { share: 0.75, size: 0.85, material: "red-oak-leaf-frost" }, "hearts-top": { share: 0.85, size: 0.9, material: "red-oak-leaf-frost" }, "leaves-shade": { share: 0.8, size: 0.9, material: "red-oak-leaf-frost" } }, parts: [], notes: { en: "A late frost blackens the soft young leaves, most on the low limbs.", de: "Spätfrost schwärzt das weiche junge Laub, am stärksten an den unteren Ästen." } },
  },
  swatches: swatchesFor({ "red-oak-bark": "bark", "red-oak-bark-young": "bark", "red-oak-wood": "wood", "red-oak-leaf-sun": "green", "red-oak-leaf-shade": "green", "red-oak-bud": "copper", "red-oak-bud-swell": "brown", "red-oak-leaf-unfolding": "pink", "red-oak-leaf-gold": "straw", "red-oak-leaf-young": "green-pale", "red-oak-leaf-late": "green", "red-oak-leaf-flush": "yellow", "red-oak-leaf-turning": "yellow", "red-oak-leaf-amber": "yellow", "red-oak-leaf-orange": "orange", "red-oak-leaf-red": "red", "red-oak-leaf-scarlet": "red", "red-oak-leaf-orange-brown": "orange", "red-oak-leaf-russet": "copper", "red-oak-leaf-kept": "brown", "red-oak-leaf-dry": "straw", "red-oak-leaf-frost": "dark", "red-oak-catkin": "straw", "red-oak-catkin-spent": "brown", "red-oak-acorn-green": "green-pale", "red-oak-acorn": "brown", "red-oak-acorn-cup": "bark-pale", "red-oak-litter": "copper", "red-oak-litter-old": "brown", "red-oak-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

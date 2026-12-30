/** 🌸️ The seasons of the Chinese wisteria on its pergola (Wisteria sinensis): `node wisteria-pergola.ts [out.json]` writes `🗂️catalog/🌳️vegetation/wisteria-pergola/🍂️season/🔣️.json`.
 *
 * Habit after the sources named in `../../report-m06.md`: grey stems that twine anticlockwise, a framework of arms tied over the rafters, short spurs on the old wood that carry the flower buds; scaly tassels lengthen into racemes of 20 to 30 cm that open almost at once, before and with the bronze young leaves; long twining whips in summer, velvety pods that hang into winter, butter-yellow leaflets in autumn.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./common.ts — spurs, stalks
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, fruit, leaves, litter, look, nodes, outline, part, readPlant, rnd, SCALES, snow, stage, sway, take, tint, tips, twigSolids, vine, writeSeason, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";
import { drifts, stalked } from "../f05/lib.ts";
import { loose, spurs, stalks, swatches } from "./common.ts";

const plant = readPlant("wisteria-pergola");
const TOP = 2.925;
const wavy = (key: string, points: readonly Vec[]): Vec[] => points.flatMap((p, i) => (i === 0 ? [p] : [[(points[i - 1]![0] + p[0]) / 2 + 0.06 * sway(`${key}/${i}/x`), TOP + 0.004, (points[i - 1]![2] + p[2]) / 2 + 0.1 * sway(`${key}/${i}/z`)] as Vec, p]));
const stem = (s: Scale, key: string, bone: string, path: readonly Vec[], radiusM: number, tipRadiusM: number, windM: number, turnM: number, stepM = 0.16): Twig => {
  const made = vine(plant, s, { key, bone, path, radiusM, tipRadiusM, windM, turnM, stepM });
  return { ...made, radii: made.radii.map((_, i, all) => radiusM + (tipRadiusM - radiusM) * (i / (all.length - 1)) ** 0.8) };
};
const leaders = (s: Scale): Twig[] => [
  stem(s, "leader-r", "leader-r", [[1.3, 2.92, -0.84], [1.18, 2.925, -0.9], [0.5, 2.925, -0.9], [-0.6, 2.925, -0.9], [-1.6, 2.92, -0.9]], s === 500 ? 0.05 : 0.03, s === 500 ? 0.05 : 0.02, 0.012, 0.8),
  stem(s, "leader-x", "leader-x", [[1.3, 2.92, -0.82], [1.3, 2.925, 0], [1.3, 2.92, 0.9]], s === 500 ? 0.05 : 0.03, s === 500 ? 0.05 : 0.022, 0.012, 0.8),
];
const ARMS: readonly { readonly key: string; readonly bone: string; readonly from: Vec; readonly through: readonly Vec[]; readonly least: Scale }[] = [
  { key: "arm-1", bone: "leader-x", from: [1.3, 2.92, -0.3], through: [[0.6, TOP, -0.3], [-0.5, TOP, -0.36], [-1.45, TOP, -0.3]], least: 500 },
  { key: "arm-2", bone: "leader-x", from: [1.3, 2.92, 0.15], through: [[1.2, TOP, 0.15], [0, TOP, 0.15], [-1.2, TOP, 0.15], [-1.55, TOP, 0.2]], least: 500 },
  { key: "arm-3", bone: "leader-x", from: [1.3, 2.92, 0.45], through: [[0.3, TOP, 0.56], [-0.6, TOP, 0.45], [-1.0, TOP, 0.56]], least: 100 },
  { key: "arm-4", bone: "leader-x", from: [1.3, 2.92, 0.78], through: [[0.6, TOP, 0.78], [-0.4, TOP, 0.84], [-1.2, TOP, 0.78], [-1.5, TOP, 0.74]], least: 200 },
  { key: "arm-5", bone: "leader-x", from: [1.3, 2.92, 0.9], through: [[1.2, TOP, 1.2], [0.2, TOP, 1.16], [-0.6, TOP, 1.2], [-1.0, TOP, 1.24]], least: 500 },
  { key: "arm-6", bone: "leader-r", from: [1.25, 2.92, -0.9], through: [[1.2, TOP, -1.2], [0.5, TOP, -1.24], [0.1, TOP, -1.2]], least: 200 },
  { key: "arm-7", bone: "leader-r", from: [-1.05, 2.92, -0.9], through: [[-1.2, TOP, -1.2], [-1.6, TOP, -1.26]], least: 100 },
];
const arms = (s: Scale): Twig[] => ARMS.filter((a) => s <= a.least).map((a) => stem(s, a.key, a.bone, [a.from, ...wavy(a.key, a.through)], 0.014, 0.007, 0.006, 0.5));
const WHIPS: readonly { readonly key: string; readonly bone: string; readonly from: Vec; readonly out: Vec }[] = [
  { key: "whip-1", bone: "leader-x", from: [-1.45, TOP, -0.3], out: [-1, 0, -0.2] }, { key: "whip-2", bone: "leader-x", from: [-1.55, TOP, 0.2], out: [-1, 0, 0.3] },
  { key: "whip-3", bone: "leader-x", from: [-1.5, TOP, 0.74], out: [-0.8, 0, 0.6] }, { key: "whip-4", bone: "leader-x", from: [-1.0, TOP, 1.24], out: [-0.3, 0, 1] },
  { key: "whip-5", bone: "leader-x", from: [0.2, TOP, 1.16], out: [0.2, 0, 1] }, { key: "whip-6", bone: "leader-r", from: [0.1, TOP, -1.2], out: [-0.2, 0, -1] },
  { key: "whip-7", bone: "leader-r", from: [-1.6, TOP, -1.26], out: [-0.7, 0, -0.7] }, { key: "whip-8", bone: "leader-x", from: [1.3, 2.92, 0.9], out: [0.9, 0, 0.5] },
  { key: "whip-9", bone: "leader-r", from: [1.2, TOP, -1.2], out: [0.8, 0, -0.6] },
];
const whips = (s: Scale): Twig[] => WHIPS.slice(0, s === 50 ? 9 : 6).map((w) => {
  const n = Math.hypot(w.out[0], w.out[2]);
  const [ox, oz] = [w.out[0] / n, w.out[2] / n];
  const reach = 0.55 + 0.45 * rnd(`${w.key}/reach`);
  const at = (run: number, rise: number): Vec => [w.from[0] + ox * run * reach, w.from[1] + rise, w.from[2] + oz * run * reach];
  return stem(s, w.key, w.bone, [w.from, at(0.12, 0.14), at(0.3, 0.26), at(0.55, 0.3), at(0.8, 0.2), at(1.0, 0.02), at(1.12, -0.25)], s === 50 ? 0.005 : 0.01, s === 50 ? 0.005 : 0.01, 0.02, 0.24, 0.04);
});
const wood = { material: "wisteria-wood", tone: 0.3 };
const frame = Object.fromEntries(SCALES.map((s) => [s, { leaders: leaders(s), arms: arms(s), whips: s <= 100 ? whips(s) : [] }])) as unknown as Record<Scale, { leaders: Twig[]; arms: Twig[]; whips: Twig[] }>;
const along = (s: Scale, everyM: number): Site[] => nodes(plant, frame[s].arms, { everyM, phyllotaxis: "alternate", angleDeg: 78, from: 0.06, to: 0.98, divergenceDeg: 160 });
const short = { 50: spurs(along(50, 0.09), { lengthM: 0.07, radiusM: 0.0055, sag: 0.9 }), 100: spurs(take(along(100, 0.24), 48), { lengthM: 0.1, radiusM: 0.0105, sag: 0.9 }), 200: [], 500: [] } as Record<Scale, Twig[]>;
const places = (s: Scale): Site[] => (s <= 100 ? tips(plant, short[s]) : nodes(plant, frame[s].arms, { everyM: s === 200 ? 0.34 : 0.75, phyllotaxis: "alternate", angleDeg: 80, from: 0.1, to: 0.98, divergenceDeg: 160 }));

const bud = { material: "wisteria-bud", tone: 0.3 };
const lilac = { material: "wisteria-flower", tone: 0.7 };
const young = { material: "wisteria-leaf-bronze", tone: 0.62 };
const pod = { material: "wisteria-pod", tone: 0.5 };
const stalk = { material: "wisteria-stalk", tone: 0.66 };
const fallen = { material: "wisteria-litter", tone: 0.72 };
const shed = { material: "wisteria-petal", tone: 0.8 };
const cold = { material: "wisteria-snow", tone: 0.96 };
const leaf = outline({ kind: "pinnate", lengthM: 0.26, widthM: 0.15, leaflets: 7, stalk: 0.16 });
const leafCoarse = outline({ kind: "pinnate", lengthM: 0.3, widthM: 0.18, leaflets: 7, stalk: 0.16 });
const timber = (s: Scale): Wood[] => [...[0, 1, 2, 3, 4, 5].map((k) => ({ id: `rafter-${k + 1}`, bone: "rafters", material: "timber-c24", path: [[-1.5 + 0.6 * k, 2.882, -1.4], [-1.5 + 0.6 * k, 2.882, 0], [-1.5 + 0.6 * k, 2.882, 1.4]] as Vec[], radii: [0.03, 0.03, 0.03] })), ...(s <= 100 ? [{ id: "beam-l", bone: "beam-l", z: 1 }, { id: "beam-r", bone: "beam-r", z: -1 }].map((b) => ({ id: b.id, bone: b.bone, material: "timber-c24", path: [[-1.8, 2.712, b.z], [0, 2.712, b.z], [1.8, 2.712, b.z]] as Vec[], radii: [0.04, 0.04, 0.04] })) : [])];

const parts = [
  part("leaders", { en: "Twisting leaders in place of the straight ones of the asset", de: "Gewundene Leittriebe anstelle der geraden des Assets" }, "base", 0, Object.fromEntries(SCALES.map((s) => [s, twigSolids(plant, frame[s].leaders, { ...wood, prefix: "lead" }, false)])), { en: "Both leaders at every scale, 6 cm thinning to 4 cm, winding 12 mm about the line of the asset every 80 cm; at 1:200 and 1:500 they are slender and drawn as lines, as in the asset.", de: "Beide Leittriebe in jedem Massstab, 6 cm auf 4 cm verjüngt, alle 80 cm um 12 mm um die Linie des Assets gewunden; in 1:200 und 1:500 sind sie schlank und als Linien gezeichnet, wie im Asset." }, "wood"),
  part("arms", { en: "Framework arms tied across the rafters", de: "Gerüstäste, quer über die Sparren gebunden" }, "base", 9, Object.fromEntries(SCALES.map((s) => [s, twigSolids(plant, frame[s].arms, { ...wood, prefix: "arm" }, false)])), { en: "1:50 and 1:100: seven arms of 28 mm thinning to 14 mm that leave the leaders and run across the rafters and under the leaf mat, 1:100 in the same thickness as slender lines; 1:200: five arms; 1:500: three arms as hairlines that carry the racemes.", de: "1:50 und 1:100: sieben Äste von 28 mm auf 14 mm verjüngt, die von den Leittrieben abgehen und quer über die Sparren unter der Laubdecke laufen, in 1:100 in gleicher Stärke als schlanke Linien; 1:200: fünf Äste; 1:500: drei Äste als Haarlinien, die die Trauben tragen." }, "wood"),
  part("spurs", { en: "Short flowering spurs on the arms", de: "Kurze Blütensporne an den Gerüstästen" }, "base", 0.6, { 50: twigSolids(plant, short[50], { ...wood, prefix: "spur" }, false), 100: twigSolids(plant, short[100], { ...wood, prefix: "spur" }, false) }, { en: "1:50: a stubby spur of 5 to 9 cm every 9 cm along the arms, 11 mm thick; 1:100: 48 spurs of 10 cm at 21 mm; 1:200 and 1:500: below the printable feature, racemes hang from the arms.", de: "1:50: alle 9 cm ein gedrungener Sporn von 5 bis 9 cm an den Gerüstästen, 11 mm stark; 1:100: 48 Sporne von 10 cm mit 21 mm; 1:200 und 1:500: unter der druckbaren Grösse, die Trauben hängen an den Ästen." }, "wood"),
  part("buds", { en: "Brown winter buds on the spurs", de: "Braune Winterknospen an den Spornen" }, "base", 0.05, { 50: buds(plant, 50, places(50), { ...bud, prefix: "bud", lengthM: 0.013, widthM: 0.0105, pressed: 0.2 }) }, { en: "1:50: one pointed bud of 8 mm, drawn 13 by 10.5 mm, at the tip of every spur; coarser scales: below the printable feature.", de: "1:50: eine spitze Knospe von 8 mm, 13 mal 10,5 mm gezeichnet, an der Spitze jedes Sporns; gröbere Massstäbe: unter der druckbaren Grösse." }),
  part("tassels", { en: "Scaly flower tassels before the racemes lengthen", de: "Schuppige Blütenquasten, bevor sich die Trauben strecken" }, "base", 1, {
    50: blossom(plant, 50, take(places(50), 150, "chance", { seed: "raceme" }), { material: "wisteria-tassel", tone: 0.5, prefix: "tassel", form: "mass", flowerM: 0.026, lengthM: 0.075, widthM: 0.03, hang: 1 }),
    100: blossom(plant, 100, take(places(100), 44, "chance", { seed: "raceme" }), { material: "wisteria-tassel", tone: 0.5, prefix: "tassel", form: "mass", flowerM: 0.03, lengthM: 0.09, widthM: 0.04, hang: 1 }),
    200: blossom(plant, 200, take(places(200), 30, "chance", { seed: "raceme" }), { material: "wisteria-tassel", tone: 0.5, prefix: "tassel", form: "mass", flowerM: 0.04, lengthM: 0.1, widthM: 0.05, hang: 1 }),
  }, { en: "1:50: one hanging tassel of 7.5 by 3 cm at each of the 150 spur tips that will carry a raceme, a part of its own at full size, because a raceme scaled down to a bud loses its spur where it touches a rafter; 1:100: 44 tassels of 9 cm; 1:200: 30 of 10 cm; 1:500: below the printable feature.", de: "1:50: eine hängende Quaste von 7,5 mal 3 cm an jeder der 150 Spornspitzen, die eine Traube tragen werden, als eigener Teil in voller Grösse, weil eine zur Knospe verkleinerte Traube ihren Sporn verliert, wo sie einen Sparren berührt; 1:100: 44 Quasten von 9 cm; 1:200: 30 von 10 cm; 1:500: unter der druckbaren Grösse." }, "racemes"),
  part("racemes", { en: "Flower tassels that lengthen into hanging racemes", de: "Blütenquasten, die sich zu hängenden Trauben strecken" }, "base", 14, {
    50: stalked(plant, take(places(50), 150, "chance", { seed: "raceme" }), blossom(plant, 50, take(places(50), 150, "chance", { seed: "raceme" }), { ...lilac, prefix: "bloom", form: "raceme", flowerM: 0.05, count: 11, lengthM: 0.27, widthM: 0.075, hang: 1 }), { ...lilac, prefix: "rachis", lengthM: 0.24, radiusM: 0.004 }),
    100: blossom(plant, 100, take(places(100), 44, "chance", { seed: "raceme" }), { ...lilac, prefix: "bloom", form: "mass", flowerM: 0.06, lengthM: 0.28, widthM: 0.08, hang: 1 }),
    200: blossom(plant, 200, take(places(200), 30, "chance", { seed: "raceme" }), { ...lilac, prefix: "bloom", form: "mass", flowerM: 0.1, lengthM: 0.3, widthM: 0.11, hang: 1 }),
    500: blossom(plant, 500, take(places(500), 11, "chance", { seed: "raceme" }), { ...lilac, prefix: "bloom", form: "mass", flowerM: 0.2, lengthM: 0.36, widthM: 0.24, hang: 1 }),
  }, { en: "The racemes take over from the tassels spur by spur, at full length: scaled down, a raceme that touches a rafter would come off its spur. 1:50: 150 racemes of 27 cm, plumb from the spur tips, their flowers drawn as eleven groups of 5 cm on a spiral, on a rachis of 8 mm, so that a raceme prints lilac and not as a string of dots and stays on its spur when it is scaled down to the tassel; 1:100: 44 hanging masses of 28 by 8 cm; 1:200: 30 masses of 30 by 11 cm from the arms; 1:500: 11 masses of 36 by 24 cm.", de: "Die Trauben lösen die Quasten Sporn um Sporn in voller Länge ab: Verkleinert käme eine Traube, die einen Sparren berührt, von ihrem Sporn los. 1:50: 150 Trauben von 27 cm, lotrecht an den Spornspitzen, ihre Blüten als elf Gruppen von 5 cm auf einer Spirale gezeichnet, an einer Spindel von 8 mm, damit eine Traube lila druckt und nicht als Punktreihe und an ihrem Sporn bleibt, wenn sie zur Quaste verkleinert wird; 1:100: 44 hängende Massen von 28 mal 8 cm; 1:200: 30 Massen von 30 mal 11 cm an den Gerüstästen; 1:500: 11 Massen von 36 mal 24 cm." }, "racemes"),
  part("second-bloom", { en: "A few small second racemes in summer", de: "Einzelne kleine Nachblüten im Sommer" }, "base", 0.3, {
    50: stalked(plant, take(places(50), 9, "chance", { seed: "second" }), blossom(plant, 50, take(places(50), 9, "chance", { seed: "second" }), { ...lilac, prefix: "rebloom", form: "raceme", flowerM: 0.04, count: 7, lengthM: 0.15, widthM: 0.06, hang: 1 }), { ...lilac, prefix: "restalk", lengthM: 0.13, radiusM: 0.004 }),
    100: blossom(plant, 100, take(places(100), 6, "chance", { seed: "second" }), { ...lilac, prefix: "rebloom", form: "mass", flowerM: 0.05, lengthM: 0.16, widthM: 0.06, hang: 1 }),
  }, { en: "1:50: nine racemes of 15 cm at spur tips, seven groups of flowers each, that come and go in the stage of the pods; 1:100: six hanging masses of 16 by 6 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: neun Trauben von 15 cm an Spornspitzen, je sieben Blütengruppen, die in der Phase der Hülsen kommen und gehen; 1:100: sechs hängende Massen von 16 mal 6 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "racemes"),
  part("leaf-tufts", { en: "Pinnate leaves at the spur tips", de: "Fiederblätter an den Spornspitzen" }, "base", 3, {
    50: leaves(plant, 50, take(places(50), 70, "chance", { seed: "tuft" }), { ...young, prefix: "tuft", blade: leaf, count: 3, stepDeg: 137.5, spreadDeg: 60, droop: 0.15 }),
    100: leaves(plant, 100, take(places(100), 36, "chance", { seed: "tuft" }), { ...young, prefix: "tuft", blade: leafCoarse, count: 3, stepDeg: 137.5, spreadDeg: 60, droop: 0.15 }),
  }, { en: "1:50: three leaves of 26 cm at 70 spur tips, as sheets with the outline of seven leaflets (the 7 to 13 of the species drawn as seven broad ones); 1:100: three leaves with seven leaflets at 36 spurs; 1:200 and 1:500: the leaf mat of the plant alone.", de: "1:50: drei Blätter von 26 cm an 70 Spornspitzen, als Blätter mit dem Umriss von sieben Fiedern (die 7 bis 13 der Art als sieben breite gezeichnet); 1:100: drei Blätter mit sieben Fiedern an 36 Spornen; 1:200 und 1:500: allein die Laubdecke der Pflanze." }, "leaves"),
  part("flush", { en: "Tufts of unfolding leaves along the arms", de: "Büschel sich entfaltender Blätter entlang der Gerüstäste" }, "base", 2, {
    50: blossom(plant, 50, take(along(50, 0.1), 120, "chance", { seed: "flush" }), { ...young, prefix: "flush", form: "mass", flowerM: 0.08, lengthM: 0.19, widthM: 0.11, hang: 0 }),
    100: blossom(plant, 100, take(along(100, 0.18), 70, "chance", { seed: "flush" }), { ...young, prefix: "flush", form: "mass", flowerM: 0.1, lengthM: 0.24, widthM: 0.14, hang: 0 }),
    200: blossom(plant, 200, take(places(200), 30, "chance", { seed: "flush" }), { ...young, prefix: "flush", form: "mass", flowerM: 0.14, lengthM: 0.3, widthM: 0.18, hang: 0 }),
  }, { en: "1:50: the folded bronze leaves of a node together as one body of 19 by 11 cm at 120 nodes of the arms; they grow from a third while the racemes hang, are lost in the leaf mat when it closes and are what stays last when the leaflets fall; 1:100: 70 tufts of 24 cm; 1:200: 30 of 30 cm; 1:500: below the printable feature.", de: "1:50: die gefalteten bronzenen Blätter eines Knotens zusammen als ein Körper von 19 mal 11 cm an 120 Knoten der Gerüstäste; sie wachsen von einem Drittel an, während die Trauben hängen, gehen in der Laubdecke auf, wenn sie sich schliesst, und bleiben als Letztes, wenn die Fiedern fallen; 1:100: 70 Büschel von 24 cm; 1:200: 30 von 30 cm; 1:500: unter der druckbaren Grösse." }, "leaves"),
  part("whips", { en: "Long twining summer shoots", de: "Lange, windende Sommertriebe" }, "base", 0.8, { 50: twigSolids(plant, frame[50].whips, { material: "wisteria-shoot", tone: 0.5, prefix: "whip" }, false), 100: twigSolids(plant, frame[100].whips, { material: "wisteria-shoot", tone: 0.5, prefix: "whip" }, false) }, { en: "1:50: nine whips of about a metre that spiral up from the ends of the arms and droop over the edge, 10 mm; 1:100: six at 20 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: neun Ruten von etwa einem Meter, die sich von den Astenden emporwinden und über den Rand hängen, 10 mm; 1:100: sechs mit 20 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "wood"),
  part("pods", { en: "Velvety pods", de: "Samtige Hülsen" }, "base", 1.2, {
    50: fruit(plant, 50, take(places(50), 18, "chance", { seed: "pod" }), { ...pod, prefix: "pod", form: "pod", sizeM: 0.13, widthM: 0.024, count: 2, stalkM: 0.02, hang: 0.96, spreadDeg: 9 }),
    100: fruit(plant, 100, take(places(100), 12, "chance", { seed: "pod" }), { ...pod, prefix: "pod", form: "pod", sizeM: 0.14, widthM: 0.03, count: 2, stalkM: 0.02, hang: 0.96, spreadDeg: 9 }),
    200: fruit(plant, 200, take(places(200), 8, "chance", { seed: "pod" }), { ...pod, prefix: "pod", form: "mass", sizeM: 0.15, widthM: 0.045, stalkM: 0, hang: 0.96 }),
  }, { en: "1:50: 18 pairs of flattened pods of 13 by 2.4 cm hanging from spurs; 1:100: 12 pairs of 14 by 3 cm; 1:200: eight hanging masses; 1:500: below the printable feature.", de: "1:50: 18 Paare abgeflachter Hülsen von 13 mal 2,4 cm, die an Spornen hängen; 1:100: 12 Paare von 14 mal 3 cm; 1:200: acht hängende Massen; 1:500: unter der druckbaren Grösse." }, "leaves"),
  part("stalks", { en: "Bare leaf stalks after the leaflets have fallen", de: "Kahle Blattspindeln nach dem Fall der Fiedern" }, "base", 0.2, {
    50: stalks(plant, take(places(50), 60, "chance", { seed: "stalk" }), { ...stalk, prefix: "stalk", lengthM: 0.2, radiusM: 0.0015, droop: 0.5 }),
    100: stalks(plant, take(places(100), 30, "chance", { seed: "stalk" }), { ...stalk, prefix: "stalk", lengthM: 0.24, radiusM: 0.003, droop: 0.5 }),
  }, { en: "1:50: 60 bare stalks of 20 cm as hairlines at the spur tips; 1:100: 30; 1:200 and 1:500: below the printable feature.", de: "1:50: 60 kahle Spindeln von 20 cm als Haarlinien an den Spornspitzen; 1:100: 30; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("petals", { en: "Fallen petals under the pergola", de: "Abgefallene Blütenblätter unter der Pergola" }, "centre", 1.5, {
    50: drifts(plant, 50, { ...shed, prefix: "petal", centre: [0, 0, 0], radiusM: 2.1, drifts: 4, rings: 5, leafM: 0.022, widthM: 0.016, density: 0.9 }),
    100: drifts(plant, 100, { ...shed, prefix: "petal", centre: [0, 0, 0], radiusM: 2.1, drifts: 3, rings: 3, leafM: 0.03, widthM: 0.022, density: 0.7 }),
    200: litter(plant, 200, { ...shed, prefix: "petal", centre: [0, 0, 0], radiusM: 1.9, rings: 4, leafM: 0, carpet: true, thicknessM: 0.006 }),
    500: litter(plant, 500, { ...shed, prefix: "petal", centre: [0, 0, 0], radiusM: 1.9, rings: 1, leafM: 0, carpet: true, thicknessM: 0.01 }),
  }, { en: "1:50: four overlapping drifts of petals drawn 22 mm, each strewn in small arcs, so that no circle shows; 1:100: three drifts, drawn 3 cm; 1:200: four patches; 1:500: one disc.", de: "1:50: vier sich überlappende Wehen aus Blütenblättern, 22 mm gezeichnet, jede in kleinen Bögen gestreut, damit sich kein Kreis abzeichnet; 1:100: fünf Wehen, 3 cm gezeichnet; 1:200: vier Flecken; 1:500: eine Scheibe." }),
  part("litter", { en: "Fallen leaflets under the pergola", de: "Abgefallene Fiederblättchen unter der Pergola" }, "centre", 2.5, {
    50: drifts(plant, 50, { ...fallen, prefix: "litter", centre: [0, 0, 0], radiusM: 2.4, drifts: 4, rings: 5, leafM: 0.06, widthM: 0.025, density: 0.8 }),
    100: drifts(plant, 100, { ...fallen, prefix: "litter", centre: [0, 0, 0], radiusM: 2.4, drifts: 3, rings: 3, leafM: 0.07, widthM: 0.035, density: 0.7 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", centre: [0, 0, 0], radiusM: 2.1, rings: 5, leafM: 0, carpet: true, thicknessM: 0.008 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", centre: [0, 0, 0], radiusM: 2.2, rings: 1, leafM: 0, carpet: true, thicknessM: 0.012 }),
  }, { en: "1:50: four overlapping drifts of leaflets of 60 by 25 mm, each strewn in small arcs; 1:100: five drifts; 1:200: five patches; 1:500: one disc.", de: "1:50: vier sich überlappende Wehen aus Fiederblättchen von 60 mal 25 mm, jede in kleinen Bögen gestreut; 1:100: fünf Wehen; 1:200: fünf Flecken; 1:500: eine Scheibe." }),
  part("snow", { en: "Snow on rafters, beams, leaders and arms", de: "Schnee auf Sparren, Pfetten, Leittrieben und Gerüstästen" }, "centre", 60, Object.fromEntries(SCALES.map((s) => [s, snow(plant, s, { ...cold, prefix: "snow", on: [...timber(s), ...frame[s].leaders, ...(s <= 100 ? frame[s].arms : [])], depthM: s === 500 ? 0.1 : s === 200 ? 0.07 : 0.06, minRadiusM: 0.012 })])), { en: "1:50 and 1:100: a ridge of 6 cm on every rafter, both beams, the leaders and the arms; 1:200: 7 cm on rafters and leaders; 1:500: 10 cm on rafters and leaders.", de: "1:50 und 1:100: ein 6 cm hoher Grat auf jedem Sparren, beiden Pfetten, den Leittrieben und den Gerüstästen; 1:200: 7 cm auf Sparren und Leittrieben; 1:500: 10 cm auf Sparren und Leittrieben." }),
];

const hidden = { "straight-leaders": look(0), racemes: look(0) };
type L = ReturnType<typeof look>;
const mat = (leaves: L, crests: L) => ({ leaves, "leaf-crests": crests, ...hidden });
const bare = mat(look(0), look(0));
const woody = { leaders: look(1), arms: look(1), spurs: look(1) };
const season: Season = {
  asset: "wisteria-pergola",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Framework, spurs and organs laid by hand over the rafters of the asset with the season kit and tuned by eye against descriptions of Wisteria sinensis through the year (sources in the ticket report). The straight leaders of the asset are replaced by twisting ones; its 39 racemes in 13 stacked clusters cannot grow from a bud or thin without coming apart, so they are hidden and every raceme is one organ on a spur.", de: "Gerüst, Sporne und Organe von Hand mit dem Jahreszeiten-Baukasten über die Sparren des Assets gelegt und nach Augenmass an Beschreibungen von Wisteria sinensis im Jahreslauf abgestimmt (Quellen im Ticketbericht). Die geraden Leittriebe des Assets sind durch gewundene ersetzt; seine 39 Trauben in 13 gestapelten Büscheln können weder aus einer Knospe wachsen noch ausdünnen, ohne zu zerfallen, sie sind deshalb ausgeblendet, und jede Traube ist ein Organ an einem Sporn." } },
  poses: { "flowering-calm": { en: "Calm", de: "Windstill" }, breezy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Storm", de: "Sturm" } },
  summary: { en: "An old Chinese wisteria (Wisteria sinensis) on a freestanding timber pergola 3.6 m by 2.8 m: four C24 posts of 140 mm, two beams of 80 by 200 mm at 2.55 m and six rafters of 60 by 160 mm. The trunk of two stems twines anticlockwise up beside the front right post, two leaders and a framework of spurred arms run over the rafters and carry the leaf mat. The pergola is passive structure; plant and pergola are one asset.", de: "Eine alte Chinesische Glyzinie (Wisteria sinensis) an einer freistehenden Holzpergola von 3,6 m mal 2,8 m: vier Pfosten C24 von 140 mm, zwei Pfetten von 80 mal 200 mm in 2,55 m Höhe und sechs Sparren von 60 mal 160 mm. Der Stamm aus zwei Trieben windet sich links herum neben dem vorderen rechten Pfosten empor, zwei Leittriebe und ein Gerüst aus Ästen mit Spornen laufen über die Sparren und tragen die Laubdecke. Die Pergola ist passive Struktur; Pflanze und Pergola sind ein Asset." },
  materials: [
    tint("wisteria-bud", { en: "Brown bud scales", de: "Braune Knospenschuppen" }, "#6c5646", { emissivity: 0.95 }),
    tint("wisteria-tassel", { en: "Scaly grey-violet flower tassels", de: "Schuppige, grauviolette Blütenquasten" }, "#8b8294"),
    tint("wisteria-flower-deep", { en: "Opening violet flowers", de: "Aufgehende violette Blüten" }, "#8170ad"),
    tint("wisteria-flower-faded", { en: "Fading pale lilac flowers", de: "Verblassende, helllila Blüten" }, "#bcb3d0"),
    tint("wisteria-flower-spent", { en: "Spent, browning racemes", de: "Verblühte, bräunende Trauben" }, "#a69b86"),
    tint("wisteria-leaf-bronze", { en: "Bronze-green unfolding leaflets", de: "Bronzegrün entfaltende Fiedern" }, "#a29a5c"),
    tint("wisteria-leaf-fresh", { en: "Fresh green leaflets", de: "Frischgrüne Fiedern" }, "#8cb15c"),
    tint("wisteria-leaf-dark", { en: "Dark summer leaflets", de: "Dunkle Sommerfiedern" }, "#4f7943"),
    tint("wisteria-leaf-turning", { en: "Summer leaflets with a first yellow cast", de: "Sommerfiedern mit erstem Gelbstich" }, "#7b9a48"),
    tint("wisteria-leaf-lime", { en: "Lime-green turning leaflets", de: "Lindgrüne, sich färbende Fiedern" }, "#aebd52"),
    tint("wisteria-leaf-lemon", { en: "Greenish yellow leaflets", de: "Grünlich gelbe Fiedern" }, "#cfcb5c"),
    tint("wisteria-leaf-yellow", { en: "Butter-yellow autumn leaflets", de: "Buttergelbe Herbstfiedern" }, "#dbc968"),
    tint("wisteria-leaf-butter", { en: "Pale butter-yellow leaflets about to fall", de: "Blass buttergelbe Fiedern kurz vor dem Fall" }, "#e6da94"),
    tint("wisteria-leaf-dry", { en: "Limp, yellowing leaflets in drought", de: "Schlaffe, vergilbende Fiedern bei Trockenheit" }, "#a8a05f"),
    tint("wisteria-leaf-frost", { en: "Leaves and buds browned by late frost", de: "Vom Spätfrost gebräuntes Laub und Knospen" }, "#5a5038"),
    tint("wisteria-shoot", { en: "Olive-brown twining shoots", de: "Olivbraune Windetriebe" }, "#87805c", { emissivity: 0.95 }),
    tint("wisteria-pod-green", { en: "Velvety grey-green pods", de: "Samtige, graugrüne Hülsen" }, "#8d9a70"),
    tint("wisteria-pod", { en: "Velvety grey-brown pods", de: "Samtige, graubraune Hülsen" }, "#877864"),
    tint("wisteria-stalk", { en: "Yellow bare leaf stalks", de: "Gelbe kahle Blattspindeln" }, "#c3b268"),
    tint("wisteria-litter", { en: "Fallen yellow leaflets", de: "Gefallene gelbe Fiedern" }, "#cdbb64"),
    tint("wisteria-petal", { en: "Fallen pale lilac petals", de: "Gefallene helllila Blütenblätter" }, "#bdb3d2"),
    tint("wisteria-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "timber-c24": "#bfa67a", "wisteria-wood": "#857c70", "wisteria-leaf": "#6c964f", "wisteria-flower": "#9a8cc0" },
  tissues: [
    { id: "leaves", title: { en: "Leaf mat over the rafters", de: "Laubdecke über den Sparren" }, materials: ["wisteria-leaf"], ids: [1, 2, 3, 4].flatMap((bay) => [0, 1, 2, 3, 6, 7].map((n) => `canopy-${bay}-${n}$`)), regions: ["leaves"], pivot: "centre" },
    { id: "leaf-crests", title: { en: "Small crests on top of the leaf mat", de: "Kleine Kuppen auf der Laubdecke" }, materials: ["wisteria-leaf"], ids: [1, 2, 3, 4].flatMap((bay) => [4, 5].map((n) => `canopy-${bay}-${n}$`)), pivot: "centre" },
    { id: "racemes", title: { en: "Stacked raceme clusters of the asset, replaced by racemes on spurs", de: "Gestapelte Traubenbüschel des Assets, durch Trauben an Spornen ersetzt" }, materials: ["wisteria-flower"], regions: ["racemes"], pivot: "base" },
    { id: "straight-leaders", title: { en: "Straight leaders of the asset, replaced by twisting ones", de: "Gerade Leittriebe des Assets, durch gewundene ersetzt" }, materials: ["wisteria-wood"], ids: ["leader"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { ...woody, buds: look(1), whips: look([1, 0.45]), pods: look([1, 0.4], 1, "wisteria-pod"), stalks: look([1, 0]), litter: look([1, 0]) }, { en: "Bare grey stems and spurred arms on the pergola, brown buds, a few velvety pods; most whips are cut back.", de: "Kahle graue Stämme und Gerüstäste mit Spornen auf der Pergola, braune Knospen, wenige samtige Hülsen; die meisten Ruten werden zurückgeschnitten." }),
    stage(plant, "bud-swell", bare, { ...woody, buds: look([1, 0.3]), whips: look(0.45), pods: look([0.4, 0.15], 1, "wisteria-pod"), tassels: look([0, 0.6, 1]) }, { en: "Scaly grey-violet tassels of 3 to 8 cm hang from the spurs; no leaves yet.", de: "Schuppige, grauviolette Quasten von 3 bis 8 cm hängen an den Spornen; noch kein Laub." }),
    stage(plant, "flowering", mat(look([0, 0, 0.5, 1], [0.5, 0.5, 0.6, 0.75], ["wisteria-leaf-bronze", "wisteria-leaf-fresh"]), look(0)), { ...woody, buds: look([0.3, 0]), whips: look(0.45), pods: look([0.15, 0], 1, "wisteria-pod"), tassels: look([1, 0.5, 0, 0, 0, 0, 0, 0, 0]), racemes: look([0, 0.5, 1, 1, 1, 1, 1, 1, 0.7], 1, ["wisteria-flower-deep", "wisteria-flower-faded"]), flush: look([0.3, 1, 1], [0.35, 1], ["wisteria-leaf-bronze", "wisteria-leaf-fresh"]), "leaf-tufts": look([0, 1], [0.3, 0.8], ["wisteria-leaf-bronze", "wisteria-leaf-fresh"]), petals: look([0, 0, 0.4, 1]) }, { en: "Racemes of 27 cm take the place of the tassels and open almost at once, violet fading to pale lilac, between bronze leaf tufts; at the end they drop their petals and the first small leaf mats spread over the rafters.", de: "Trauben von 27 cm treten an die Stelle der Quasten und öffnen sich fast gleichzeitig, violett zu helllila verblassend, zwischen bronzenen Blattbüscheln; am Ende werfen sie ihre Blütenblätter ab, und die ersten kleinen Laubpolster breiten sich über die Sparren." }),
    stage(plant, "full-leaf", mat(look(1, [0.75, 1, 1.1], ["wisteria-leaf-fresh", "wisteria-leaf"]), look([0, 0.5, 1], [0.5, 0.8, 1.1], ["wisteria-leaf-fresh", "wisteria-leaf"])), { ...woody, whips: look([0.45, 1]), racemes: look([0.7, 0.2, 0], [1, 0.5], ["wisteria-flower-faded", "wisteria-flower-spent"]), flush: look([1, 0.5, 0], 1, "wisteria-leaf-fresh"), "leaf-tufts": look([1, 0.6], [0.8, 1], ["wisteria-leaf-fresh", "wisteria-leaf"]), petals: look([1, 0], [1, 0.5]), pods: look([0, 0.7], [0.2, 0.8], "wisteria-pod-green") }, { en: "The leaf mat closes; long whips twine out beyond the rafters; the last spent racemes drop.", de: "Die Laubdecke schliesst sich; lange Ruten winden sich über die Sparren hinaus; die letzten verblühten Trauben fallen." }),
    stage(plant, "pods", mat(look(1, 1.1, ["wisteria-leaf", "wisteria-leaf-dark"]), look(1, 1.1, ["wisteria-leaf", "wisteria-leaf-dark"])), { ...woody, whips: look(1), "leaf-tufts": look(0.6, 1, ["wisteria-leaf", "wisteria-leaf-dark"]), pods: look([0.7, 1], [0.8, 1], "wisteria-pod-green"), "second-bloom": look([0, 1, 1, 0], [0.6, 1], ["wisteria-flower-deep", "wisteria-flower-faded"]) }, { en: "Dense dark canopy; velvety green pods hang below it.", de: "Dichte, dunkle Laubdecke; samtig grüne Hülsen hängen darunter." }),
    stage(plant, "autumn-colour", mat(look(1, [1.1, 1.05], ["wisteria-leaf-dark", "wisteria-leaf-dark", "wisteria-leaf-turning", "wisteria-leaf-lime", "wisteria-leaf-lemon", "wisteria-leaf-yellow"]), look([1, 0.8], [1.1, 1], ["wisteria-leaf-dark", "wisteria-leaf-turning", "wisteria-leaf-lime", "wisteria-leaf-lemon", "wisteria-leaf-yellow", "wisteria-leaf-butter"])), { ...woody, whips: look(1), "leaf-tufts": look([0.6, 0.5], 1, ["wisteria-leaf-dark", "wisteria-leaf-lime", "wisteria-leaf-lemon", "wisteria-leaf-butter"]), flush: look([0, 0, 0.5], 1, "wisteria-leaf-butter"), pods: look(1, 1, ["wisteria-pod-green", "wisteria-pod"]), litter: look([0, 0.3]) }, { en: "Leaflets turn butter yellow, pods brown.", de: "Die Fiedern werden buttergelb, die Hülsen braun." }),
    stage(plant, "leaf-fall", mat(look([1, 0.9, 0.5, 0], [1.05, 0.9, 0.7, 0.55], ["wisteria-leaf-yellow", "wisteria-leaf-butter"]), look([0.8, 0, 0, 0], [1, 0.6], "wisteria-leaf-butter")), { ...woody, whips: look(1), "leaf-tufts": look([0.5, 0.3, 0], 1, ["wisteria-leaf-butter", "wisteria-leaf-yellow"]), flush: look([0.5, 0.9, 0.7, 0], [1, 0.8], "wisteria-leaf-butter"), pods: look(1, 1, "wisteria-pod"), litter: look([0.3, 1]), stalks: look([0, 1]), buds: look([0, 1]) }, { en: "Leaflets rain down, the stalks stay a while; framework and brown pods show.", de: "Die Fiedern rieseln, die Spindeln bleiben noch; Gerüst und braune Hülsen werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { leaves: { share: 1, size: 1, material: "wisteria-snow" }, "leaf-crests": { share: 1, size: 1, material: "wisteria-snow" } }, parts: ["snow"], notes: { en: "Snow lies on rafters, beams and the framework; a leaf mat, where there is one, whitens.", de: "Schnee liegt auf Sparren, Pfetten und Gerüst; eine Laubdecke, wo vorhanden, wird weiss." } },
    drought: { tissues: { leaves: { share: 1, size: 0.92, material: "wisteria-leaf-dry" }, "leaf-crests": { share: 0.5, size: 0.9, material: "wisteria-leaf-butter" } }, parts: [], notes: { en: "Leaflets hang limp and yellow early.", de: "Die Fiedern hängen schlaff und vergilben früh." } },
    frost: { tissues: { leaves: { share: 1, size: 0.9, material: "wisteria-leaf-frost" }, "leaf-crests": { share: 0.5, size: 0.9, material: "wisteria-leaf-frost" } }, parts: [], notes: { en: "A late frost browns the unfolding leaves and the flower buds; that year's blossom is lost.", de: "Spätfrost bräunt das austreibende Laub und die Blütenknospen; die Blüte des Jahres fällt aus." } },
  },
  swatches: swatches({
    "timber-c24": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "wisteria-wood": ["neutral-tint", "hull-deep", "shade", "tone-dark", "brown-black"],
    "wisteria-leaf": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "wisteria-flower": ["ultramarine-pale", "magenta", "sky", "white", "burnt-orange"],
    "wisteria-bud": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "wisteria-tassel": ["neutral-tint-pale", "hull-lift", "shade", "tone-dark", "brown-black"],
    "wisteria-flower-deep": ["ultramarine", "magenta", "sky", "tone-light", "burnt-orange-flat"],
    "wisteria-flower-faded": ["ultramarine-pale", "glow", "cream", "white", "cream"],
    "wisteria-flower-spent": ["yellow-ochre-pale", "hull-lift", "shade", "tone-light", "mustard"],
    "wisteria-leaf-bronze": ["yellow-ochre", "hull-lift", "sunflower", "tone-light", "mustard"],
    "wisteria-leaf-fresh": ["sap-green-pale", "holo", "grass", "white", "teal"],
    "wisteria-leaf-dark": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "wisteria-leaf-turning": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "wisteria-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "wisteria-leaf-lemon": ["yellow-ochre-pale", "cyan", "sunflower", "white", "mustard"],
    "wisteria-leaf-butter": ["yellow-ochre-pale", "glow", "sunflower", "white", "cream"],
    "wisteria-leaf-yellow": ["yellow-ochre-pale", "cyan", "sunflower", "white", "mustard-flat"],
    "wisteria-leaf-dry": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "wisteria-leaf-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "wisteria-shoot": ["sap-green", "hull", "shade", "tone-dark", "brown-black"],
    "wisteria-pod-green": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "wisteria-pod": ["neutral-tint", "hull", "shade", "tone-dark", "brown-black"],
    "wisteria-stalk": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "wisteria-litter": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "wisteria-petal": ["ultramarine-pale", "glow", "cream", "white", "cream"],
    "wisteria-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
for (const s of SCALES) { const hanging = loose(plant.levels[s].wood.filter((w) => !w.id.startsWith("leader")), [...frame[s].leaders, ...frame[s].arms, ...short[s], ...frame[s].whips], 0.008); console.log(`1:${s} loose twigs ${hanging.length}`, hanging.slice(0, 8).join(" | ")); }

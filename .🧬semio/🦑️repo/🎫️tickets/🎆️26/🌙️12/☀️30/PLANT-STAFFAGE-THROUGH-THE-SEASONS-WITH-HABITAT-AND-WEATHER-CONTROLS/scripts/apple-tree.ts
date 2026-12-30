/** 🍎️ The seasons of the orchard apple (Malus domestica, full standard): `node apple-tree.ts [out.json]` writes `🗂️catalog/🌳️vegetation/apple-tree/🍂️season/🔣️.json`.
 *
 * Habit after the sources named in `../report-m07.md`: a broad, low crown of crooked limbs that arch outwards, set all along with knobbed fruit spurs; upright year shoots on the upper side of the limbs; woolly buds; pink buds that open white in clusters of five on the spurs together with the leaves; apples in ones to threes on the spurs, windfalls in the grass.
 *
 * @see ./kit/🟦️.ts — the kit
 * Finished by eye (f02): limb ends run on to a point; in flower the outer crown masses are blossom over fresh green ones, with flower clusters, pink buds and leaf rosettes on their skin; the foliage closes under the falling petals; apples hang on the face and the lower rim of the crown; the crown turns and thins in three groups of masses.
 *
 * @see ./m07/lib.ts — spurs, garlands, windfalls
 * @see ./f02/lib.ts — limb ends, places on the crown skin, groups of masses
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, census, fruit, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "./kit/🟦️.ts";
import { asTwigs, cluster, covered, garland, marks, rooted, shortShoots, swatchesFor, windfalls } from "./m07/lib.ts";
import { cloud, filled, leaders, skinSites, turning, reaching, unreached } from "./f02/lib.ts";

const plant = readPlant("apple-tree", { wood: ["apple-bark", "apple-bark-young", "apple-twig"], foliage: ["apple-leaf-sun", "apple-leaf-shade"] });
const per = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;

const habit: Habit = { seed: "apple", spacingM: 0.36, stepM: 0.16, killM: 0.3, inertia: 0.78, light: 0.03, hostRadiusM: 0.125, tipRadiusM: 0.0052, maxLengthM: 1.6, reachM: 1.2, coneDeg: 66, turnDeg: 22, forkDeg: 62, slender: 20, lateralShare: 0.68, reach: 0.9, tip: "straight", lofts: 320, minLengthM: 0.26 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.6, stepM: 0.22, killM: 0.5, tipRadiusM: 0.01, lofts: 120, minLengthM: 0.4 },
  200: { ...habit, spacingM: 0.85, stepM: 0.3, killM: 0.7, tipRadiusM: 0.02, lofts: 60, minLengthM: 0.6, reachM: 2.2, maxLengthM: 2.2 },
  500: { ...habit, spacingM: 1.3, stepM: 0.42, killM: 1.1, tipRadiusM: 0.05, lofts: 22, minLengthM: 0.8, hostRadiusM: 0.3, reachM: 3.4, maxLengthM: 4, coneDeg: 85, forkDeg: 75 },
};
const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("root") && w.id !== "knot";
const led = per((s) => leaders(plant, s, { seed: "apple", minRadiusM: s === 500 ? 0.05 : 0.018, slender: 13, light: 0.05, out: 0.25, tipRadiusM: habits[s].tipRadiusM, from: limbs, wander: 0.12 }));
const coarse = asTwigs(plant.levels[200].wood.filter((w) => limbs(w) && !plant.levels[500].ids.has(w.id) && w.radii[0]! >= 0.028)).map((t) => ({ ...t, key: `coarse/${t.key}`, order: 1, radii: t.radii.map((r) => Math.max(r, 0.05)) }));
const sprung = per((s) => (s === 500 ? [...coarse, ...leaders(plant, 200, { seed: "apple-coarse", minRadiusM: 0.016, slender: 16, light: 0.2, out: 0.2, tipRadiusM: 0.05, from: limbs })] : rooted(plant.levels[s].wood.filter(limbs), [...led[s], ...grow(filled(plant, 0.8), s, habits[s], { from: limbs })])));
const grown = per((s) => (s > 100 ? sprung[s] : [...sprung[s], ...reaching(plant, s, sprung[s], { seed: "apple", tipRadiusM: habits[s].tipRadiusM })]));
const own = per((s) => asTwigs(plant.levels[s].wood.filter((w) => limbs(w) && w.radii[0]! < 0.05)));
const bearing = per((s) => [...own[s], ...grown[s]]);

const spurSites = (s: Scale, everyM: number): Site[] => nodes(plant, bearing[s], { everyM, phyllotaxis: "alternate", divergenceDeg: 144, angleDeg: 68, from: 0.12, to: 0.9 });
const spurs: Record<Scale, Twig[]> = {
  50: shortShoots(plant, 50, take(spurSites(50, 0.15), 115, "chance", { seed: "spur" }), { seed: "spur", lengthM: 0.11, radiusM: 0.0055, kinkDeg: 34, joints: 3, lift: 0.3, endShare: 1.5, vary: 0.45 }),
  100: shortShoots(plant, 100, take(spurSites(100, 0.24), 90, "chance", { seed: "spur" }), { seed: "spur", lengthM: 0.15, radiusM: 0.01, kinkDeg: 30, joints: 2, lift: 0.3, endShare: 1.3, vary: 0.4 }),
  200: [], 500: [],
};
const waterSites = (s: Scale, everyM: number): Site[] => nodes(plant, bearing[s].filter((t) => t.lengthM > 0.9), { everyM, phyllotaxis: "distichous", angleDeg: 80, from: 0.15, to: 0.7 }).filter((site) => site.out[1] > 0.3);
const water: Record<Scale, Twig[]> = {
  50: shortShoots(plant, 50, take(waterSites(50, 0.5), 14, "chance", { seed: "water", least: 0.35 }), { seed: "water", lengthM: 0.48, radiusM: 0.006, kinkDeg: 7, joints: 3, lift: 1.1, endShare: 0.8, vary: 0.55 }),
  100: shortShoots(plant, 100, take(waterSites(100, 0.7), 12, "chance", { seed: "water", least: 0.35 }), { seed: "water", lengthM: 0.52, radiusM: 0.01, kinkDeg: 7, joints: 3, lift: 1.1, endShare: 0.9, vary: 0.55 }),
  200: [], 500: [],
};
const all = per((s) => [...grown[s], ...water[s], ...spurs[s]]);
const inside = per((s) => rooted(plant.levels[s].wood.filter(limbs), all[s].filter((t) => covered(t, plant.levels[s].masses, 0.62))));
const outside = per((s) => all[s].filter((t) => !inside[s].includes(t)));
const fruiting = (s: Scale, count: number): Site[] => take(nodes(plant, own[s], { everyM: 0.2, phyllotaxis: "alternate", angleDeg: 70, from: 0.3, to: 0.95 }), count, "chance", { seed: "late" });

const bark = { material: "apple-twig", tone: 0.3, prefix: "twig" };
const pink = { material: "apple-flower-bud", tone: 0.55 };
const white = { material: "apple-flower", tone: 0.92 };
const young = { material: "apple-leaf-young", tone: 0.62 };
const pome = { material: "apple-fruit-late", tone: 0.4 };
const fallen = { material: "apple-litter", tone: 0.6 };
const petal = { material: "apple-petal-fall", tone: 0.9 };
const cold = { material: "apple-snow", tone: 0.96 };
const string = { 50: { everyM: 0.3, most: 110 }, 100: { everyM: 0.45, most: 100 }, 200: { everyM: 0.7, most: 60 } } as const;
const strung = (s: 50 | 100 | 200) => ({ seed: "bloom", everyM: string[s].everyM, most: string[s].most, from: 0.15, least: 0.1 });
const bloom = (s: 50 | 100 | 200) => ({ ...strung(s), most: Math.round(string[s].most * 1.35) });
const [EARLY, MID, LATE] = turning(plant, "apple-leaf-sun", 3, "apple") as [string[], string[], string[]];
const flowering = new Set([...EARLY, ...MID].map((id) => id.slice(0, -1)));
const blossomMasses = (s: Scale) => plant.levels[s].masses.filter((m) => flowering.has(m.id));
const face = (s: Scale, seed: string, per: number, most: number, lift = 0.25, hang = 0) => skinSites(plant, plant.levels[s].masses.filter((m) => m.material === "apple-leaf-sun"), { seed, per, sinkM: 0.05, lift, most, hang });
const leaf = { material: "apple-leaf-fresh", tone: 0.6 };
const hanging = { material: "apple-fruit", tone: 0.5 };

const parts = [
  part("twigs", { en: "Fruiting wood inside the leaf lobes", de: "Fruchtholz im Inneren der Laublappen" }, "base", 35, {
    50: twigSolids(plant, inside[50], bark), 100: twigSolids(plant, inside[100], bark), 200: twigSolids(plant, inside[200], bark), 500: twigSolids(plant, inside[500], bark),
  }, { en: "The grown branches, year shoots and spurs that lie wholly inside the leaf lobes of the plant: present all year, hidden by the leaves in summer. 1:50: down to shoots of 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm.", de: "Die gewachsenen Zweige, Jahrestriebe und Fruchtspiesse, die ganz in den Laublappen der Pflanze liegen: das ganze Jahr vorhanden, im Sommer vom Laub verdeckt. 1:50: bis zu Trieben von 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm." }, "spur-twig"),
  part("bare-twigs", { en: "Fruiting wood with knobbed spurs and upright year shoots, seen when the crown is open", de: "Fruchtholz mit knotigen Fruchtspiessen und aufrechten Jahrestrieben, sichtbar bei offener Krone" }, "base", 30, {
    50: twigSolids(plant, outside[50], { ...bark, prefix: "bare" }), 100: twigSolids(plant, outside[100], { ...bark, prefix: "bare" }), 200: twigSolids(plant, outside[200], { ...bark, prefix: "bare" }), 500: twigSolids(plant, outside[500], { ...bark, prefix: "bare" }),
  }, { en: "The wood that shows between and in front of the leaf lobes, left out while the crown is closed. 1:50: fruiting branches down to 10 mm, fourteen upright year shoots of half a metre on the upper side of the limbs and 115 kinked fruit spurs of 6 to 16 cm drawn 11 mm thick (true 6 to 8 mm) that swell to the fat woolly flower bud at their end (true 5 to 8 mm, drawn 16 mm); 1:100: the same wood wider apart at 20 mm with 90 spurs of 15 cm; 1:200: the leading branches at 40 mm, no spurs; 1:500: the few limbs at 100 mm that close the outline of the bare crown.", de: "Das Holz, das zwischen und vor den Laublappen sichtbar ist, bei geschlossener Krone weggelassen. 1:50: Fruchtholz bis 10 mm, vierzehn aufrechte, einen halben Meter lange Jahrestriebe auf der Oberseite der Äste und 115 geknickte Fruchtspiesse von 6 bis 16 cm, 11 mm dick gezeichnet (wahr 6 bis 8 mm), die am Ende zur dicken, wolligen Blütenknospe anschwellen (wahr 5 bis 8 mm, 16 mm gezeichnet); 1:100: dasselbe Holz in weiterem Abstand mit 20 mm und 90 Spiessen von 15 cm; 1:200: die führenden Zweige mit 40 mm, ohne Spiesse; 1:500: die wenigen Äste mit 100 mm, die den Umriss der kahlen Krone schliessen." }, "spur-twig"),
  part("flower-buds", { en: "Tight red-pink flower buds", de: "Geschlossene, rotrosa Blütenknospen" }, "base", 2, {
    50: garland(plant, 50, bearing[50], { ...pink, prefix: "knot", organ: "ball", sizeM: 0.03, count: 5, ...strung(50) }),
    100: garland(plant, 100, bearing[100], { ...pink, prefix: "knot", organ: "ball", sizeM: 0.04, count: 5, ...strung(100) }),
    200: garland(plant, 200, bearing[200], { ...pink, prefix: "knot", organ: "ball", sizeM: 0.06, count: 5, ...strung(200) }),
  }, {en: "1:50: on 110 stretches of 30 cm of fruiting wood five knots of pink buds of 3 cm, the bud cluster of a spur each, one solid a stretch; 1:100: 100 stretches of 45 cm with five knots drawn 4 cm; 1:200: 60 stretches of 70 cm with five knots drawn 6 cm; 1:500: below the printable feature.", de: "1:50: auf 110 Abschnitten von 30 cm Fruchtholz je fünf Knäuel rosa Knospen von 3 cm, jedes der Knospenbüschel eines Fruchtspiesses, ein Körper pro Abschnitt; 1:100: 100 Abschnitte von 45 cm mit fünf Knäueln, 4 cm gezeichnet; 1:200: 60 Abschnitte von 70 cm mit fünf Knäueln, 6 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("flowers", { en: "Five-petalled flowers wreathing the fruiting wood", de: "Fünfzählige Blüten rings um das Fruchtholz" }, "base", 8, {
    50: garland(plant, 50, bearing[50], { ...white, prefix: "flower", organ: "cup", sizeM: 0.095, count: 6, ...bloom(50) }),
    100: garland(plant, 100, bearing[100], { ...white, prefix: "flower", organ: "cup", sizeM: 0.11, count: 6, ...bloom(100) }),
    200: garland(plant, 200, bearing[200], { ...white, prefix: "flower", organ: "cup", sizeM: 0.16, count: 6, ...bloom(200) }),
  }, {en: "1:50: on 150 stretches of 30 cm of fruiting wood six flower clusters, each cluster of five flowers of 3 to 4 cm one shallow dome of 9.5 cm facing away from the wood (single flowers of 0.7 mm on paper would be all outline); 1:100: six domes drawn 11 cm on 135 stretches; 1:200: six domes of 16 cm on 80 stretches; 1:500: left out, the blossom and leaf masses carry it.", de: "1:50: auf 150 Abschnitten von 30 cm Fruchtholz je sechs Blütenbüschel, jedes Büschel aus fünf Blüten von 3 bis 4 cm eine flache Kuppe von 9,5 cm, die vom Holz wegweist (Einzelblüten von 0,7 mm auf dem Papier wären nur Umriss); 1:100: sechs Kuppen, 11 cm gezeichnet, auf 135 Abschnitten; 1:200: sechs Kuppen von 16 cm auf 80 Abschnitten; 1:500: weggelassen, die Blüten- und Laubmassen tragen es." }, "leaf-sun"),
  part("rosettes", { en: "Young leaves along the fruiting wood", de: "Junge Blätter entlang des Fruchtholzes" }, "base", 25, {
    50: garland(plant, 50, bearing[50], { ...young, prefix: "rosette", organ: "tuft", sizeM: 0.11, widthM: 0.08, spreadDeg: 50, count: 5, ...strung(50), seed: "leaf", most: 170, least: 0 }),
    100: garland(plant, 100, bearing[100], { ...young, prefix: "rosette", organ: "tuft", sizeM: 0.13, widthM: 0.09, spreadDeg: 50, count: 5, ...strung(100), seed: "leaf", most: 110, least: 0 }),
    200: garland(plant, 200, bearing[200], { ...young, prefix: "rosette", organ: "tuft", sizeM: 0.2, widthM: 0.14, spreadDeg: 50, count: 5, ...strung(200), seed: "leaf", most: 60, least: 0 }),
  }, {en: "1:50: on 120 stretches of 30 cm five leaf rosettes, each rosette of a spur one oval body of 11 by 8 cm standing off the wood; 1:100: five rosettes drawn 13 cm on 110 stretches; 1:200: five of 20 cm on 60 stretches; 1:500: left out, the blossom and leaf masses carry it.", de: "1:50: auf 120 Abschnitten von 30 cm je fünf Blattrosetten, jede Rosette eines Fruchtspiesses ein ovaler Körper von 11 auf 8 cm, der vom Holz absteht; 1:100: fünf Rosetten, 13 cm gezeichnet, auf 110 Abschnitten; 1:200: fünf von 20 cm auf 60 Abschnitten; 1:500: weggelassen, die Blüten- und Laubmassen tragen es." }, "leaf-sun"),
  part("leaf-coat", { en: "Foliage closing under the falling petals", de: "Laub, das sich unter den fallenden Blütenblättern schliesst" }, "centre", 30, per((s) => cloud(plant, blossomMasses(s), { ...leaf, prefix: "coat" }, 0.96)), { en: "The crown masses that were blossom once more, 4 % smaller, as the foliage that grows while the petals fall; every scale takes its own masses. In full leaf the masses of the plant take over.", de: "Die Kronenmassen, die Blüte waren, ein zweites Mal, 4 % kleiner, als das Laub, das wächst, während die Blütenblätter fallen; jeder Massstab nimmt seine eigenen Massen. Im vollen Laub übernehmen die Massen der Pflanze." }, "leaf-sun"),
  part("crown-flowers", { en: "Flower clusters on the face of the crown", de: "Blütenbüschel auf der Kronenoberfläche" }, "base", 6, {
    50: cluster(plant, 50, face(50, "bloom", 4, 150), { ...white, prefix: "posy", flowerM: 0.085, count: 5, stalkM: 0.02, spreadDeg: 52 }),
    100: blossom(plant, 100, face(100, "bloom", 3, 120), { ...white, prefix: "posy", form: "mass", flowerM: 0.14, lengthM: 0.1, widthM: 0.14, hang: 0 }),
    200: blossom(plant, 200, face(200, "bloom", 3, 70), { ...white, prefix: "posy", form: "mass", flowerM: 0.2, lengthM: 0.14, widthM: 0.2, hang: 0 }),
  }, { en: "1:50: 150 clusters of five open flowers, each flower a shallow cup drawn 8.5 cm (true 3 to 4 cm), on the skin of the crown masses; 1:100: a cluster is one dome of 14 cm; 1:200: domes of 20 cm; 1:500: the blossom masses alone.", de: "1:50: 150 Büschel aus fünf offenen Blüten, jede Blüte eine flache Schale, 8,5 cm gezeichnet (wahr 3 bis 4 cm), auf der Haut der Kronenmassen; 1:100: ein Büschel ist eine Kuppe von 14 cm; 1:200: Kuppen von 20 cm; 1:500: allein die Blütenmassen." }, "leaf-sun"),
  part("crown-buds", { en: "Pink buds between the open flowers", de: "Rosa Knospen zwischen den offenen Blüten" }, "base", 1, {
    50: blossom(plant, 50, face(50, "knot", 3, 70), { ...pink, prefix: "pip", form: "mass", flowerM: 0.05, lengthM: 0.06, widthM: 0.05, hang: 0 }),
    100: blossom(plant, 100, face(100, "knot", 2, 70), { ...pink, prefix: "pip", form: "mass", flowerM: 0.07, lengthM: 0.08, widthM: 0.07, hang: 0 }),
  }, { en: "1:50: 70 knots of pink buds of 5 cm on the skin of the crown; 1:100: 70 of 7 cm; coarser: below the printable feature.", de: "1:50: 70 Knäuel rosa Knospen von 5 cm auf der Haut der Krone; 1:100: 70 von 7 cm; gröber: unter der druckbaren Grösse." }, "leaf-sun"),
  part("crown-leaves", { en: "Fresh green leaf rosettes between the flowers", de: "Frischgrüne Blattrosetten zwischen den Blüten" }, "base", 4, {
    50: blossom(plant, 50, face(50, "leaf", 4, 120), { ...leaf, prefix: "frond", form: "mass", flowerM: 0.07, lengthM: 0.11, widthM: 0.07, hang: 0 }),
    100: blossom(plant, 100, face(100, "leaf", 3, 90), { ...leaf, prefix: "frond", form: "mass", flowerM: 0.09, lengthM: 0.14, widthM: 0.09, hang: 0 }),
    200: blossom(plant, 200, face(200, "leaf", 2, 50), { ...leaf, prefix: "frond", form: "mass", flowerM: 0.14, lengthM: 0.2, widthM: 0.14, hang: 0 }),
  }, { en: "1:50: 120 rosettes of young leaves, each one oval body of 11 by 7 cm standing on the skin of the crown; 1:100: 90 of 14 cm; 1:200: 50 of 20 cm; 1:500: left out.", de: "1:50: 120 Rosetten junger Blätter, jede ein ovaler Körper von 11 auf 7 cm auf der Haut der Krone; 1:100: 90 von 14 cm; 1:200: 50 von 20 cm; 1:500: weggelassen." }, "leaf-sun"),
  part("apples", { en: "Apples on the face of the crown", de: "Äpfel auf der Kronenoberfläche" }, "base", 14, {
    50: [...fruit(plant, 50, face(50, "apple", 3, 75, 0.05, 0.75), { ...hanging, prefix: "pome", form: "pome", sizeM: 0.075, widthM: 0.08, count: 1, hang: 0.9 }), ...fruit(plant, 50, face(50, "pair", 2, 40, 0.1, 0.75), { ...hanging, prefix: "pome-pair", form: "pome", sizeM: 0.07, widthM: 0.075, count: 2, spreadDeg: 34, hang: 0.9 })],
    100: fruit(plant, 100, face(100, "apple", 2, 60, 0.05, 0.75), { ...hanging, prefix: "pome", form: "pome", sizeM: 0.08, widthM: 0.085, count: 1, hang: 0.9 }),
    200: fruit(plant, 200, face(200, "apple", 2, 40, 0.05, 0.75), { ...hanging, prefix: "pome", form: "mass", sizeM: 0.11, widthM: 0.11, hang: 0.9 }),
  }, { en: "1:50: 75 single apples and 40 pairs of 7 to 7.5 cm hanging from the face of the crown, besides those the plant carries on its fruiting branches; 1:100: 60 of 8 cm; 1:200: 40 drawn 11 cm; 1:500: below the printable feature.", de: "1:50: 75 einzelne Äpfel und 40 Paare von 7 bis 7,5 cm, die an der Kronenoberfläche hängen, neben jenen, die die Pflanze an ihrem Fruchtholz trägt; 1:100: 60 von 8 cm; 1:200: 40, 11 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "fruit"),
  part("low-apples", { en: "Apples under the lower rim of the crown", de: "Äpfel unter dem unteren Kronenrand" }, "base", 8, {
    50: fruit(plant, 50, skinSites(plant, plant.levels[50].masses, { seed: "rim", per: 6, sinkM: 0.05, lift: -0.8, most: 60, highest: 0.5, hang: 0.9 }), { ...hanging, prefix: "low-pome", form: "pome", sizeM: 0.075, widthM: 0.08, count: 1, hang: 0.95 }),
    100: fruit(plant, 100, skinSites(plant, plant.levels[100].masses, { seed: "rim", per: 3, sinkM: 0.05, lift: -0.8, most: 30, highest: 0.5, hang: 0.9 }), { ...hanging, prefix: "low-pome", form: "pome", sizeM: 0.08, widthM: 0.085, count: 1, hang: 0.95 }),
    200: fruit(plant, 200, skinSites(plant, plant.levels[200].masses, { seed: "rim", per: 3, sinkM: 0.05, lift: -0.8, most: 18, highest: 0.5, hang: 0.9 }), { ...hanging, prefix: "low-pome", form: "mass", sizeM: 0.11, widthM: 0.11, hang: 0.95 }),
  }, { en: "1:50: up to 60 apples of 7.5 cm hanging under the lowest crown masses, where the limbs bend; 1:100: 30; 1:200: 18 drawn 11 cm; 1:500: below the printable feature.", de: "1:50: bis zu 60 Äpfel von 7,5 cm unter den untersten Kronenmassen, wo sich die Äste biegen; 1:100: 30; 1:200: 18, 11 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "fruit"),
  part("late-fruit", { en: "Forgotten apples on the fruiting branches", de: "Vergessene Äpfel am Fruchtholz" }, "base", 2, {
    50: fruit(plant, 50, fruiting(50, 16), { ...pome, prefix: "apple", form: "pome", sizeM: 0.065, widthM: 0.07, count: 1, stalkM: 0.006, hang: 0.9 }),
    100: fruit(plant, 100, fruiting(100, 12), { ...pome, prefix: "apple", form: "pome", sizeM: 0.07, widthM: 0.075, count: 1, stalkM: 0.006, hang: 0.9 }),
    200: fruit(plant, 200, fruiting(200, 8), { ...pome, prefix: "apple", form: "mass", sizeM: 0.08, widthM: 0.08, stalkM: 0, hang: 0.9 }),
  }, { en: "1:50: sixteen apples of 7 cm hanging close under the fruiting branches of the plant; 1:100: twelve; 1:200 and 1:500: left out, the plant has no fruiting branches at these scales.", de: "1:50: sechzehn Äpfel von 7 cm, die dicht unter den Fruchtästen der Pflanze hängen; 1:100: zwölf; 1:200 und 1:500: weggelassen, die Pflanze hat in diesen Massstäben kein Fruchtholz." }, "fruit"),
  part("windfalls", { en: "Windfalls in the grass", de: "Fallobst im Gras" }, "centre", 14, {
    50: windfalls(plant, 50, { ...pome, material: "apple-fruit-fallen", prefix: "windfall", radiusM: 3.3, rings: 14, sizeM: 0.07, each: 5 }),
    100: windfalls(plant, 100, { ...pome, material: "apple-fruit-fallen", prefix: "windfall", radiusM: 3.3, rings: 9, sizeM: 0.075, each: 4 }),
    200: windfalls(plant, 200, { ...pome, material: "apple-fruit-fallen", prefix: "windfall", radiusM: 3.2, rings: 5, sizeM: 0.085, each: 4 }),
  }, { en: "1:50: about seventy apples of 7 cm on the ground, most under the drip line; 1:100: about forty; 1:200: about twenty of 8.5 cm; 1:500: below the printable feature.", de: "1:50: rund siebzig Äpfel von 7 cm am Boden, die meisten unter der Kronentraufe; 1:100: rund vierzig; 1:200: rund zwanzig von 8,5 cm; 1:500: unter der druckbaren Grösse." }),
  part("petals", { en: "Fallen petals", de: "Abgefallene Blütenblätter" }, "centre", 1, {
    50: litter(plant, 50, { ...petal, prefix: "petal", radiusM: 3.8, rings: 14, leafM: 0.03, widthM: 0.024, density: 0.55, thicknessM: 0.01 }),
    100: litter(plant, 100, { ...petal, prefix: "petal", radiusM: 3.6, rings: 6, leafM: 0.03, widthM: 0.024, density: 0.3 }),
  }, { en: "1:50: scattered groups of petals drawn 3 cm under the crown; 1:100: scattered groups, drawn 3 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: verstreute Gruppen aus Blütenblättern, 3 cm gezeichnet, unter der Krone; 1:100: verstreute Gruppen, 3 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 14, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 3.9, rings: 17, leafM: 0.09, widthM: 0.05, density: 0.6, thicknessM: 0.012 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 3.9, rings: 8, leafM: 0.11, widthM: 0.065, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 3.4, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 3.5, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered groups of curled leaves of 9 by 5 cm; 1:100: scattered groups, the leaves drawn 11 cm; 1:200: six patches; 1:500: one disc under the crown.", de: "1:50: verstreute Gruppen gerollter Blätter von 9 auf 5 cm; 1:100: verstreute Gruppen, die Blätter 11 cm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 110, {
    50: snow(plant, 50, { ...cold, prefix: "snow", on: [...plant.levels[50].wood.filter(limbs), ...grown[50]], depthM: 0.05, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...cold, prefix: "snow", on: [...plant.levels[100].wood.filter(limbs), ...grown[100]], depthM: 0.06, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...cold, prefix: "snow", on: [...plant.levels[200].wood.filter(limbs), ...grown[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...cold, prefix: "snow", on: [...plant.levels[500].wood.filter(limbs), ...grown[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and branch from 22 mm that rises less than 50 degrees; 1:100: on wood from 28 mm; 1:200: from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 22 mm, der flacher als 50 Grad steigt; 1:100: auf Holz ab 28 mm; 1:200: ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

const crown = <T>(early: T, mid: T = early, late: T = mid, shade: T = late) => ({ "early-leaves": early, "mid-leaves": mid, "late-leaves": late, "shade-leaves": shade });
const OPEN = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const SWELL = [0.88, 0.95, 1.03, 1.03, 1.03, 1.03, 0.9, 0.8, 0.75];
const LINGER = [0.88, 0.95, 1.03, 1.03, 1.03, 1.03, 1.03, 0.92, 0.8];
const FRESH = [0.88, 0.95, 1.02, 1.02, 1.02, 1.02, 1.02, 1.01, 1.01];
const SKIN = [0, 0, 0.6, 1, 1, 0, 0, 0, 0];
const BACK = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const FADE = [1, 0.995, 0.99, 0.985, 0.98, 0.98, 0.98, 0.98, 0.98];
const season: Season = {
  asset: "apple-tree",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf lobes and tuned by eye against descriptions of Malus domestica in winter, blossom and fruit (sources in the ticket report of modeller m07).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laublappen gewachsen und nach Augenmass an Beschreibungen von Malus domestica im Winter, in Blüte und Frucht abgestimmt (Quellen im Ticketbericht von Modellierer m07)." } },
  poses: { "summer-fruit-set": { en: "Calm", de: "Windstille" }, "breeze-with-fruit": { en: "Breeze", de: "Brise" }, "gale-windfall": { en: "Gale", de: "Sturm" } },
  summary: { en: "A full-standard orchard apple tree with a clear stem of 1.6 m and an open, spreading vase crown of arching scaffold limbs set with fruit spurs.", de: "Ein Hochstamm-Apfelbaum mit 1,6 m Stammhöhe und offener, ausladender Vasenkrone aus gebogenen Leitästen voller Fruchtspiesse." },
  materials: [
    tint("apple-flower-bud", { en: "Red-pink flower buds", de: "Rotrosa Blütenknospen" }, "#c9607a"),
    tint("apple-flower-opening", { en: "Opening flowers, pink outside", de: "Aufgehende Blüten, aussen rosa" }, "#e9b3bd"),
    tint("apple-flower", { en: "Open flowers, white flushed pink", de: "Offene Blüten, weiss mit rosa Hauch" }, "#f6ebe8"),
    tint("apple-flower-blush", { en: "Open flowers with pink backs", de: "Offene Blüten mit rosa Rückseite" }, "#f1d3d6"),
    tint("apple-leaf-blotched", { en: "Yellow leaves blotched brown", de: "Gelbes Laub mit braunen Flecken" }, "#a98a45"),
    tint("apple-leaf-snowed", { en: "Foliage under snow", de: "Laub unter Schnee" }, "#dfe6e2"),
    tint("apple-fruit-blush", { en: "Ripe apples in the shade, yellow with a faint blush", de: "Reife Äpfel im Schatten, gelb mit schwacher Röte" }, "#dcbf48"),
    tint("apple-blossom-frost", { en: "Blossom and outer leaves browned by late frost", de: "Vom Spätfrost gebräunte Blüten und äussere Blätter" }, "#b59a7c"),
    tint("apple-fruit-turning", { en: "Apples turning, light yellow-green", de: "Sich färbende Äpfel, hell gelbgrün" }, "#b7c256"),
    tint("apple-petal-fall", { en: "Fallen petals", de: "Abgefallene Blütenblätter" }, "#efe2dc"),
    tint("apple-leaf-young", { en: "Folded grey-green young leaves", de: "Gefaltete, graugrüne junge Blätter" }, "#9aa77c"),
    tint("apple-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrüne junge Blätter" }, "#7fa24c"),
    tint("apple-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpfe, dunkle Spätsommerblätter" }, "#4f6b3a"),
    tint("apple-leaf-turning", { en: "Leaves turning, green mottled yellow", de: "Sich verfärbendes Laub, grün mit gelben Flecken" }, "#8a8f44"),
    tint("apple-leaf-lime", { en: "Leaves turning, clear yellow-green", de: "Sich verfärbendes Laub, klares Gelbgrün" }, "#9fac4a"),
    tint("apple-leaf-yellow", { en: "Clear yellow leaves before they blotch", de: "Klargelbes Laub, bevor es fleckig wird" }, "#c8b450"),
    tint("apple-leaf-autumn", { en: "Dull yellow autumn leaves with brown blotches", de: "Mattgelbe Herbstblätter mit braunen Flecken" }, "#b39a4a"),
    tint("apple-leaf-brown", { en: "Yellow-brown last leaves", de: "Gelbbraune letzte Blätter" }, "#927243"),
    tint("apple-leaf-dry", { en: "Rolled leaves in drought", de: "Eingerollte Blätter bei Trockenheit" }, "#8d9463"),
    tint("apple-leaf-frost", { en: "Leaves and blossom browned by late frost", de: "Vom Spätfrost gebräuntes Laub und Blüten" }, "#6f5a3c"),
    tint("apple-fruitlet", { en: "Green fruitlets", de: "Grüne Jungfrüchte" }, "#7f9a4e"),
    tint("apple-fruit-ripe", { en: "Ripe apples with red cheeks", de: "Reife Äpfel mit roten Backen" }, "#cc4a33"),
    tint("apple-fruit-late", { en: "Forgotten apples, wrinkling", de: "Vergessene, schrumpfende Äpfel" }, "#a5522f"),
    tint("apple-fruit-mummy", { en: "Brown fruit mummies", de: "Braune Fruchtmumien" }, "#5b4130"),
    tint("apple-fruit-fallen", { en: "Windfalls, yellow and red, bruising brown", de: "Fallobst, gelb und rot, mit braunen Druckstellen" }, "#b8763c"),
    tint("apple-litter", { en: "Fallen leaves, yellow-brown", de: "Falllaub, gelbbraun" }, "#94753f"),
    tint("apple-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "apple-bark": "#6e6459", "apple-bark-young": "#77695b", "apple-twig": "#77604f", "apple-wood": "#c9a77c", "apple-leaf-sun": "#527a3a", "apple-leaf-shade": "#3f6032", "apple-fruit": "#8fae4c" },
  tissues: [
    { id: "early-leaves", title: { en: "Leaf lobes that flower and turn first, outside and on top", de: "Laublappen, die zuerst blühen und färben, aussen und oben" }, materials: ["apple-leaf-sun"], ids: EARLY, pivot: "centre" },
    { id: "mid-leaves", title: { en: "Leaf lobes that flower and turn next", de: "Laublappen, die danach blühen und färben" }, materials: ["apple-leaf-sun"], ids: MID, regions: ["leaf-sun"], strokes: marks(plant, /^fol-.*(leaf|arc)|^(right|left|top)-.*arc/u), pivot: "centre" },
    { id: "late-leaves", title: { en: "Leaf lobes low and inside, green in blossom time and last to turn", de: "Laublappen unten und innen, zur Blütezeit grün und zuletzt gefärbt" }, materials: ["apple-leaf-sun"], ids: LATE, pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaf lobes", de: "Schattenlaub-Lappen" }, materials: ["apple-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "fruit", title: { en: "Apples", de: "Äpfel" }, materials: ["apple-fruit"], regions: ["fruit"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { ...crown(look(0)), fruit: look(0) }, { twigs: look(1), "bare-twigs": look(1), "late-fruit": look([0.5, 0], [0.8, 0.6], ["apple-fruit-late", "apple-fruit-mummy"]), windfalls: look([0.5, 0.2, 0], 1, ["apple-fruit-fallen", "apple-fruit-mummy"]), litter: look([0.7, 0.2, 0], 1, "apple-litter") }, { en: "Bare: crooked limbs set with knobbed spurs that end in woolly buds, upright year shoots, a few fruit mummies.", de: "Kahl: knorrige Äste voller knotiger Fruchtspiesse, die in wolligen Knospen enden, aufrechte Jahrestriebe, einzelne Fruchtmumien." }),
    stage(plant, "bud-burst", { ...crown(look(0)), fruit: look(0) }, { twigs: look(1), "bare-twigs": look(1), rosettes: look([0.2, 0.8, 1], [0.5, 0.6, 0.7], "apple-leaf-young"), "flower-buds": look([0, 0.6, 1], [0.6, 0.8, 1]) }, { en: "Rosettes of folded grey-green leaves open on the spurs with red-pink bud knots between them; the limbs still show.", de: "Auf den Fruchtspiessen öffnen sich Rosetten gefalteter, graugrüner Blätter, dazwischen rotrosa Knospenknäuel; das Astwerk bleibt sichtbar." }),
    stage(plant, "flowering", { ...crown(look(OPEN, SWELL, ["apple-flower-blush", "apple-flower"]), look(OPEN, LINGER, ["apple-flower-opening", "apple-flower-blush"]), look(OPEN, FRESH, "apple-leaf-fresh"), look(OPEN, FRESH, ["apple-leaf-fresh", "apple-leaf-shade"])), fruit: look(0) }, { twigs: look(1), "bare-twigs": look([1, 1, 0, 0, 0, 0, 0, 0, 0]), rosettes: look([1, 0.4, 0, 0, 0, 0, 0, 0, 0], [0.7, 0.85], ["apple-leaf-young", "apple-leaf-fresh"]), "flower-buds": look([1, 0.5, 0, 0, 0, 0, 0, 0, 0]), flowers: look([0.6, 0.4, 0, 0, 0, 0, 0, 0, 0], [0.6, 0.8, 1, 1, 1, 1, 1, 1, 1], ["apple-flower-opening", "apple-flower"]), "crown-flowers": look(SKIN, [0.6, 0.6, 0.8, 1, 1, 1, 1, 1, 1]), "crown-buds": look([0, 0, 1, 1, 0.5, 0, 0, 0, 0]), "crown-leaves": look(SKIN, [0.6, 0.6, 0.7, 0.8, 0.9, 1, 1, 1, 1]), "leaf-coat": look([0, 0, 0, 0, 0, 1, 1, 1, 1], [0.75, 0.75, 0.75, 0.75, 0.75, 0.8, 0.9, 1, 1.04]), petals: look([0, 0, 0, 0, 0.2, 0.5, 0.8, 1, 1]) }, { en: "The outer crown is white blossom flushed pink over fresh green leaves, clusters of open flowers and pink buds on its face; towards the end the petals fall and the foliage closes.", de: "Die äussere Krone ist weisse, rosa überhauchte Blüte über frischgrünem Laub, Büschel offener Blüten und rosa Knospen auf ihrer Oberfläche; gegen Ende fallen die Blütenblätter, und das Laub schliesst sich." }),
    stage(plant, "full-leaf", { ...crown(look(BACK, [1.02, 1], ["apple-leaf-fresh", "apple-leaf-sun"]), look(BACK, [1.02, 1], ["apple-leaf-fresh", "apple-leaf-sun"]), look(1, [1.01, 1], ["apple-leaf-fresh", "apple-leaf-sun"]), look(1, [1.01, 1], "apple-leaf-shade")), fruit: look(0) }, { twigs: look(1), "leaf-coat": look([1, 1, 0, 0, 0, 0, 0, 0, 0], 1.04), petals: look([1, 0.4, 0, 0, 0]), apples: look([0, 0, 0, 0.5, 1], [0.5, 0.5, 0.5, 0.55, 0.6], "apple-fruitlet"), "low-apples": look([0, 0, 0, 0.5, 1], [0.5, 0.5, 0.5, 0.55, 0.6], "apple-fruitlet") }, { en: "The crown is closed; the last petals go and green fruitlets swell on the spurs.", de: "Die Krone ist geschlossen; die letzten Blütenblätter fallen, grüne Jungfrüchte schwellen an den Fruchtspiessen." }),
    stage(plant, "fruit-green", { ...crown(look(1)), fruit: look([0.5, 1, 1, 1, 1], [0.94, 1], ["apple-fruitlet", "apple-fruit"]) }, { twigs: look(1), apples: look(1, [0.6, 0.85], ["apple-fruitlet", "apple-fruit-turning"]), "low-apples": look(1, [0.6, 0.85], ["apple-fruitlet", "apple-fruit-turning"]) }, { en: "The authored summer crown with hard green apples growing on the spurs and on the face of the crown.", de: "Die gezeichnete Sommerkrone mit harten grünen Äpfeln, die an den Fruchtspiessen und an der Kronenoberfläche wachsen." }),
    stage(plant, "fruit-ripe", { ...crown(look(1, 1, ["apple-leaf-sun", "apple-leaf-late"]), look(1, 1, ["apple-leaf-sun", "apple-leaf-late"]), look(1, 1, ["apple-leaf-sun", "apple-leaf-late"]), look(1, 1, ["apple-leaf-shade", "apple-leaf-late"])), fruit: look([1, 0.85], [1, 1.05], ["apple-fruit", "apple-fruit-ripe"]) }, { twigs: look(1), apples: look([1, 1, 0.85], [0.85, 1.05], ["apple-fruit-turning", "apple-fruit-ripe"]), "low-apples": look([1, 1, 0.8], [0.85, 1.05], ["apple-fruit-turning", "apple-fruit-blush"]), windfalls: look([0, 0.1, 0.4], 1) }, { en: "Apples swell and redden all over the crown and weigh down its rim, the leaves dull; the first windfalls lie in the grass.", de: "Die Äpfel schwellen und röten sich über die ganze Krone und beschweren ihren Rand, das Laub wird stumpf; das erste Fallobst liegt im Gras." }),
    stage(plant, "autumn-colour", { ...crown(look([1, 1, 1, 1, 1, 0.9, 0.8, 0.7, 0.6], FADE, ["apple-leaf-late", "apple-leaf-lime", "apple-leaf-yellow", "apple-leaf-autumn", "apple-leaf-autumn"]), look([1, 1, 1, 1, 1, 1, 0.95, 0.9, 0.85], FADE, ["apple-leaf-late", "apple-leaf-late", "apple-leaf-lime", "apple-leaf-yellow", "apple-leaf-blotched"]), look(1, FADE, ["apple-leaf-late", "apple-leaf-late", "apple-leaf-late", "apple-leaf-lime"]), look([1, 1, 1, 1, 1, 0.95, 0.9, 0.8, 0.7], FADE, ["apple-leaf-late", "apple-leaf-late", "apple-leaf-lime", "apple-leaf-yellow", "apple-leaf-autumn"])), fruit: look([0.85, 0.3, 0, 0, 0], 1.05, "apple-fruit-ripe") }, { twigs: look(1), "bare-twigs": look([0, 0, 0, 0, 1, 1, 1, 1, 1]), apples: look([0.85, 0.3, 0, 0, 0], 1.05, "apple-fruit-ripe"), "low-apples": look([0.8, 0.3, 0, 0, 0], 1.05, "apple-fruit-blush"), "late-fruit": look([0, 0.5, 1], 1, ["apple-fruit-ripe", "apple-fruit-late"]), windfalls: look([0.4, 1, 1], 1), litter: look([0, 0.15, 0.35]) }, { en: "The fruit is picked or falls; the leaves turn dull yellow with brown blotches, outside and on top first, the low inner lobes stay green, and the crown begins to thin from the top.", de: "Die Früchte werden geerntet oder fallen; das Laub wird mattgelb mit braunen Flecken, zuerst aussen und oben, die tiefen inneren Lappen bleiben grün, und die Krone beginnt sich von oben zu lichten." }),
    stage(plant, "leaf-fall", { ...crown(look([0.6, 0.3, 0.1, 0, 0], [0.98, 0.9], ["apple-leaf-autumn", "apple-leaf-brown"]), look([0.85, 0.55, 0.3, 0.1, 0], [0.98, 0.9], ["apple-leaf-blotched", "apple-leaf-brown"]), look([1, 0.8, 0.55, 0.3, 0.06], [0.98, 0.9], ["apple-leaf-lime", "apple-leaf-yellow", "apple-leaf-autumn"]), look([0.7, 0.4, 0.1, 0, 0], [0.98, 0.9], ["apple-leaf-autumn", "apple-leaf-brown"])), fruit: look(0) }, { twigs: look(1), "bare-twigs": look(1), "late-fruit": look([1, 0.5], [1, 0.8], "apple-fruit-late"), windfalls: look([1, 0.5], 1), litter: look([0.35, 0.8, 1]) }, { en: "The last yellow-brown leaves drop, the low lobes last; spurs, buds and a few forgotten apples show on the bare limbs.", de: "Die letzten gelbbraunen Blätter fallen, die tiefen Lappen zuletzt; Fruchtspiesse, Knospen und einzelne vergessene Äpfel zeigen sich am kahlen Astwerk." }),
  ],
  weather: {
    snow: { tissues: { ...crown({ share: 1, size: 1, material: "apple-leaf-snowed" }), fruit: { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on the broad limbs and branches; leaves, where there are any, pale under their load.", de: "Schneegrate auf den ausladenden Ästen und Zweigen; Laub, wo vorhanden, wird unter seiner Last blass." } },
    drought: { tissues: { ...crown({ share: 0.8, size: 0.93, material: "apple-leaf-dry" }, { share: 0.9, size: 0.94, material: "apple-leaf-dry" }, { share: 0.75, size: 0.93, material: "apple-leaf-dry" }, { share: 0.55, size: 0.92, material: "apple-leaf-dry" }), fruit: { share: 0.6, size: 0.8 } }, parts: [], notes: { en: "Leaves roll and yellow from the inner crown, fruit stays small and drops early.", de: "Die Blätter rollen sich ein und vergilben von innen, die Früchte bleiben klein und fallen früh." } },
    frost: { tissues: { ...crown({ share: 0.85, size: 0.95, material: "apple-blossom-frost" }, { share: 0.85, size: 0.95, material: "apple-blossom-frost" }, { share: 0.9, size: 0.96, material: "apple-leaf-frost" }, { share: 0.9, size: 0.96, material: "apple-leaf-frost" }), fruit: { share: 0.35, size: 0.9 } }, parts: [], notes: { en: "A late frost browns blossom and young leaves and thins the fruit set.", de: "Spätfrost bräunt Blüten und junges Laub und lichtet den Fruchtansatz." } },
  },
  swatches: swatchesFor({ "apple-flower-bud": "pink", "apple-flower-opening": "pink", "apple-flower": "white", "apple-blossom-frost": "brown", "apple-flower-blush": "pink", "apple-leaf-blotched": "orange", "apple-leaf-snowed": "snow", "apple-fruit-blush": "yellow", "apple-fruit-turning": "fresh", "apple-petal-fall": "white", "apple-leaf-young": "fresh", "apple-leaf-fresh": "fresh", "apple-leaf-late": "green", "apple-leaf-turning": "green", "apple-leaf-lime": "fresh", "apple-leaf-yellow": "yellow", "apple-leaf-autumn": "yellow", "apple-leaf-brown": "brown", "apple-leaf-dry": "yellow", "apple-leaf-frost": "brown", "apple-fruitlet": "fresh", "apple-fruit-ripe": "red", "apple-fruit-late": "red", "apple-fruit-mummy": "dark", "apple-fruit-fallen": "orange", "apple-litter": "brown", "apple-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
console.log("masses no wood reaches at 1:50:", unreached(plant, 50, all[50]).join(" ") || "none");

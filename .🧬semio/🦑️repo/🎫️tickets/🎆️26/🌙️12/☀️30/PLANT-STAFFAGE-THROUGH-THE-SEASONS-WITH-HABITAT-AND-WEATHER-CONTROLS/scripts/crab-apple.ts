/** 🍏️ The seasons of the European crab apple (Malus sylvestris): `node crab-apple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/crab-apple/🍂️season/🔣️.json`.
 *
 * Habit after the sources named in `../report-m07.md`: a dense, twisted, broad crown of fine wood whose short side shoots end in thorns; small red-brown buds; pink buds that open white in clusters on the short shoots with the leaves; small yellow-green apples on long stalks that hang on after the leaves and lie under the tree.
 *
 * @see ./kit/🟦️.ts — the kit
 * Finished by eye (f02): short, much-forked wood instead of long whips over the dome, limb ends that run on to a point; in flower the outer crown masses are blossom over fresh green ones with flower clusters, pink buds and leaf rosettes on their skin; the foliage closes under the falling petals; bunches of crab apples hang on the face and the lower rim of the crown; the crown turns and thins in three groups of masses.
 *
 * @see ./m07/lib.ts — short shoots, garlands, windfalls
 * @see ./f02/lib.ts — limb ends, places on the crown skin, groups of masses
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, census, ends, fruit, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "./kit/🟦️.ts";
import { asTwigs, cluster, covered, garland, marks, rooted, shortShoots, swatchesFor, windfalls } from "./m07/lib.ts";
import { cloud, filled, leaders, skinSites, turning, reaching, unreached } from "./f02/lib.ts";

const plant = readPlant("crab-apple", { wood: ["crab-bark", "crab-bark-young", "crab-twig"], foliage: ["crab-leaf-sun", "crab-leaf-shade"] });
const per = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;

const habit: Habit = { seed: "crab", spacingM: 0.34, stepM: 0.12, killM: 0.27, inertia: 0.62, light: 0.1, hostRadiusM: 0.115, tipRadiusM: 0.0052, maxLengthM: 2.6, reachM: 1.3, reach: 0.85, coneDeg: 72, turnDeg: 26, forkDeg: 68, slender: 18, lateralShare: 0.7, tip: "straight", lofts: 330, minLengthM: 0.2 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.62, stepM: 0.2, killM: 0.5, tipRadiusM: 0.01, lofts: 150, minLengthM: 0.34, maxLengthM: 1.4, reachM: 1.2 },
  200: { ...habit, spacingM: 0.9, stepM: 0.28, killM: 0.72, tipRadiusM: 0.02, lofts: 70, minLengthM: 0.5, reachM: 1.8, maxLengthM: 1.8 },
  500: { ...habit, spacingM: 1.35, stepM: 0.42, killM: 1.1, tipRadiusM: 0.05, lofts: 24, minLengthM: 0.8, hostRadiusM: 0.3, reachM: 3, maxLengthM: 2.6 },
};
const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("root") && !w.id.includes("thorn");
const led = per((s) => leaders(plant, s, { seed: "crab", minRadiusM: s === 500 ? 0.05 : 0.02, slender: 11, light: 0.12, out: 0.1, tipRadiusM: habits[s].tipRadiusM, from: limbs, wander: 0.22 }));
const sprung = per((s) => rooted(plant.levels[s].wood.filter(limbs), [...led[s], ...grow(filled(plant, 0.85), s, habits[s], { from: limbs })]));
const grown = per((s) => (s > 100 ? sprung[s] : [...sprung[s], ...reaching(plant, s, sprung[s], { seed: "crab", tipRadiusM: habits[s].tipRadiusM })]));
const own = per((s) => asTwigs(plant.levels[s].wood.filter((w) => limbs(w) && w.radii[0]! < 0.045)));
const bearing = per((s) => [...own[s], ...grown[s]]);

const thornSites = (s: Scale, everyM: number): Site[] => nodes(plant, bearing[s], { everyM, phyllotaxis: "alternate", divergenceDeg: 144, angleDeg: 80, from: 0.1, to: 0.93 });
const thorns: Record<Scale, Twig[]> = {
  50: shortShoots(plant, 50, take(thornSites(50, 0.13), 60, "chance", { seed: "thorn" }), { seed: "thorn", lengthM: 0.085, radiusM: 0.0052, kinkDeg: 9, joints: 2, lift: 0.1, endShare: 0.3, vary: 0.5 }),
  100: shortShoots(plant, 100, take(thornSites(100, 0.22), 80, "chance", { seed: "thorn" }), { seed: "thorn", lengthM: 0.14, radiusM: 0.01, kinkDeg: 9, joints: 2, lift: 0.1, endShare: 0.5, vary: 0.4 }),
  200: [], 500: [],
};
const forks: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "crab", phyllotaxis: "alternate", divergenceDeg: 144, nodes: 3, everyM: 0.24, angleDeg: 62, lengthM: 0.3, radiusM: 0.0052, lift: 0.08, keep: 0.15, minLengthM: 0.75 }),
  100: ends(plant, 100, grown[100], { seed: "crab", phyllotaxis: "alternate", divergenceDeg: 144, nodes: 2, everyM: 0.34, angleDeg: 62, lengthM: 0.4, radiusM: 0.01, lift: 0.08, keep: 0.5, minLengthM: 0.9 }),
  200: [], 500: [],
};
const all = per((s) => [...grown[s], ...forks[s], ...thorns[s]]);
const inside = per((s) => rooted(plant.levels[s].wood.filter(limbs), all[s].filter((t) => covered(t, plant.levels[s].masses, 0.62))));
const outside = per((s) => all[s].filter((t) => !inside[s].includes(t)));
const fruiting = (s: Scale, count: number): Site[] => take(nodes(plant, own[s], { everyM: 0.12, phyllotaxis: "alternate", angleDeg: 70, from: 0.2, to: 0.97 }), count, "chance", { seed: "late" });

const bark = { material: "crab-twig", tone: 0.3, prefix: "twig" };
const pink = { material: "crab-flower-bud", tone: 0.55 };
const white = { material: "crab-flower", tone: 0.92 };
const young = { material: "crab-leaf-young", tone: 0.62 };
const pome = { material: "crab-fruit-late", tone: 0.6 };
const fallen = { material: "crab-litter", tone: 0.6 };
const petal = { material: "crab-petal-fall", tone: 0.9 };
const cold = { material: "crab-snow", tone: 0.96 };
const string = { 50: { everyM: 0.28, most: 95 }, 100: { everyM: 0.42, most: 95 }, 200: { everyM: 0.65, most: 60 } } as const;
const strung = (s: 50 | 100 | 200) => ({ seed: "bloom", everyM: string[s].everyM, most: string[s].most, from: 0.15, least: 0.1 });
const bloom = (s: 50 | 100 | 200) => ({ ...strung(s), most: Math.round(string[s].most * 1.35) });
const [EARLY, MID, LATE] = turning(plant, "crab-leaf-sun", 3, "crab", 0.4) as [string[], string[], string[]];
const flowering = new Set([...EARLY, ...MID].map((id) => id.slice(0, -1)));
const blossomMasses = (s: Scale) => plant.levels[s].masses.filter((m) => flowering.has(m.id));
const face = (s: Scale, seed: string, per: number, most: number, lift = 0.25, hang = 0) => skinSites(plant, plant.levels[s].masses.filter((m) => m.material === "crab-leaf-sun"), { seed, per, sinkM: 0.05, lift, most, hang });
const rim = (s: Scale, most: number) => skinSites(plant, plant.levels[s].masses, { seed: "rim", per: 7, sinkM: 0.05, lift: -0.8, most, highest: 0.55, hang: 0.9 });
const leaf = { material: "crab-leaf-fresh", tone: 0.6 };
const hanging = { material: "crab-fruit", tone: 0.7 };

const parts = [
  part("twigs", { en: "Fine twisted wood inside the leaf clumps", de: "Feines, gedrehtes Holz im Inneren der Laubklumpen" }, "base", 30, {
    50: twigSolids(plant, inside[50], bark), 100: twigSolids(plant, inside[100], bark), 200: twigSolids(plant, inside[200], bark), 500: twigSolids(plant, inside[500], bark),
  }, { en: "The grown branches, side shoots and thorny short shoots that lie wholly inside the leaf clumps of the plant: present all year, hidden by the leaves in summer. 1:50: down to shoots of 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm.", de: "Die gewachsenen Zweige, Seitentriebe und dornigen Kurztriebe, die ganz in den Laubklumpen der Pflanze liegen: das ganze Jahr vorhanden, im Sommer vom Laub verdeckt. 1:50: bis zu Trieben von 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm." }, "spur-twig"),
  part("bare-twigs", { en: "Twisted branches with thorny short shoots, seen when the crown is open", de: "Gedrehte Zweige mit dornigen Kurztrieben, sichtbar bei offener Krone" }, "base", 30, {
    50: twigSolids(plant, outside[50], { ...bark, prefix: "bare" }), 100: twigSolids(plant, outside[100], { ...bark, prefix: "bare" }), 200: twigSolids(plant, outside[200], { ...bark, prefix: "bare" }), 500: twigSolids(plant, outside[500], { ...bark, prefix: "bare" }),
  }, { en: "The wood that shows between and in front of the leaf clumps, left out while the crown is closed. 1:50: twisting branches down to 10 mm, side shoots of 30 cm standing off wide near the branch ends and 60 stiff short shoots of 4 to 13 cm that stand off almost square and taper to a thorn; the small red-brown buds of 3 to 5 mm lie below the printable feature; 1:100: the same wood wider apart at 20 mm with 80 short shoots of 14 cm; 1:200: the leading branches at 40 mm; 1:500: the few limbs at 100 mm that close the outline of the bare crown.", de: "Das Holz, das zwischen und vor den Laubklumpen sichtbar ist, bei geschlossener Krone weggelassen. 1:50: gedrehte Zweige bis 10 mm, Seitentriebe von 30 cm, die nahe den Zweigenden weit abstehen, und 60 steife Kurztriebe von 4 bis 13 cm, die fast rechtwinklig abstehen und in einen Dorn auslaufen; die kleinen rotbraunen Knospen von 3 bis 5 mm liegen unter der druckbaren Grösse; 1:100: dasselbe Holz in weiterem Abstand mit 20 mm und 80 Kurztrieben von 14 cm; 1:200: die führenden Zweige mit 40 mm; 1:500: die wenigen Äste mit 100 mm, die den Umriss der kahlen Krone schliessen." }, "spur-twig"),
  part("flower-buds", { en: "Pink flower buds", de: "Rosa Blütenknospen" }, "base", 2, {
    50: garland(plant, 50, bearing[50], { ...pink, prefix: "knot", organ: "ball", sizeM: 0.028, count: 5, ...strung(50) }),
    100: garland(plant, 100, bearing[100], { ...pink, prefix: "knot", organ: "ball", sizeM: 0.04, count: 5, ...strung(100) }),
    200: garland(plant, 200, bearing[200], { ...pink, prefix: "knot", organ: "ball", sizeM: 0.06, count: 5, ...strung(200) }),
  }, {en: "1:50: on 95 stretches of 28 cm of wood five knots of pink buds of 2.8 cm, the bud cluster of a short shoot each, one solid a stretch; 1:100: 95 stretches of 42 cm with five knots drawn 4 cm; 1:200: 60 stretches of 65 cm with five knots drawn 6 cm; 1:500: below the printable feature.", de: "1:50: auf 95 Abschnitten von 28 cm Holz je fünf Knäuel rosa Knospen von 2,8 cm, jedes der Knospenbüschel eines Kurztriebs, ein Körper pro Abschnitt; 1:100: 95 Abschnitte von 42 cm mit fünf Knäueln, 4 cm gezeichnet; 1:200: 60 Abschnitte von 65 cm mit fünf Knäueln, 6 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("flowers", { en: "Five-petalled flowers wreathing the wood", de: "Fünfzählige Blüten rings um das Holz" }, "base", 7, {
    50: garland(plant, 50, bearing[50], { ...white, prefix: "flower", organ: "cup", sizeM: 0.085, count: 6, ...bloom(50) }),
    100: garland(plant, 100, bearing[100], { ...white, prefix: "flower", organ: "cup", sizeM: 0.1, count: 6, ...bloom(100) }),
    200: garland(plant, 200, bearing[200], { ...white, prefix: "flower", organ: "cup", sizeM: 0.15, count: 6, ...bloom(200) }),
  }, {en: "1:50: on 128 stretches of 28 cm of wood six flower clusters, each cluster of four to five flowers of 3 to 4 cm one shallow dome of 8.5 cm facing away from the wood (single flowers of 0.7 mm on paper would be all outline); 1:100: six domes drawn 10 cm on 128 stretches; 1:200: six domes of 15 cm on 80 stretches; 1:500: left out, the blossom and leaf masses carry it.", de: "1:50: auf 128 Abschnitten von 28 cm Holz je sechs Blütenbüschel, jedes Büschel aus vier bis fünf Blüten von 3 bis 4 cm eine flache Kuppe von 8,5 cm, die vom Holz wegweist (Einzelblüten von 0,7 mm auf dem Papier wären nur Umriss); 1:100: sechs Kuppen, 10 cm gezeichnet, auf 128 Abschnitten; 1:200: sechs Kuppen von 15 cm auf 80 Abschnitten; 1:500: weggelassen, die Blüten- und Laubmassen tragen es." }, "leaf-sun"),
  part("rosettes", { en: "Young leaves along the wood", de: "Junge Blätter entlang des Holzes" }, "base", 20, {
    50: garland(plant, 50, bearing[50], { ...young, prefix: "rosette", organ: "tuft", sizeM: 0.085, widthM: 0.065, spreadDeg: 52, count: 5, ...strung(50), seed: "leaf", most: 180, least: 0 }),
    100: garland(plant, 100, bearing[100], { ...young, prefix: "rosette", organ: "tuft", sizeM: 0.11, widthM: 0.08, spreadDeg: 52, count: 5, ...strung(100), seed: "leaf", most: 100, least: 0 }),
    200: garland(plant, 200, bearing[200], { ...young, prefix: "rosette", organ: "tuft", sizeM: 0.18, widthM: 0.13, spreadDeg: 52, count: 5, ...strung(200), seed: "leaf", most: 60, least: 0 }),
  }, {en: "1:50: on 100 stretches of 28 cm five leaf rosettes, each rosette of a short shoot one oval body of 8.5 by 6.5 cm standing off the wood; 1:100: five rosettes drawn 11 cm on 100 stretches; 1:200: five of 18 cm on 60 stretches; 1:500: left out, the blossom and leaf masses carry it.", de: "1:50: auf 100 Abschnitten von 28 cm je fünf Blattrosetten, jede Rosette eines Kurztriebs ein ovaler Körper von 8,5 auf 6,5 cm, der vom Holz absteht; 1:100: fünf Rosetten, 11 cm gezeichnet, auf 100 Abschnitten; 1:200: fünf von 18 cm auf 60 Abschnitten; 1:500: weggelassen, die Blüten- und Laubmassen tragen es." }, "leaf-sun"),
  part("leaf-coat", { en: "Foliage closing under the falling petals", de: "Laub, das sich unter den fallenden Blütenblättern schliesst" }, "centre", 28, per((s) => cloud(plant, blossomMasses(s), { ...leaf, prefix: "coat" }, 0.96)), { en: "The crown masses that were blossom once more, 4 % smaller, as the foliage that grows while the petals fall; every scale takes its own masses. When the crown has closed the masses of the plant take over.", de: "Die Kronenmassen, die Blüte waren, ein zweites Mal, 4 % kleiner, als das Laub, das wächst, während die Blütenblätter fallen; jeder Massstab nimmt seine eigenen Massen. Ist die Krone geschlossen, übernehmen die Massen der Pflanze." }, "leaf-sun"),
  part("crown-flowers", { en: "Flower clusters on the face of the crown", de: "Blütenbüschel auf der Kronenoberfläche" }, "base", 5, {
    50: cluster(plant, 50, face(50, "bloom", 4, 160), { ...white, prefix: "posy", flowerM: 0.075, count: 5, stalkM: 0.02, spreadDeg: 50 }),
    100: blossom(plant, 100, face(100, "bloom", 3, 120), { ...white, prefix: "posy", form: "mass", flowerM: 0.13, lengthM: 0.09, widthM: 0.13, hang: 0 }),
    200: blossom(plant, 200, face(200, "bloom", 3, 70), { ...white, prefix: "posy", form: "mass", flowerM: 0.19, lengthM: 0.13, widthM: 0.19, hang: 0 }),
  }, { en: "1:50: 160 clusters of four to five open flowers, each flower a shallow cup drawn 7.5 cm (true 3 to 4 cm), on the skin of the crown masses; 1:100: a cluster is one dome of 13 cm; 1:200: domes of 19 cm; 1:500: the blossom masses alone.", de: "1:50: 160 Büschel aus vier bis fünf offenen Blüten, jede Blüte eine flache Schale, 7,5 cm gezeichnet (wahr 3 bis 4 cm), auf der Haut der Kronenmassen; 1:100: ein Büschel ist eine Kuppe von 13 cm; 1:200: Kuppen von 19 cm; 1:500: allein die Blütenmassen." }, "leaf-sun"),
  part("crown-buds", { en: "Pink buds between the open flowers", de: "Rosa Knospen zwischen den offenen Blüten" }, "base", 1, {
    50: blossom(plant, 50, face(50, "knot", 3, 70), { ...pink, prefix: "pip", form: "mass", flowerM: 0.045, lengthM: 0.055, widthM: 0.045, hang: 0 }),
    100: blossom(plant, 100, face(100, "knot", 2, 70), { ...pink, prefix: "pip", form: "mass", flowerM: 0.065, lengthM: 0.075, widthM: 0.065, hang: 0 }),
  }, { en: "1:50: 70 knots of pink buds of 4.5 cm on the skin of the crown; 1:100: 70 of 6.5 cm; coarser: below the printable feature.", de: "1:50: 70 Knäuel rosa Knospen von 4,5 cm auf der Haut der Krone; 1:100: 70 von 6,5 cm; gröber: unter der druckbaren Grösse." }, "leaf-sun"),
  part("crown-leaves", { en: "Bright green leaf rosettes between the flowers", de: "Hellgrüne Blattrosetten zwischen den Blüten" }, "base", 3, {
    50: blossom(plant, 50, face(50, "leaf", 4, 120), { ...leaf, prefix: "frond", form: "mass", flowerM: 0.06, lengthM: 0.09, widthM: 0.06, hang: 0 }),
    100: blossom(plant, 100, face(100, "leaf", 3, 90), { ...leaf, prefix: "frond", form: "mass", flowerM: 0.08, lengthM: 0.12, widthM: 0.08, hang: 0 }),
    200: blossom(plant, 200, face(200, "leaf", 2, 50), { ...leaf, prefix: "frond", form: "mass", flowerM: 0.13, lengthM: 0.19, widthM: 0.13, hang: 0 }),
  }, { en: "1:50: 120 rosettes of young leaves, each one oval body of 9 by 6 cm standing on the skin of the crown; 1:100: 90 of 12 cm; 1:200: 50 of 19 cm; 1:500: left out.", de: "1:50: 120 Rosetten junger Blätter, jede ein ovaler Körper von 9 auf 6 cm auf der Haut der Krone; 1:100: 90 von 12 cm; 1:200: 50 von 19 cm; 1:500: weggelassen." }, "leaf-sun"),
  part("crabs", { en: "Groups of yellow crab apples on the face of the crown", de: "Gruppen gelber Holzäpfel auf der Kronenoberfläche" }, "base", 6, {
    50: fruit(plant, 50, face(50, "crab", 7, 320, 0.1, 0.7), { ...hanging, prefix: "bunch", form: "pome", sizeM: 0.06, widthM: 0.062, count: 3, spreadDeg: 40, hang: 0.85 }),
    100: fruit(plant, 100, face(100, "crab", 4, 130, 0.1, 0.7), { ...hanging, prefix: "bunch", form: "pome", sizeM: 0.075, widthM: 0.078, count: 3, spreadDeg: 40, hang: 0.85 }),
    200: fruit(plant, 200, face(200, "crab", 4, 80, 0.1, 0.7), { ...hanging, prefix: "bunch", form: "mass", sizeM: 0.16, widthM: 0.16, hang: 0.85 }),
  }, { en: "1:50: 320 groups of three crab apples on long stalks all round the crown (a third of them faces the viewer), drawn 6 cm (true 2.5 to 3 cm) so that they print, hanging from the face of the crown, besides those the plant carries; 1:100: 130 groups drawn 7.5 cm; 1:200: 80 groups as one dot of 16 cm; 1:500: below the printable feature.", de: "1:50: 320 Gruppen aus drei langgestielten Holzäpfeln rund um die Krone (ein Drittel davon ist dem Betrachter zugewandt), 6 cm gezeichnet (wahr 2,5 bis 3 cm), damit sie drucken, an der Kronenoberfläche hängend, neben jenen, die die Pflanze trägt; 1:100: 130 Gruppen, 7,5 cm gezeichnet; 1:200: 80 Gruppen als ein Punkt von 16 cm; 1:500: unter der druckbaren Grösse." }, "fruit"),
  part("red-crabs", { en: "Crab apples flushed red, in the light", de: "Rot überlaufene Holzäpfel im Licht" }, "base", 2, {
    50: fruit(plant, 50, face(50, "blush", 4, 120, 0.35, 0.6), { ...hanging, prefix: "red-bunch", form: "pome", sizeM: 0.06, widthM: 0.062, count: 2, spreadDeg: 40, hang: 0.85 }),
    100: fruit(plant, 100, face(100, "blush", 2, 50, 0.35, 0.6), { ...hanging, prefix: "red-bunch", form: "pome", sizeM: 0.075, widthM: 0.078, count: 2, spreadDeg: 40, hang: 0.85 }),
    200: fruit(plant, 200, face(200, "blush", 2, 30, 0.35, 0.6), { ...hanging, prefix: "red-bunch", form: "mass", sizeM: 0.14, widthM: 0.14, hang: 0.85 }),
  }, { en: "1:50: 120 pairs on the upper face of the crown, where the sun flushes the fruit red, drawn 6 cm; 1:100: 50 pairs drawn 7.5 cm; 1:200: 30 dots of 14 cm; 1:500: below the printable feature.", de: "1:50: 120 Paare auf der oberen Kronenfläche, wo die Sonne die Früchte rötet, 6 cm gezeichnet; 1:100: 50 Paare, 7,5 cm gezeichnet; 1:200: 30 Punkte von 14 cm; 1:500: unter der druckbaren Grösse." }, "fruit"),
  part("low-crabs", { en: "Crab apples under the lower rim of the crown", de: "Holzäpfel unter dem unteren Kronenrand" }, "base", 3, {
    50: fruit(plant, 50, rim(50, 90), { ...hanging, prefix: "low-bunch", form: "pome", sizeM: 0.06, widthM: 0.062, count: 3, spreadDeg: 40, hang: 0.95 }),
    100: fruit(plant, 100, rim(100, 60), { ...hanging, prefix: "low-bunch", form: "pome", sizeM: 0.075, widthM: 0.078, count: 3, spreadDeg: 40, hang: 0.95 }),
    200: fruit(plant, 200, rim(200, 34), { ...hanging, prefix: "low-bunch", form: "mass", sizeM: 0.16, widthM: 0.16, hang: 0.95 }),
  }, { en: "1:50: up to 90 groups of three crab apples, drawn 6 cm, hanging under the lowest crown masses; 1:100: 60 drawn 7.5 cm; 1:200: 34 as one dot of 16 cm; 1:500: below the printable feature.", de: "1:50: bis zu 90 Gruppen aus drei Holzäpfeln, 6 cm gezeichnet, unter den untersten Kronenmassen; 1:100: 60, 7,5 cm gezeichnet; 1:200: 34 als ein Punkt von 16 cm; 1:500: unter der druckbaren Grösse." }, "fruit"),
  part("late-fruit", { en: "Crab apples left on the bare wood", de: "Am kahlen Holz verbliebene Holzäpfel" }, "base", 1.5, {
    50: garland(plant, 50, bearing[50], { ...pome, prefix: "crab", organ: "ball", sizeM: 0.05, stalkM: 0.004, hang: 0.8, count: 4, seed: "late", everyM: 0.3, most: 110, from: 0.2, least: 0.15 }),
    100: garland(plant, 100, bearing[100], { ...pome, prefix: "crab", organ: "ball", sizeM: 0.07, stalkM: 0.008, hang: 0.8, count: 3, seed: "late", everyM: 0.45, most: 70, from: 0.2, least: 0.15 }),
    200: garland(plant, 200, bearing[200], { ...pome, prefix: "crab", organ: "ball", sizeM: 0.12, stalkM: 0.016, hang: 0.8, count: 2, seed: "late", everyM: 0.7, most: 40, from: 0.2, least: 0.15 }),
  }, { en: "1:50: on 110 stretches of wood four crab apples drawn 5 cm hanging close under it, some 440 in all, the fruit that stays when the leaves go; 1:100: three drawn 7 cm on 70 stretches; 1:200: two dots of 12 cm on 40 stretches; 1:500: below the printable feature.", de: "1:50: auf 110 Abschnitten Holz je vier Holzäpfel, 5 cm gezeichnet, die dicht darunter hängen, insgesamt rund 440, die Früchte, die bleiben, wenn das Laub geht; 1:100: drei, 7 cm gezeichnet, auf 70 Abschnitten; 1:200: zwei Punkte von 12 cm auf 40 Abschnitten; 1:500: unter der druckbaren Grösse." }, "fruit"),
  part("windfalls", { en: "Crab apples on the ground", de: "Holzäpfel am Boden" }, "centre", 6, {
    50: windfalls(plant, 50, { ...pome, material: "crab-fruit-fallen", prefix: "windfall", radiusM: 3.7, rings: 26, sizeM: 0.038, each: 10, inner: 0.15 }),
    100: windfalls(plant, 100, { ...pome, material: "crab-fruit-fallen", prefix: "windfall", radiusM: 3.7, rings: 14, sizeM: 0.034, each: 7, inner: 0.15 }),
    200: windfalls(plant, 200, { ...pome, material: "crab-fruit-fallen", prefix: "windfall", radiusM: 3.5, rings: 7, sizeM: 0.06, each: 5, inner: 0.15 }),
  }, { en: "1:50: about two hundred crab apples of 3 cm strewn under the crown; 1:100: about a hundred; 1:200: about thirty-five, raised to 6 cm; 1:500: below the printable feature.", de: "1:50: rund zweihundert Holzäpfel von 3 cm, unter der Krone verstreut; 1:100: rund hundert; 1:200: rund fünfunddreissig, auf 6 cm angehoben; 1:500: unter der druckbaren Grösse." }),
  part("petals", { en: "Fallen petals", de: "Abgefallene Blütenblätter" }, "centre", 1, {
    50: litter(plant, 50, { ...petal, prefix: "petal", radiusM: 4.1, rings: 14, leafM: 0.03, widthM: 0.024, density: 0.55, thicknessM: 0.01 }),
    100: litter(plant, 100, { ...petal, prefix: "petal", radiusM: 4, rings: 6, leafM: 0.03, widthM: 0.024, density: 0.3 }),
  }, { en: "1:50: scattered groups of petals of 16 mm under the crown; 1:100: scattered groups, drawn 3 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: verstreute Gruppen aus Blütenblättern von 16 mm unter der Krone; 1:100: verstreute Gruppen, 3 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 12, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 4.3, rings: 18, leafM: 0.07, widthM: 0.045, density: 0.6, thicknessM: 0.012 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 4.3, rings: 8, leafM: 0.1, widthM: 0.065, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 3.8, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 3.9, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered groups of leaves of 6 by 4 cm; 1:100: scattered groups, the leaves drawn 10 cm; 1:200: six patches; 1:500: one disc under the crown.", de: "1:50: verstreute Gruppen aus Blättern von 6 auf 4 cm; 1:100: verstreute Gruppen, die Blätter 10 cm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 120, {
    50: snow(plant, 50, { ...cold, prefix: "snow", on: [...plant.levels[50].wood.filter(limbs), ...grown[50]], depthM: 0.05, minRadiusM: 0.012 }),
    100: snow(plant, 100, { ...cold, prefix: "snow", on: [...plant.levels[100].wood.filter(limbs), ...grown[100]], depthM: 0.06, minRadiusM: 0.015 }),
    200: snow(plant, 200, { ...cold, prefix: "snow", on: [...plant.levels[200].wood.filter(limbs), ...grown[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...cold, prefix: "snow", on: [...plant.levels[500].wood.filter(limbs), ...grown[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and branch from 24 mm that rises less than 50 degrees; 1:100: on wood from 30 mm; 1:200: from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 24 mm, der flacher als 50 Grad steigt; 1:100: auf Holz ab 30 mm; 1:200: ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

const crown = <T>(early: T, mid: T = early, late: T = mid, shade: T = late) => ({ "early-leaves": early, "mid-leaves": mid, "late-leaves": late, "shade-leaves": shade });
const OPEN = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const SWELL = [0.88, 0.95, 1.03, 1.03, 1.03, 1.03, 0.9, 0.8, 0.75];
const LINGER = [0.88, 0.95, 1.03, 1.03, 1.03, 1.03, 1.03, 0.92, 0.8];
const LEAFED = OPEN;
const GROWN = [0.88, 0.95, 1.02, 1.02, 1.02, 1.02, 1.02, 1.01, 1.01];
const SKIN = [0, 0, 0.6, 1, 1, 0, 0, 0, 0];
const BACK = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const season: Season = {
  asset: "crab-apple",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf clumps and tuned by eye against descriptions of Malus sylvestris in winter, blossom and fruit (sources in the ticket report of modeller m07).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubklumpen gewachsen und nach Augenmass an Beschreibungen von Malus sylvestris im Winter, in Blüte und Frucht abgestimmt (Quellen im Ticketbericht von Modellierer m07)." } },
  poses: { "autumn-fruit": { en: "Calm", de: "Windstille" }, "fruit-breeze": { en: "Breeze", de: "Brise" }, "autumn-gale": { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature European wild crab apple (Malus sylvestris): a short, slightly leaning and twisted stem of 1.3 m, four low limbs spreading almost horizontally, a central leader and thorny short shoots under a dense, broad and rounded crown.", de: "Ein ausgewachsener europäischer Holzapfel (Malus sylvestris): ein kurzer, leicht geneigter und gedrehter Stamm von 1,3 m, vier tiefe, fast waagerecht ausladende Äste, ein Mitteltrieb und dornige Kurztriebe unter einer dichten, breiten und runden Krone." },
  materials: [
    tint("crab-flower-bud", { en: "Pink flower buds", de: "Rosa Blütenknospen" }, "#d27f93"),
    tint("crab-flower-opening", { en: "Opening flowers, pink outside", de: "Aufgehende Blüten, aussen rosa" }, "#ecbec6"),
    tint("crab-flower", { en: "Open flowers, white with a pink flush", de: "Offene Blüten, weiss mit rosa Hauch" }, "#f7eeea"),
    tint("crab-flower-blush", { en: "Open flowers with pink backs", de: "Offene Blüten mit rosa Rückseite" }, "#f2d7da"),
    tint("crab-leaf-blotched", { en: "Pale yellow leaves going brown", de: "Blassgelbes Laub mit Braun" }, "#b39a4c"),
    tint("crab-leaf-snowed", { en: "Foliage under snow", de: "Laub unter Schnee" }, "#dfe6e2"),
    tint("crab-fruit-red", { en: "Crab apples flushed red", de: "Rot überlaufene Holzäpfel" }, "#cc5a36"),
    tint("crab-fruit-turning", { en: "Crab apples turning yellow", de: "Gelb werdende Holzäpfel" }, "#cdc24a"),
    tint("crab-blossom-frost", { en: "Blossom and outer leaves browned by late frost", de: "Vom Spätfrost gebräunte Blüten und äussere Blätter" }, "#b59a7c"),
    tint("crab-petal-fall", { en: "Fallen petals", de: "Abgefallene Blütenblätter" }, "#f0e4dd"),
    tint("crab-leaf-young", { en: "Bright green folded young leaves", de: "Hellgrüne, gefaltete junge Blätter" }, "#9cb85a"),
    tint("crab-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrüne junge Blätter" }, "#7ea648"),
    tint("crab-leaf-turning", { en: "Leaves turning, green going yellow", de: "Sich verfärbendes Laub, grün bis gelb" }, "#93a04a"),
    tint("crab-leaf-yellow", { en: "Clear pale yellow leaves at the height of colour", de: "Klar blassgelbes Laub auf dem Höhepunkt der Färbung" }, "#d4c460"),
    tint("crab-leaf-autumn", { en: "Pale yellow autumn leaves", de: "Blassgelbe Herbstblätter" }, "#c6b257"),
    tint("crab-leaf-brown", { en: "Yellow-brown last leaves", de: "Gelbbraune letzte Blätter" }, "#977a45"),
    tint("crab-leaf-dry", { en: "Rolled leaves in drought", de: "Eingerollte Blätter bei Trockenheit" }, "#929a60"),
    tint("crab-leaf-frost", { en: "Leaves and blossom browned by late frost", de: "Vom Spätfrost gebräuntes Laub und Blüten" }, "#72603f"),
    tint("crab-fruit-green", { en: "Hard green crab apples", de: "Harte grüne Holzäpfel" }, "#7d9c48"),
    tint("crab-fruit-yellow", { en: "Yellow crab apples in autumn", de: "Gelbe Holzäpfel im Herbst" }, "#dcc34a"),
    tint("crab-fruit-late", { en: "Yellow crab apples left on the wood", de: "Am Holz verbliebene gelbe Holzäpfel" }, "#c4a548"),
    tint("crab-fruit-mummy", { en: "Brown shrivelled crab apples", de: "Braune, geschrumpfte Holzäpfel" }, "#6a4b33"),
    tint("crab-fruit-fallen", { en: "Fallen crab apples, yellow turning brown", de: "Gefallene Holzäpfel, gelb bis braun" }, "#b89a48"),
    tint("crab-litter", { en: "Fallen leaves, yellow-brown", de: "Falllaub, gelbbraun" }, "#9a7f45"),
    tint("crab-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "crab-bark": "#6b6257", "crab-bark-young": "#756a5c", "crab-twig": "#766050", "crab-wood": "#c8a67c", "crab-leaf-sun": "#55813a", "crab-leaf-shade": "#416632", "crab-fruit": "#b9b84e" },
  tissues: [
    { id: "early-leaves", title: { en: "Leaf clumps that flower and turn first, outside and on top", de: "Laubklumpen, die zuerst blühen und färben, aussen und oben" }, materials: ["crab-leaf-sun"], ids: EARLY, pivot: "centre" },
    { id: "mid-leaves", title: { en: "Leaf clumps that flower and turn next", de: "Laubklumpen, die danach blühen und färben" }, materials: ["crab-leaf-sun"], ids: MID, regions: ["leaf-sun"], strokes: marks(plant, /^fol-.*(leaf|arc)/u), pivot: "centre" },
    { id: "late-leaves", title: { en: "Leaf clumps low and inside, green in blossom time and last to turn", de: "Laubklumpen unten und innen, zur Blütezeit grün und zuletzt gefärbt" }, materials: ["crab-leaf-sun"], ids: LATE, pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaf lobes", de: "Schattenlaub-Lappen" }, materials: ["crab-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "fruit", title: { en: "Crab apples", de: "Holzäpfel" }, materials: ["crab-fruit"], regions: ["fruit"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { ...crown(look(0)), fruit: look(0) }, { twigs: look(1), "bare-twigs": look(1), "late-fruit": look([0.4, 0.15, 0], 1, ["crab-fruit-late", "crab-fruit-mummy"]), windfalls: look([0.7, 0.3, 0], 1, ["crab-fruit-fallen", "crab-fruit-mummy"]), litter: look([0.7, 0.2, 0]) }, { en: "Bare: a dense, twisted crown of fine, much-forked wood with thorny short shoots; the last crab apples shrivel.", de: "Kahl: eine dichte, gedrehte Krone aus feinem, vielfach gegabeltem Holz mit dornigen Kurztrieben; die letzten Holzäpfel schrumpfen." }),
    stage(plant, "bud-burst", { ...crown(look(0)), fruit: look(0) }, { twigs: look(1), "bare-twigs": look(1), rosettes: look([0.2, 0.8, 1], [0.5, 0.62, 0.75], "crab-leaf-young"), "flower-buds": look([0, 0.6, 1], [0.6, 0.8, 1]) }, { en: "Rosettes of bright green folded leaves and pink bud knots all along the wood.", de: "Rosetten hellgrüner, gefalteter Blätter und rosa Knospenknäuel entlang des ganzen Holzes." }),
    stage(plant, "flowering", { ...crown(look(OPEN, SWELL, ["crab-flower-blush", "crab-flower"]), look(OPEN, LINGER, ["crab-flower-opening", "crab-flower-blush"]), look(LEAFED, GROWN, "crab-leaf-fresh"), look(LEAFED, GROWN, ["crab-leaf-fresh", "crab-leaf-shade"])), fruit: look(0) }, { twigs: look(1), "bare-twigs": look([1, 1, 0, 0, 0, 0, 0, 0, 0]), rosettes: look([1, 0.4, 0, 0, 0, 0, 0, 0, 0], [0.75, 0.9], ["crab-leaf-young", "crab-leaf-fresh"]), "flower-buds": look([1, 0.5, 0, 0, 0, 0, 0, 0, 0]), flowers: look([0.6, 0.4, 0, 0, 0, 0, 0, 0, 0], [0.6, 0.8, 1, 1, 1, 1, 1, 1, 1], ["crab-flower-opening", "crab-flower"]), "crown-flowers": look(SKIN, [0.6, 0.6, 0.8, 1, 1, 1, 1, 1, 1]), "crown-buds": look([0, 0, 1, 1, 0.5, 0, 0, 0, 0]), "crown-leaves": look(SKIN, [0.6, 0.6, 0.7, 0.8, 0.9, 1, 1, 1, 1]), "leaf-coat": look([0, 0, 0, 0, 0, 1, 1, 1, 1], [0.75, 0.75, 0.75, 0.75, 0.75, 0.8, 0.9, 1, 1.04]), petals: look([0, 0, 0, 0, 0.2, 0.5, 0.8, 1, 1]) }, { en: "The outer crown is white blossom with a pink flush over young green leaves, clusters of open flowers and pink buds on its face; towards the end the petals fall and the foliage closes.", de: "Die äussere Krone ist weisse, rosa überhauchte Blüte über jungem grünem Laub, Büschel offener Blüten und rosa Knospen auf ihrer Oberfläche; gegen Ende fallen die Blütenblätter, und das Laub schliesst sich." }),
    stage(plant, "fruit-green", { ...crown(look(BACK, [1.02, 1], ["crab-leaf-fresh", "crab-leaf-sun"]), look(BACK, [1.02, 1], ["crab-leaf-fresh", "crab-leaf-sun"]), look(1, [1.01, 1], ["crab-leaf-fresh", "crab-leaf-sun"]), look(1, [1.01, 1], "crab-leaf-shade")), fruit: look([0, 0, 0, 0.5, 1], [0.86, 0.86, 0.86, 0.9, 0.95], "crab-fruit-green") }, { twigs: look(1), "leaf-coat": look([1, 1, 0, 0, 0, 0, 0, 0, 0], 1.04), petals: look([1, 0.4, 0, 0, 0]), crabs: look([0, 0, 0.5, 1, 1], [0.5, 0.5, 0.55, 0.7, 0.85], ["crab-fruit-green", "crab-fruit"]), "red-crabs": look([0, 0, 0.5, 1, 1], [0.5, 0.5, 0.55, 0.7, 0.85], ["crab-fruit-green", "crab-fruit"]), "low-crabs": look([0, 0, 0.5, 1, 1], [0.5, 0.5, 0.55, 0.7, 0.85], ["crab-fruit-green", "crab-fruit"]) }, { en: "The crown is a dense dome; hard green crab apples swell on long stalks all over it.", de: "Die Krone ist eine dichte Kuppel; überall schwellen harte grüne Holzäpfel an langen Stielen." }),
    stage(plant, "fruit-ripe", { ...crown(look(1)), fruit: look(1, [0.95, 1], ["crab-fruit-green", "crab-fruit"]) }, { twigs: look(1), crabs: look(1, [0.85, 1.05], ["crab-fruit-turning", "crab-fruit-yellow"]), "red-crabs": look(1, [0.85, 1.05], ["crab-fruit-turning", "crab-fruit-red"]), "low-crabs": look(1, [0.85, 1.05], ["crab-fruit-turning", "crab-fruit-yellow"]), windfalls: look([0, 0.15, 0.4]) }, { en: "The crown is hung all over its face and under its rim with groups of round yellow crab apples, those in the light flushed red; the first lie under the tree.", de: "Die Krone ist über ihre ganze Oberfläche und unter ihrem Rand mit Gruppen runder gelber Holzäpfel behangen, jene im Licht rot überlaufen; die ersten liegen unter dem Baum." }),
    stage(plant, "autumn-colour", { ...crown(look(1, [1, 1.015], ["crab-leaf-sun", "crab-leaf-turning", "crab-leaf-yellow", "crab-leaf-autumn"]), look(1, [1, 1.015], ["crab-leaf-sun", "crab-leaf-sun", "crab-leaf-turning", "crab-leaf-yellow", "crab-leaf-autumn"]), look(1, [1, 1.015], ["crab-leaf-sun", "crab-leaf-sun", "crab-leaf-sun", "crab-leaf-turning"]), look(1, [1, 1.015], ["crab-leaf-shade", "crab-leaf-sun", "crab-leaf-turning", "crab-leaf-yellow"])), fruit: look([1, 0.9, 0.8, 0.7, 0.6], 1, ["crab-fruit", "crab-fruit-yellow"]) }, { twigs: look(1), crabs: look([1, 0.9, 0.8, 0.7, 0.6], 1.05, "crab-fruit-yellow"), "red-crabs": look([1, 0.9, 0.8, 0.7, 0.65], 1.05, "crab-fruit-red"), "low-crabs": look([1, 0.85, 0.7, 0.6, 0.5], 1.05, "crab-fruit-yellow"), windfalls: look([0.4, 0.8, 1]), litter: look([0, 0.15, 0.35]) }, { en: "Leaves turn pale yellow with some brown, outside and on top first; the yellow fruit stands out and much of it lies on the ground.", de: "Das Laub wird blassgelb mit etwas Braun, zuerst aussen und oben; die gelben Früchte leuchten hervor, viele liegen am Boden." }),
    stage(plant, "leaf-fall", { ...crown(look([1, 0.5, 0.2, 0.05, 0], [1.015, 0.9], ["crab-leaf-autumn", "crab-leaf-brown"]), look([1, 0.7, 0.35, 0.1, 0], [1.015, 0.9], ["crab-leaf-autumn", "crab-leaf-blotched", "crab-leaf-brown"]), look([1, 0.8, 0.55, 0.3, 0.06], [1.015, 0.9], ["crab-leaf-turning", "crab-leaf-yellow", "crab-leaf-autumn"]), look([1, 0.4, 0.1, 0, 0], [1.015, 0.9], ["crab-leaf-yellow", "crab-leaf-autumn", "crab-leaf-brown"])), fruit: look([0.6, 0, 0, 0, 0, 0, 0, 0, 0], 1, "crab-fruit-yellow") }, { twigs: look(1), "bare-twigs": look(BACK), crabs: look([0.6, 0, 0, 0, 0, 0, 0, 0, 0], 1.05, "crab-fruit-yellow"), "red-crabs": look([0.65, 0, 0, 0, 0, 0, 0, 0, 0], 1.05, "crab-fruit-red"), "low-crabs": look([0.5, 0, 0, 0, 0, 0, 0, 0, 0], 1.05, "crab-fruit-yellow"), "late-fruit": look([0, 1, 1, 1, 1, 0.85, 0.7, 0.55, 0.4], 1, ["crab-fruit-yellow", "crab-fruit-late"]), windfalls: look([1, 0.7], 1), litter: look([0.35, 0.8, 1]) }, { en: "The last yellow-brown leaves drop, the low clumps last; thorny short shoots and forgotten yellow crab apples show on the bare wood.", de: "Die letzten gelbbraunen Blätter fallen, die tiefen Klumpen zuletzt; dornige Kurztriebe und vergessene gelbe Holzäpfel zeigen sich am kahlen Holz." }),
  ],
  weather: {
    snow: { tissues: { ...crown({ share: 1, size: 1, material: "crab-leaf-snowed" }), fruit: { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on the low limbs and the dense wood; leaves, where there are any, pale under their load.", de: "Schneegrate auf den tiefen Ästen und dem dichten Holz; Laub, wo vorhanden, wird unter seiner Last blass." } },
    drought: { tissues: { ...crown({ share: 0.8, size: 0.93, material: "crab-leaf-dry" }, { share: 0.9, size: 0.94, material: "crab-leaf-dry" }, { share: 0.75, size: 0.93, material: "crab-leaf-dry" }, { share: 0.55, size: 0.92, material: "crab-leaf-dry" }), fruit: { share: 0.65, size: 0.85 } }, parts: [], notes: { en: "Leaves roll and yellow from the inner crown, fruit stays small and drops early.", de: "Die Blätter rollen sich ein und vergilben von innen, die Früchte bleiben klein und fallen früh." } },
    frost: { tissues: { ...crown({ share: 0.85, size: 0.95, material: "crab-blossom-frost" }, { share: 0.85, size: 0.95, material: "crab-blossom-frost" }, { share: 0.9, size: 0.96, material: "crab-leaf-frost" }, { share: 0.9, size: 0.96, material: "crab-leaf-frost" }), fruit: { share: 0.4, size: 0.9 } }, parts: [], notes: { en: "A late frost browns blossom and young leaves and thins the fruit set.", de: "Spätfrost bräunt Blüten und junges Laub und lichtet den Fruchtansatz." } },
  },
  swatches: swatchesFor({ "crab-flower-bud": "pink", "crab-flower-opening": "pink", "crab-flower": "white", "crab-blossom-frost": "brown", "crab-flower-blush": "pink", "crab-leaf-blotched": "orange", "crab-leaf-snowed": "snow", "crab-fruit-red": "red", "crab-fruit-turning": "yellow", "crab-petal-fall": "white", "crab-leaf-young": "fresh", "crab-leaf-fresh": "fresh", "crab-leaf-turning": "fresh", "crab-leaf-yellow": "yellow", "crab-leaf-autumn": "yellow", "crab-leaf-brown": "brown", "crab-leaf-dry": "yellow", "crab-leaf-frost": "brown", "crab-fruit-green": "fresh", "crab-fruit-yellow": "yellow", "crab-fruit-late": "yellow", "crab-fruit-mummy": "dark", "crab-fruit-fallen": "yellow", "crab-litter": "brown", "crab-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
console.log("masses no wood reaches at 1:50:", unreached(plant, 50, all[50]).join(" ") || "none");

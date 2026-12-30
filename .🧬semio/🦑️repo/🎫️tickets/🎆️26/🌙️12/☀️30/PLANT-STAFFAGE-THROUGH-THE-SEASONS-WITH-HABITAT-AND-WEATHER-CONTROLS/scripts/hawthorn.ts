/** 🌿️ The seasons of the common hawthorn (Crataegus monogyna): `node hawthorn.ts [out.json]` writes `🗂️catalog/🌳️vegetation/hawthorn/🍂️season/🔣️.json`.
 *
 * Habit after the sources named in `../report-m07.md`: a very dense tangle of thin, zigzag grey twigs whose short side shoots end in thorns; small deeply lobed leaves that are out weeks before the blossom; flat white corymbs all over the dome in May; dark red haws that stay after the leaves into winter.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m07/lib.ts — short shoots, garlands, places on the crown masses
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, census, ends, fruit, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "./kit/🟦️.ts";
import { asTwigs, cluster, covered, garland, marks, rooted, shortShoots, swatchesFor } from "./m07/lib.ts";
import { cloud, filled, leaders, skinSites, turning, reaching, unreached } from "./f02/lib.ts";

const plant = readPlant("hawthorn");
const per = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;

const habit: Habit = { seed: "hawthorn", spacingM: 0.3, stepM: 0.11, killM: 0.24, inertia: 0.78, light: 0.14, hostRadiusM: 0.1, tipRadiusM: 0.0052, maxLengthM: 2.6, reachM: 1.4, coneDeg: 72, turnDeg: 17, forkDeg: 70, slender: 18, lateralShare: 0.68, tip: "straight", lofts: 300, minLengthM: 0.2 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.55, stepM: 0.18, killM: 0.44, tipRadiusM: 0.01, lofts: 160, minLengthM: 0.34 },
  200: { ...habit, spacingM: 0.8, stepM: 0.26, killM: 0.64, tipRadiusM: 0.02, lofts: 60, minLengthM: 0.5, reachM: 2 },
  500: { ...habit, spacingM: 1.2, stepM: 0.4, killM: 1.0, tipRadiusM: 0.05, lofts: 24, minLengthM: 0.7, hostRadiusM: 0.3, reachM: 2.8 },
};
const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("root");
const led = per((s) => leaders(plant, s, { seed: "hawthorn", minRadiusM: s === 500 ? 0.05 : 0.016, slender: 12, light: 0.1, out: 0.15, tipRadiusM: habits[s].tipRadiusM, from: limbs, wander: 0.25 }));
const sprung = per((s) => rooted(plant.levels[s].wood.filter(limbs), [...led[s], ...grow(filled(plant, 0.86), s, habits[s], { from: limbs })]));
const grown = per((s) => (s > 100 ? sprung[s] : [...sprung[s], ...reaching(plant, s, sprung[s], { seed: "hawthorn", tipRadiusM: habits[s].tipRadiusM })]));
const bearing = per((s) => [...asTwigs(plant.levels[s].wood.filter((w) => limbs(w) && w.radii[0]! < 0.04)), ...grown[s]]);

const forks: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "may", phyllotaxis: "alternate", divergenceDeg: 160, nodes: 4, everyM: 0.2, angleDeg: 66, lengthM: 0.26, radiusM: 0.0052, lift: 0.05, keep: 0.18, minLengthM: 0.5 }),
  100: ends(plant, 100, grown[100], { seed: "may", phyllotaxis: "alternate", divergenceDeg: 160, nodes: 2, everyM: 0.28, angleDeg: 66, lengthM: 0.32, radiusM: 0.01, lift: 0.05, keep: 0.4, minLengthM: 0.8 }),
  200: [], 500: [],
};
const thornSites = (s: Scale, everyM: number): Site[] => nodes(plant, bearing[s], { everyM, phyllotaxis: "alternate", divergenceDeg: 160, angleDeg: 84, from: 0.08, to: 0.95 });
const thorns: Record<Scale, Twig[]> = {
  50: shortShoots(plant, 50, take(thornSites(50, 0.1), 90, "chance", { seed: "thorn" }), { seed: "thorn", lengthM: 0.05, radiusM: 0.0052, kinkDeg: 4, joints: 2, lift: 0, endShare: 0.3, vary: 0.5 }),
  100: shortShoots(plant, 100, take(thornSites(100, 0.2), 70, "chance", { seed: "thorn" }), { seed: "thorn", lengthM: 0.1, radiusM: 0.01, kinkDeg: 4, joints: 2, lift: 0, endShare: 0.5, vary: 0.4 }),
  200: [], 500: [],
};
const all = per((s) => [...grown[s], ...forks[s], ...thorns[s]]);
const inside = per((s) => rooted(plant.levels[s].wood.filter(limbs), all[s].filter((t) => covered(t, plant.levels[s].masses, 0.62))));
const outside = per((s) => all[s].filter((t) => !inside[s].includes(t)));
const skin = per((s) => [...skinSites(plant, plant.levels[s].masses, { seed: "may", per: s === 50 ? 7 : s === 100 ? 5 : 4, sinkM: s === 50 ? 0.04 : s === 100 ? 0.05 : 0.07, lift: 0.3, spread: 1.1, most: s === 50 ? 500 : s === 100 ? 290 : s === 200 ? 150 : 34 }), ...skinSites(plant, plant.levels[s].masses, { seed: "may-top", per: 6, sinkM: s === 50 ? 0.04 : s === 100 ? 0.05 : 0.07, lift: 0.95, spread: 0.9, least: 0.6, most: s === 50 ? 60 : s === 100 ? 30 : s === 200 ? 20 : 6 })]);
const some = (s: Scale, count: number): Site[] => [...skinSites(plant, plant.levels[s].masses, { seed: "haw", per: 3, sinkM: 0.05, lift: 0.15, most: Math.round(count * 0.7), least: 0.08 }), ...skinSites(plant, plant.levels[s].masses, { seed: "low-haw", per: 3, sinkM: 0.05, lift: -0.75, most: Math.round(count * 0.3), highest: 0.5 })];
const [EARLY, MID, LATE] = turning(plant, "hawthorn-leaf-sun", 3, "hawthorn", 0.4) as [string[], string[], string[]];

const bark = { material: "hawthorn-twig", tone: 0.42, prefix: "twig" };
const white = { material: "hawthorn-flower", tone: 0.93 };
const haw = { material: "hawthorn-haw", tone: 0.3 };
const young = { material: "hawthorn-leaf-young", tone: 0.66 };
const fallen = { material: "hawthorn-litter", tone: 0.6 };
const cold = { material: "hawthorn-snow", tone: 0.96 };

const parts = [
  part("twigs", { en: "Thorny twigwork inside the leaf lobes", de: "Dorniges Zweigwerk im Inneren der Laublappen" }, "base", 25, {
    50: twigSolids(plant, inside[50], bark), 100: twigSolids(plant, inside[100], bark), 200: twigSolids(plant, inside[200], bark), 500: twigSolids(plant, inside[500], bark),
  }, { en: "The grown branches, side shoots and thorn shoots that lie wholly inside the leaf lobes of the plant: present all year, hidden by the leaves in summer. 1:50: down to shoots of 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm.", de: "Die gewachsenen Zweige, Seitentriebe und Dorntriebe, die ganz in den Laublappen der Pflanze liegen: das ganze Jahr vorhanden, im Sommer vom Laub verdeckt. 1:50: bis zu Trieben von 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm." }, "branch-bark"),
  part("bare-twigs", { en: "Zigzag grey twigs with thorns, seen when the dome is open", de: "Graue Zickzack-Zweige mit Dornen, sichtbar bei offener Kuppel" }, "base", 30, {
    50: twigSolids(plant, outside[50], { ...bark, prefix: "bare" }), 100: twigSolids(plant, outside[100], { ...bark, prefix: "bare" }), 200: twigSolids(plant, outside[200], { ...bark, prefix: "bare" }), 500: twigSolids(plant, outside[500], { ...bark, prefix: "bare" }),
  }, { en: "The wood that shows between and in front of the leaf lobes, left out while the dome is closed. 1:50: thin, often turning branches down to 10 mm, side shoots of 26 cm standing off wide near the branch ends and 90 straight thorn shoots of 3 to 8 cm almost square to the wood (the true thorns of 1 to 2.5 cm and the buds of 2 mm lie below the printable feature; drawn are the longest, the thorn-tipped short shoots); 1:100: the same wood wider apart at 20 mm with 70 thorn shoots of 10 cm; 1:200: the leading branches at 40 mm; 1:500: the few limbs at 100 mm that close the outline of the bare dome.", de: "Das Holz, das zwischen und vor den Laublappen sichtbar ist, bei geschlossener Kuppel weggelassen. 1:50: dünne, oft die Richtung wechselnde Zweige bis 10 mm, Seitentriebe von 26 cm, die nahe den Zweigenden weit abstehen, und 90 gerade Dorntriebe von 3 bis 8 cm fast rechtwinklig zum Holz (die echten Dornen von 1 bis 2,5 cm und die Knospen von 2 mm liegen unter der druckbaren Grösse; gezeichnet sind die längsten, die dornspitzigen Kurztriebe); 1:100: dasselbe Holz in weiterem Abstand mit 20 mm und 70 Dorntrieben von 10 cm; 1:200: die führenden Zweige mit 40 mm; 1:500: die wenigen Äste mit 100 mm, die den Umriss der kahlen Kuppel schliessen." }, "branch-bark"),
  part("leaf-tufts", { en: "Small lobed young leaves along the twigs", de: "Kleine gelappte junge Blätter entlang der Zweige" }, "base", 12, {
    50: garland(plant, 50, bearing[50], { ...young, prefix: "tuft", organ: "tuft", sizeM: 0.075, widthM: 0.058, spreadDeg: 58, count: 7, seed: "leaf", everyM: 0.26, most: 170, from: 0.1 }),
    100: garland(plant, 100, bearing[100], { ...young, prefix: "tuft", organ: "tuft", sizeM: 0.09, widthM: 0.07, spreadDeg: 58, count: 6, seed: "leaf", everyM: 0.4, most: 90, from: 0.1 }),
    200: garland(plant, 200, bearing[200], { ...young, prefix: "tuft", organ: "tuft", sizeM: 0.15, widthM: 0.11, spreadDeg: 58, count: 5, seed: "leaf", everyM: 0.6, most: 60, from: 0.1 }),
  }, {en: "1:50: on 170 stretches of 26 cm of twig seven tufts of small lobed leaves, each tuft one oval body of 7 by 5.5 cm standing off the wood (single leaves of 4 cm with their lobes would be all outline); 1:100: six tufts drawn 9 cm on 90 stretches; 1:200: five tufts of 15 cm on 60 stretches; 1:500: the crown masses alone carry the leaves.", de: "1:50: auf 170 Abschnitten von 26 cm Zweig je sieben Büschel kleiner gelappter Blätter, jedes Büschel ein ovaler Körper von 7 auf 5,5 cm, der vom Holz absteht (Einzelblätter von 4 cm mit ihren Lappen wären nur Umriss); 1:100: sechs Büschel, 9 cm gezeichnet, auf 90 Abschnitten; 1:200: fünf Büschel von 15 cm auf 60 Abschnitten; 1:500: allein die Kronenmassen tragen das Laub." }, "leaf-sun"),
  part("corymbs", { en: "White corymbs covering the dome", de: "Weisse Schirmrispen, die die Kuppel bedecken" }, "base", 6, {
    50: blossom(plant, 50, skin[50], { ...white, prefix: "corymb", form: "mass", flowerM: 0.34, lengthM: 0.06, widthM: 0.38, hang: 0 }),
    100: blossom(plant, 100, skin[100], { ...white, prefix: "corymb", form: "mass", flowerM: 0.34, lengthM: 0.08, widthM: 0.38, hang: 0 }),
    200: blossom(plant, 200, skin[200], { ...white, prefix: "corymb", form: "mass", flowerM: 0.44, lengthM: 0.12, widthM: 0.5, hang: 0 }),
    500: blossom(plant, 500, skin[500], { ...white, prefix: "corymb", form: "mass", flowerM: 0.7, lengthM: 0.2, widthM: 0.8, hang: 0 }),
  }, { en: "1:50: up to 560 flat patches of 38 cm lying on the outer faces of the leaf lobes, each patch a group of eight to ten corymbs of 5 to 8 cm grown together (single flowers of 0.2 mm and single corymbs of 1.2 mm on paper would be all outline); together they whiten most of the dome; 1:100: 300 patches of 38 cm; 1:200: 160 patches of 50 cm; 1:500: 40 patches of 80 cm.", de: "1:50: bis zu 560 flache Flecken von 38 cm, die auf den Aussenseiten der Laublappen liegen, jeder Fleck eine Gruppe aus acht bis zehn zusammengewachsenen Schirmrispen von 5 bis 8 cm (Einzelblüten von 0,2 mm und einzelne Rispen von 1,2 mm auf dem Papier wären nur Umriss); zusammen färben sie den grössten Teil der Kuppel weiss; 1:100: 300 Flecken von 38 cm; 1:200: 160 Flecken von 50 cm; 1:500: 40 Flecken von 80 cm." }, "leaf-sun"),
  part("leaf-coat", { en: "Young foliage closing the dome", de: "Junges Laub, das die Kuppel schliesst" }, "centre", 40, per((s) => cloud(plant, plant.levels[s].masses, { ...young, prefix: "coat" }, 0.96)), { en: "The crown masses of the plant once more, 4 % smaller, as the foliage that grows lobe by lobe at the end of leaf-out; every scale takes its own masses. When the dome has closed the masses of the plant take over.", de: "Die Kronenmassen der Pflanze ein zweites Mal, 4 % kleiner, als das Laub, das am Ende des Austriebs Lappen um Lappen wächst; jeder Massstab nimmt seine eigenen Massen. Ist die Kuppel geschlossen, übernehmen die Massen der Pflanze." }, "leaf-sun"),
  part("haws", { en: "Clusters of haws on the dome", de: "Büschel von Mehlbeeren auf der Kuppel" }, "base", 9, {
    50: cluster(plant, 50, some(50, 210), { ...haw, prefix: "haw", flowerM: 0.06, count: 6, stalkM: 0.05, spreadDeg: 80, depth: 0.5 }),
    100: cluster(plant, 100, some(100, 170), { ...haw, prefix: "haw", flowerM: 0.06, count: 7, stalkM: 0.07, spreadDeg: 80, depth: 0.5 }),
    200: fruit(plant, 200, skinSites(plant, plant.levels[200].masses, { seed: "haw", per: 3, sinkM: 0.07, lift: 0.2, most: 100, least: 0.08 }), { ...haw, prefix: "haw", form: "mass", sizeM: 0.08, widthM: 0.18, stalkM: 0, hang: 0 }),
  }, { en: "1:50: at 210 places on the face and under the lower rim of the dome a ring of six clusters of haws, each cluster one knot drawn 6 cm (six to ten haws of 1 cm); 1:100: scattered groups of seven knots drawn 6 cm; 1:200: 100 flat masses of 18 cm; 1:500: below the printable feature.", de: "1:50: an 210 Stellen auf der Oberfläche und unter dem unteren Rand der Kuppel ein Ring aus sechs Büscheln Mehlbeeren, jedes Büschel ein Knäuel, 6 cm gezeichnet (sechs bis zehn Mehlbeeren von 1 cm); 1:100: verstreute Gruppen aus sieben Knäueln, 6 cm gezeichnet; 1:200: 100 flache Massen von 18 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("late-haws", { en: "Haws on the bare twigs", de: "Mehlbeeren an den kahlen Zweigen" }, "base", 4, {
    50: garland(plant, 50, bearing[50], { ...haw, prefix: "late", organ: "ball", sizeM: 0.03, stalkM: 0.002, hang: 0.5, count: 9, seed: "haw", everyM: 0.24, most: 170, from: 0.25, least: 0.15 }),
    100: garland(plant, 100, bearing[100], { ...haw, prefix: "late", organ: "ball", sizeM: 0.03, stalkM: 0.004, hang: 0.5, count: 7, seed: "haw", everyM: 0.36, most: 80, from: 0.3, least: 0.2 }),
    200: garland(plant, 200, bearing[200], { ...haw, prefix: "late", organ: "ball", sizeM: 0.05, stalkM: 0.01, hang: 0.5, count: 5, seed: "haw", everyM: 0.55, most: 50, from: 0.3, least: 0.2 }),
  }, { en: "1:50: on 170 stretches of the outer twigs nine clusters of haws, each a knot drawn 3 cm, some 1500 in all; 1:100: seven knots drawn 3 cm on 80 stretches; 1:200: five knots drawn 5 cm on 50 stretches; 1:500: below the printable feature.", de: "1:50: auf 170 Abschnitten der äusseren Zweige je neun Büschel Mehlbeeren, jedes ein Knäuel, 3 cm gezeichnet, insgesamt rund 1500; 1:100: sieben Knäuel, 3 cm gezeichnet, auf 80 Abschnitten; 1:200: fünf Knäuel, 5 cm gezeichnet, auf 50 Abschnitten; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the dome", de: "Falllaub unter der Kuppel" }, "centre", 9, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 18, leafM: 0.05, widthM: 0.04, density: 0.6, thicknessM: 0.012 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 8, leafM: 0.08, widthM: 0.06, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 3.1, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 3.2, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered groups of small lobed leaves of 4 cm; 1:100: scattered groups, the leaves drawn 8 cm; 1:200: six patches; 1:500: one disc under the dome.", de: "1:50: verstreute Gruppen aus kleinen gelappten Blättern von 4 cm; 1:100: verstreute Gruppen, die Blätter 8 cm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe unter der Kuppel." }),
  part("snow", { en: "Snow on limbs, twigs and the dome", de: "Schnee auf Ästen, Zweigen und der Kuppel" }, "centre", 130, {
    50: snow(plant, 50, { ...cold, prefix: "snow", on: [...plant.levels[50].wood.filter(limbs), ...grown[50]], depthM: 0.05, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...cold, prefix: "snow", on: [...plant.levels[100].wood.filter(limbs), ...grown[100]], depthM: 0.06, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...cold, prefix: "snow", on: [...plant.levels[200].wood.filter(limbs), ...grown[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...cold, prefix: "snow", on: [...plant.levels[500].wood.filter(limbs), ...grown[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and twig from 22 mm that rises less than 50 degrees, the dense twigwork holds much of it; 1:100: on wood from 28 mm; 1:200: from 6 cm; 1:500: on the limbs from 12 cm. Leaves, where there are any, whiten instead.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 22 mm, der flacher als 50 Grad steigt; das dichte Zweigwerk hält viel davon; 1:100: auf Holz ab 28 mm; 1:200: ab 6 cm; 1:500: auf den Ästen ab 12 cm. Laub, wo vorhanden, wird stattdessen weiss." }),
];

const crown = <T>(early: T, mid: T = early, late: T = mid) => ({ "early-leaves": early, "mid-leaves": mid, "late-leaves": late });
const BACK = [0, 0, 1, 1, 1, 1, 1, 1, 1];
const season: Season = {
  asset: "hawthorn",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf lobes and tuned by eye against descriptions of Crataegus monogyna in winter, blossom and fruit (sources in the ticket report of modeller m07).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laublappen gewachsen und nach Augenmass an Beschreibungen von Crataegus monogyna im Winter, in Blüte und Frucht abgestimmt (Quellen im Ticketbericht von Modellierer m07)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "fresh-breeze": { en: "Fresh breeze", de: "Frische Brise" }, gale: { en: "Gale", de: "Sturm" } },
  summary: { en: "An open-grown common hawthorn of about 50 years, 6 m high: a short, leaning, fluted stem of 1.2 m divides into six crooked ascending limbs and an upright centre limb under a dense, rounded dome of thorny twigs that sweeps down to 1.2 m.", de: "Ein frei gewachsener Eingriffeliger Weissdorn von etwa 50 Jahren, 6 m hoch: ein kurzer, geneigter, spannrückiger Stamm von 1,2 m teilt sich in sechs knorrige, aufsteigende Äste und einen aufrechten Mittelast unter einer dichten, runden Kuppel aus dornigem Zweigwerk, die bis auf 1,2 m herabreicht." },
  materials: [
    tint("hawthorn-twig", { en: "Grey to red-brown twigs", de: "Graue bis rotbraune Zweige" }, "#75685d", { emissivity: 0.95 }),
    tint("hawthorn-leaf-young", { en: "Fresh yellow-green unfolding leaves", de: "Frisch gelbgrüne, sich entfaltende Blätter" }, "#a3bd55"),
    tint("hawthorn-leaf-fresh", { en: "Bright green young leaves", de: "Hellgrüne junge Blätter" }, "#7fa644"),
    tint("hawthorn-leaf-late", { en: "Slightly dulled late-summer leaves", de: "Leicht stumpfes Spätsommerlaub" }, "#4e6b3b"),
    tint("hawthorn-leaf-lime", { en: "Leaves turning, yellow-green", de: "Sich verfärbendes Laub, gelbgrün" }, "#a2ac48"),
    tint("hawthorn-leaf-autumn", { en: "Orange autumn leaves", de: "Orange Herbstblätter" }, "#c98a3a"),
    tint("hawthorn-leaf-yellow", { en: "Yellow autumn leaves", de: "Gelbe Herbstblätter" }, "#cdb14a"),
    tint("hawthorn-leaf-snowed", { en: "Foliage under snow", de: "Laub unter Schnee" }, "#dde5e0"),
    tint("hawthorn-leaf-russet", { en: "Reddish-brown autumn leaves", de: "Rotbraune Herbstblätter" }, "#9a5a34"),
    tint("hawthorn-leaf-brown", { en: "Brown-yellow last leaves", de: "Braungelbe letzte Blätter" }, "#8f6f3c"),
    tint("hawthorn-leaf-dry", { en: "Dull leaves in drought", de: "Stumpfes Laub bei Trockenheit" }, "#87905a"),
    tint("hawthorn-flower", { en: "White flowers with red anthers", de: "Weisse Blüten mit roten Staubbeuteln" }, "#f4efe6"),
    tint("hawthorn-flower-bud", { en: "Round greenish-white flower buds", de: "Runde, grünlichweisse Blütenknospen" }, "#d5dcb4"),
    tint("hawthorn-flower-spent", { en: "Fading flowers, pink-brown", de: "Verblühende Blüten, rosabraun" }, "#cdb39c"),
    tint("hawthorn-haw-turning", { en: "Haws turning red", de: "Sich rötende Mehlbeeren" }, "#c0502e"),
    tint("hawthorn-haw-green", { en: "Green haws", de: "Grüne Mehlbeeren" }, "#7f9648"),
    tint("hawthorn-haw", { en: "Dark red haws", de: "Dunkelrote Mehlbeeren" }, "#9e2a26"),
    tint("hawthorn-haw-old", { en: "Shrivelled dark haws", de: "Geschrumpfte, dunkle Mehlbeeren" }, "#55241f"),
    tint("hawthorn-litter", { en: "Fallen leaves, brown-yellow", de: "Falllaub, braungelb" }, "#94713c"),
    tint("hawthorn-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "hawthorn-bark": "#6f675c", "hawthorn-bark-young": "#7a7065", "hawthorn-wood": "#c9aa84", "hawthorn-leaf-sun": "#3f6a31", "hawthorn-leaf-shade": "#33562b" },
  tissues: [
    { id: "early-leaves", title: { en: "Leaf lobes that turn first, outside and on top", de: "Laublappen, die zuerst färben, aussen und oben" }, materials: ["hawthorn-leaf-sun"], ids: EARLY, pivot: "centre" },
    { id: "mid-leaves", title: { en: "Leaf lobes that turn next", de: "Laublappen, die danach färben" }, materials: ["hawthorn-leaf-sun"], ids: MID, regions: ["leaf-sun"], strokes: marks(plant, /^(leaf|arc)-/u), pivot: "centre" },
    { id: "late-leaves", title: { en: "Leaf lobes low and inside, last to turn", de: "Laublappen unten und innen, zuletzt gefärbt" }, materials: ["hawthorn-leaf-sun"], ids: LATE, pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", crown(look(0)), { twigs: look(1), "bare-twigs": look(1), "late-haws": look([0.45, 0.25, 0.08], [0.9, 0.75], ["hawthorn-haw", "hawthorn-haw-old"]), litter: look([0.7, 0.2, 0]) }, { en: "Bare: a very dense tangle of grey thorny twigs; a few shrivelled dark red haws still hang.", de: "Kahl: ein sehr dichtes Gewirr grauer, dorniger Zweige; einzelne geschrumpfte dunkelrote Mehlbeeren hängen noch." }),
    stage(plant, "leaf-out", crown(look(0)), { twigs: look(1), "bare-twigs": look(1), "leaf-tufts": look([0.15, 0.6, 1, 1, 1], [0.45, 0.6, 0.75, 0.9, 1], ["hawthorn-leaf-young", "hawthorn-leaf-fresh"]), "leaf-coat": look([0, 0, 0, 0, 0, 0.12, 0.3, 0.5, 0.7], [0.72, 0.72, 0.72, 0.72, 0.72, 0.76, 0.82, 0.88, 0.94], ["hawthorn-leaf-young", "hawthorn-leaf-fresh"]), "late-haws": look([0.08, 0, 0], 0.75, "hawthorn-haw-old") }, { en: "Small yellow-green lobed leaves unfold in tufts all along the twigs, weeks before the blossom; the twigwork still shows through, and only at the end the first lobes close.", de: "Kleine gelbgrüne, gelappte Blätter entfalten sich in Büscheln entlang der Zweige, Wochen vor der Blüte; das Zweigwerk scheint noch durch, erst am Ende schliessen sich die ersten Lappen." }),
    stage(plant, "flowering", crown(look(BACK, [1.02, 1], ["hawthorn-leaf-fresh", "hawthorn-leaf-sun"])), { twigs: look(1), "bare-twigs": look([1, 1, 0, 0, 0, 0, 0, 0, 0]), "leaf-tufts": look([1, 1, 0, 0, 0, 0, 0, 0, 0]), "leaf-coat": look([0.7, 1, 1, 0, 0, 0, 0, 0, 0], [0.94, 1, 1.04, 1.04, 1.04, 1.04, 1.04, 1.04, 1.04], "hawthorn-leaf-fresh"), corymbs: look([0, 0, 0, 0.6, 1, 1, 1, 1, 1], [0.6, 0.6, 0.6, 0.8, 1, 1, 1, 1, 1], ["hawthorn-flower-bud", "hawthorn-flower"]) }, { en: "The dome closes, round buds open into flat white corymbs and the dome is white over dark green leaves.", de: "Die Kuppel schliesst sich, runde Knospen öffnen sich zu flachen weissen Schirmrispen, und die Kuppel ist weiss über dunkelgrünem Laub." }),
    stage(plant, "full-leaf", crown(look(1)), { twigs: look(1), corymbs: look([1, 0.4, 0, 0, 0], [1, 0.8, 0.6, 0.6, 0.6], ["hawthorn-flower", "hawthorn-flower-spent"]), haws: look([0, 0, 0, 0.5, 1], [0.5, 0.5, 0.55, 0.65, 0.75], ["hawthorn-haw-green", "hawthorn-haw-turning"]) }, { en: "The blossom fades pink-brown and is gone by the middle of the stage, which is the authored dense dome; then green haws set.", de: "Die Blüte verblasst rosabraun und ist zur Mitte der Phase verschwunden, die die gezeichnete dichte Kuppel ist; danach setzen grüne Mehlbeeren an." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, ["hawthorn-leaf-sun", "hawthorn-leaf-late"])), { twigs: look(1), haws: look(1, [0.75, 1.05], ["hawthorn-haw-turning", "hawthorn-haw"]) }, { en: "Haws swell and turn dark red in heavy clusters all over the still green dome.", de: "Die Mehlbeeren schwellen und werden dunkelrot, in schweren Büscheln überall auf der noch grünen Kuppel." }),
    stage(plant, "autumn-colour", crown(look(1, [1, 0.98], ["hawthorn-leaf-late", "hawthorn-leaf-lime", "hawthorn-leaf-yellow", "hawthorn-leaf-autumn", "hawthorn-leaf-russet"]), look(1, [1, 0.98], ["hawthorn-leaf-late", "hawthorn-leaf-late", "hawthorn-leaf-lime", "hawthorn-leaf-yellow", "hawthorn-leaf-autumn"]), look(1, [1, 0.98], ["hawthorn-leaf-late", "hawthorn-leaf-late", "hawthorn-leaf-late", "hawthorn-leaf-lime", "hawthorn-leaf-yellow"])), { twigs: look(1), haws: look(1, 1.05, "hawthorn-haw"), litter: look([0, 0.1, 0.3]) }, { en: "Leaves turn reddish brown outside and on top, orange below, yellow low and inside; the dark red haws stay.", de: "Das Laub wird aussen und oben rotbraun, darunter orange, unten und innen gelb; die dunkelroten Mehlbeeren bleiben." }),
    stage(plant, "leaf-fall", crown(look([1, 0.6, 0.25, 0.05, 0], [0.98, 0.9], ["hawthorn-leaf-russet", "hawthorn-leaf-brown"]), look([1, 0.8, 0.45, 0.15, 0], [0.98, 0.9], ["hawthorn-leaf-autumn", "hawthorn-leaf-brown"]), look([1, 0.95, 0.65, 0.3, 0.08], [0.98, 0.9], ["hawthorn-leaf-yellow", "hawthorn-leaf-autumn", "hawthorn-leaf-brown"])), { twigs: look(1), "bare-twigs": look(1), haws: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1.05, "hawthorn-haw"), "late-haws": look([0, 0, 0.6, 1, 1, 0.9, 0.75, 0.6, 0.45], [1, 0.9], "hawthorn-haw"), litter: look([0.3, 0.8, 1]) }, { en: "The dome thins from the top to scattered brown-yellow leaves; thorns and dense clusters of red haws stand out on the twigs.", de: "Die Kuppel lichtet sich von oben bis auf verstreute braungelbe Blätter; Dornen und dichte Büschel roter Mehlbeeren treten an den Zweigen hervor." }),
  ],
  weather: {
    snow: { tissues: crown({ share: 1, size: 1, material: "hawthorn-leaf-snowed" }), parts: ["snow"], notes: { en: "Wet snow lies thick on the dense twigwork; the dome pales under it when it is in leaf.", de: "Nassschnee liegt dick auf dem dichten Zweigwerk; die belaubte Kuppel wird darunter blass." } },
    drought: { tissues: crown({ share: 0.9, size: 0.95, material: "hawthorn-leaf-dry" }, { share: 0.85, size: 0.95, material: "hawthorn-leaf-dry" }, { share: 0.7, size: 0.94, material: "hawthorn-leaf-dry" }), parts: [], notes: { en: "Tough in drought: the leaves dull and the inner ones are shed early.", de: "Zäh bei Trockenheit: das Laub wird stumpf, die inneren Blätter fallen früh." } },
  },
  swatches: swatchesFor({ "hawthorn-twig": "grey", "hawthorn-leaf-young": "fresh", "hawthorn-leaf-fresh": "fresh", "hawthorn-leaf-late": "green", "hawthorn-leaf-lime": "fresh", "hawthorn-leaf-autumn": "orange", "hawthorn-leaf-yellow": "yellow", "hawthorn-leaf-snowed": "snow", "hawthorn-leaf-russet": "red", "hawthorn-leaf-brown": "brown", "hawthorn-leaf-dry": "yellow", "hawthorn-flower": "white", "hawthorn-flower-bud": "white", "hawthorn-flower-spent": "pink", "hawthorn-haw-green": "fresh", "hawthorn-haw-turning": "red", "hawthorn-haw": "red", "hawthorn-haw-old": "dark", "hawthorn-litter": "brown", "hawthorn-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
console.log("masses no wood reaches at 1:50:", unreached(plant, 50, all[50]).join(" ") || "none");

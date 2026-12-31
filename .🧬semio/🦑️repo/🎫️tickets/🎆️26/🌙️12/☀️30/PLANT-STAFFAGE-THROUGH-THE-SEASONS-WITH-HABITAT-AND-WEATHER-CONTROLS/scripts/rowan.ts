/** 🍒️ The seasons of the rowan (Sorbus aucuparia): `node rowan.ts [out.json]` writes `🗂️catalog/🌳️vegetation/rowan/🍂️season/🔣️.json`.
 *
 * Habit after the sources named in `../report-m07.md`: an open, ovoid crown of steeply ascending limbs with few, stout, grey-brown shoots; large dark violet buds felted white; pinnate leaves that stand up folded and silky from the buds; flat cream-white corymbs on the shoot ends once the leaves are full; hanging orange-red berry corymbs, partly stripped by birds; yellow, orange and deep red autumn leaflets.
 *
 * @see ./kit/🟦️.ts — the kit
 * Finished by eye (f02): the wood fills the whole ovoid, limb ends run on to a point; the leaves come as upright tufts before the lobes close; corymbs and then berry clusters sit on the face and under the rim of the crown; the crown turns red, orange and yellow in three groups of masses.
 *
 * @see ./m07/lib.ts — rooted twigs and places on the crown masses
 * @see ./f02/lib.ts — limb ends, filled crown, places on the crown skin, groups of masses
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, ends, fruit, grow, leaves, litter, look, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./kit/🟦️.ts";
import { asTwigs, covered, marks, rooted, swatchesFor } from "./m07/lib.ts";
import { filled, leaders, skinSites, turning, reaching, unreached } from "./f02/lib.ts";
import { branchPlaces, split } from "./r3/lib.ts";
import { clusters, lighted, peaks, skin as onSkin, spread, sprays } from "./r5/lib.ts";

const plant = readPlant("rowan");
const per = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;

const habit: Habit = { seed: "rowan", spacingM: 0.5, stepM: 0.18, killM: 0.4, inertia: 0.84, light: 0.24, hostRadiusM: 0.1, tipRadiusM: 0.006, maxLengthM: 2.2, reachM: 1.3, coneDeg: 62, turnDeg: 16, forkDeg: 44, slender: 19, lateralShare: 0.68, tip: "upturned", tipLift: 0.1, tipShare: 0.4, lofts: 230, minLengthM: 0.4 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.75, stepM: 0.27, killM: 0.62, tipRadiusM: 0.01, lofts: 95, minLengthM: 0.55 },
  200: { ...habit, spacingM: 1.0, stepM: 0.36, killM: 0.85, tipRadiusM: 0.02, lofts: 50, minLengthM: 0.75, reachM: 2.2 },
  500: { ...habit, spacingM: 1.5, stepM: 0.5, killM: 1.25, tipRadiusM: 0.05, lofts: 20, minLengthM: 1, hostRadiusM: 0.3, reachM: 3 },
};
const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("root");
const led = per((s) => leaders(plant, s, { seed: "rowan", minRadiusM: s === 500 ? 0.05 : 0.014, slender: 15, light: 0.45, out: 0.05, tipRadiusM: habits[s].tipRadiusM, from: limbs, wander: 0.08 }));
const coarse = asTwigs(plant.levels[200].wood.filter((w) => limbs(w) && !plant.levels[500].ids.has(w.id) && w.radii[0]! >= 0.028)).map((t) => ({ ...t, key: `coarse/${t.key}`, order: 1, radii: t.radii.map((r) => Math.max(r, 0.05)) }));
const sprung = per((s) => (s === 500 ? [...coarse, ...leaders(plant, 200, { seed: "rowan-coarse", minRadiusM: 0.5, slender: 16, light: 0.2, out: 0.2, tipRadiusM: 0.05, from: limbs })] : rooted(plant.levels[s].wood.filter(limbs), [...led[s], ...grow(filled(plant, 0.8), s, habits[s], { from: limbs })])));
const grown = per((s) => (s > 100 ? sprung[s] : [...sprung[s], ...reaching(plant, s, sprung[s], { seed: "rowan", tipRadiusM: habits[s].tipRadiusM, depth: 0.5 })]));
const forks: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "rowan", phyllotaxis: "alternate", nodes: 2, everyM: 0.28, angleDeg: 38, lengthM: 0.34, radiusM: 0.006, lift: 0.3, keep: 0.5, minLengthM: 0.7 }),
  100: ends(plant, 100, grown[100], { seed: "rowan", phyllotaxis: "alternate", nodes: 1, everyM: 0.4, angleDeg: 38, lengthM: 0.45, radiusM: 0.01, lift: 0.3, keep: 0.5, minLengthM: 0.9 }),
  200: [], 500: [],
};
const all = per((s) => [...grown[s], ...forks[s]]);
const inside = per((s) => rooted(plant.levels[s].wood.filter(limbs), all[s].filter((t) => covered(t, plant.levels[s].masses, 0.62))));
const outside = per((s) => all[s].filter((t) => !inside[s].includes(t)));
const shootEnds = per((s) => tips(plant, all[s]));
const spray = {
  leaf: { 50: { radii: [0.3, 0.22, 0.07], rim: { lobes: 21, deep: 0.34, round: false } }, 100: { radii: [0.38, 0.28, 0.09], rim: { lobes: 15, deep: 0.34, round: false } }, 200: { radii: [0.52, 0.4, 0.14], rim: { lobes: 10, deep: 0.34, round: false } }, 500: { radii: [0.7, 0.55, 0.3], rim: { lobes: 6, deep: 0.34, round: false } } },
  corymb: { 50: { radii: [0.19, 0.15, 0.06], rim: { lobes: 11, deep: 0.24, round: true } }, 100: { radii: [0.25, 0.2, 0.08], rim: { lobes: 9, deep: 0.24, round: true } }, 200: { radii: [0.36, 0.29, 0.12], rim: { lobes: 7, deep: 0.24, round: true } }, 500: { radii: [0.6, 0.5, 0.25], rim: { lobes: 6, deep: 0.24, round: true } } },
  berry: { 50: { member: [0.03, 0.03, 0.03], ringM: 0.062, count: 13, lengthM: 0.13 }, 100: { member: [0.042, 0.042, 0.042], ringM: 0.08, count: 10, lengthM: 0.16 }, 200: { member: [0.07, 0.07, 0.07], ringM: 0.12, count: 7, lengthM: 0.24 }, 500: { member: [0.16, 0.16, 0.16], ringM: 0.24, count: 5, lengthM: 0.45 } },
} as const;
const skin = per((s) => onSkin(plant, plant.levels[s].masses, "corymb", { 50: 20, 100: 18, 200: 20, 500: 36 }[s], { 50: 680, 100: 330, 200: 150, 500: 40 }[s], 0.02, 0.6));
const light = per((s) => { const { lit, dim } = lighted(onSkin(plant, plant.levels[s].masses, "sprig", { 50: 18, 100: 10, 200: 7, 500: 0 }[s], 9999)); return { lit: spread(lit, { 50: 260, 100: 130, 200: 56, 500: 0 }[s]), dim: spread(dim, { 50: 200, 100: 100, 200: 42, 500: 0 }[s]) }; });
const hung = (s: Scale, count: number) => [...skinSites(plant, plant.levels[s].masses, { seed: "berry", even: true, per: 5, sinkM: 0.055, lift: 0.05, most: Math.round(count * 0.72), hang: 0.6 }), ...skinSites(plant, plant.levels[s].masses, { seed: "low-berry", per: 3, sinkM: 0.05, lift: -0.8, most: Math.round(count * 0.28), highest: 0.5, hang: 0.9 })];
const [EARLY, MID, LATE] = turning(plant, "rowan-leaf-sun", 3, "rowan", 0.35) as [string[], string[], string[]];
const orange = { material: "rowan-berry", tone: 0.4 };
const kept = per((s) => take(shootEnds[s], s === 50 ? 110 : s === 100 ? 50 : 24, "chance", { seed: "kept", least: 0.2 }));

const bark = { material: "rowan-twig", tone: 0.5, prefix: "twig" };
const violet = { material: "rowan-bud", tone: 0.25 };
const cream = { material: "rowan-flower", tone: 0.92 };
const silky = { material: "rowan-leaf-young", tone: 0.66 };
const red = { material: "rowan-berry-late", tone: 0.3 };
const fallen = { material: "rowan-litter", tone: 0.6 };
const cold = { material: "rowan-snow", tone: 0.96 };

const leaf = outline({ kind: "pinnate", lengthM: 0.24, widthM: 0.13, leaflets: 9 });
const leafCoarse = outline({ kind: "simple", lengthM: 0.22, widthM: 0.08, pointed: 0.6, stalk: 0.2 });

const frond = outline({ kind: "pinnate", lengthM: 0.36, widthM: 0.2, leaflets: 11 });
const frondCoarse = outline({ kind: "pinnate", lengthM: 0.5, widthM: 0.3, leaflets: 7 });
const outer = per((s) => (s >= 200 ? [] : skinSites(plant, plant.levels[s].masses, { seed: "frond", even: true, per: 5, sinkM: 0.05, lift: 0.1, most: s === 50 ? 150 : 75, hang: 0.25 })));
const holding = per((s) => split(branchPlaces(plant, all[s], { seed: "hold", everyM: { 50: 0.34, 100: 0.5, 200: 0.9, 500: 1.4 }[s], most: { 50: 260, 100: 130, 200: 70, 500: 24 }[s] }), 0.5, "hold"));

const parts = [
  part("sprigs-low", { en: "Feathery sprigs in the shade", de: "Gefiederte Zweiglein im Schatten" }, "base", 3, per((s) => clusters(plant, light[s].dim, { material: "rowan-leaf-shade", tone: 0.35, prefix: "under", seed: "sprig", ...spray.leaf[s], out: 0.015, tilt: 0.5 })), { en: "1:50: ragged clusters of 50 by 40 cm whose edge shows the leaves, light ones where the crown looks to the sun, dark ones below and under the overhangs; 1:100: half as many, larger; 1:200: a few of 90 cm; 1:500: left out.", de: "1:50: unregelmässige Gruppen von 50 auf 40 cm, deren Rand die Blätter zeigt, helle, wo die Krone zur Sonne schaut, dunkle unten und unter den Überhängen; 1:100: halb so viele, grössere; 1:200: einige von 90 cm; 1:500: weggelassen." }, "leaf-sun"),
  part("sprigs", { en: "Feathery sprigs in the light", de: "Gefiederte Zweiglein im Licht" }, "base", 3, per((s) => clusters(plant, light[s].lit, { material: "rowan-leaf-light", tone: 0.6, prefix: "sprig", seed: "sprig", ...spray.leaf[s], out: 0.015, tilt: 0.5 })), { en: "1:50: ragged clusters of 50 by 40 cm whose edge shows the leaves, light ones where the crown looks to the sun, dark ones below and under the overhangs; 1:100: half as many, larger; 1:200: a few of 90 cm; 1:500: left out.", de: "1:50: unregelmässige Gruppen von 50 auf 40 cm, deren Rand die Blätter zeigt, helle, wo die Krone zur Sonne schaut, dunkle unten und unter den Überhängen; 1:100: halb so viele, grössere; 1:200: einige von 90 cm; 1:500: weggelassen." }, "leaf-sun"),
  part("fronds", { en: "Feathered leaves standing out of the crown", de: "Gefiederte Blätter, die aus der Krone ragen" }, "base", 6, {
    50: leaves(plant, 50, outer[50], { material: "rowan-leaf-light", tone: 0.6, prefix: "frond", blade: frond, count: 2, stepDeg: 180, spreadDeg: 58 }),
    100: leaves(plant, 100, outer[100], { material: "rowan-leaf-light", tone: 0.6, prefix: "frond", blade: frondCoarse, count: 2, stepDeg: 180, spreadDeg: 58 }),
  }, { en: "1:50: at 330 places on the face of the crown a pair of feathered leaves of eleven leaflets, 20 cm long in nature, drawn 36 cm so that the leaflets print; they feather the outline; 1:100: pairs with seven leaflets drawn 50 cm at 120 places; 1:200 and 1:500: the leaf tufts alone.", de: "1:50: an 330 Stellen der Kronenoberfläche ein Paar gefiederter Blätter mit elf Fiedern, in der Natur 20 cm lang, 36 cm gezeichnet, damit die Fiedern drucken; sie fiedern den Umriss; 1:100: Paare mit sieben Fiedern, 50 cm gezeichnet, an 120 Stellen; 1:200 und 1:500: allein die Laubbüschel." }, "leaf-sun"),
  ...(["last-leaves", "last-leaves-dark"] as const).map((id, k) => part(id, k === 0 ? { en: "Orange feathered leaves holding on along the shoots", de: "Orange Fiederblätter, die sich an den Trieben halten" } : { en: "Red feathered leaves holding on along the shoots", de: "Rote Fiederblätter, die sich an den Trieben halten" }, "base", 5, per((s) => { const dress = { material: k === 0 ? "rowan-leaf-autumn" : "rowan-leaf-scarlet", tone: 0.6, prefix: k === 0 ? "hold" : "dark" }; return s <= 100 ? leaves(plant, s, holding[s][k]!, { ...dress, blade: s === 50 ? frond : frondCoarse, count: s === 50 ? 3 : 2, stepDeg: 137.5, spreadDeg: 55 }) : clusters(plant, holding[s][k]!, { ...dress, ...spray.leaf[s], out: 0.02, tilt: 0.9, seed: "hold" }); }), { en: "1:50: three feathered leaves at some 260 places along the shoots, in two colours; they show when the closed crown opens and drop one by one; 1:100: two at 130 places; 1:200: 70 ragged tufts; 1:500: 24.", de: "1:50: je drei gefiederte Blätter an rund 260 Stellen entlang der Triebe, in zwei Farben; sie erscheinen, wenn sich die geschlossene Krone öffnet, und fallen einzeln; 1:100: zwei an 130 Stellen; 1:200: 70 zerzauste Büschel; 1:500: 24." }, "leaf-sun")),
  part("twigs", { en: "Shoots inside the leaf lobes", de: "Triebe im Inneren der Laublappen" }, "base", 30, {
    50: twigSolids(plant, inside[50], bark), 100: twigSolids(plant, inside[100], bark), 200: twigSolids(plant, inside[200], bark), 500: twigSolids(plant, inside[500], bark),
  }, { en: "The grown branches and shoots that lie wholly inside the leaf lobes of the plant: present all year, hidden by the leaves in summer. 1:50: down to shoots of 12 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm.", de: "Die gewachsenen Zweige und Triebe, die ganz in den Laublappen der Pflanze liegen: das ganze Jahr vorhanden, im Sommer vom Laub verdeckt. 1:50: bis zu Trieben von 12 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm." }, "branch-bark"),
  part("bare-twigs", { en: "Ascending branches and few stout shoots, seen when the crown is open", de: "Aufsteigende Zweige und wenige kräftige Triebe, sichtbar bei offener Krone" }, "base", 40, {
    50: twigSolids(plant, outside[50], { ...bark, prefix: "bare" }), 100: twigSolids(plant, outside[100], { ...bark, prefix: "bare" }), 200: twigSolids(plant, outside[200], { ...bark, prefix: "bare" }), 500: twigSolids(plant, outside[500], { ...bark, prefix: "bare" }),
  }, { en: "The wood that shows between and in front of the leaf lobes, left out while the crown is closed. 1:50: branches that rise steeply and turn up at the ends, with one or two stout side shoots of 34 cm near each end, at their true 12 mm; 1:100: the same wood wider apart at 20 mm; 1:200: the leading branches at 40 mm; 1:500: the few limbs at 100 mm that close the outline of the bare crown.", de: "Das Holz, das zwischen und vor den Laublappen sichtbar ist, bei geschlossener Krone weggelassen. 1:50: steil aufsteigende, an den Enden aufgebogene Zweige mit ein bis zwei kräftigen Seitentrieben von 34 cm nahe jedem Ende, in wahren 12 mm; 1:100: dasselbe Holz in weiterem Abstand mit 20 mm; 1:200: die führenden Zweige mit 40 mm; 1:500: die wenigen Äste mit 100 mm, die den Umriss der kahlen Krone schliessen." }, "branch-bark"),
  part("buds", { en: "Large dark violet buds, felted white", de: "Grosse dunkelviolette, weissfilzige Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(shootEnds[50], 120, "exposure"), { ...violet, prefix: "bud", lengthM: 0.016, widthM: 0.0108 }),
  }, { en: "1:50: the long conical end bud of the 120 outer shoots (10 to 15 mm by 5 mm, drawn 16 by 11 mm, the printable feature); 1:100 and coarser: below the printable feature.", de: "1:50: die lange, kegelförmige Endknospe der 120 äusseren Triebe (10 bis 15 mm auf 5 mm, gezeichnet 16 auf 11 mm, die druckbare Grösse); 1:100 und gröber: unter der druckbaren Grösse." }),
  part("leaf-tufts", { en: "Pinnate leaves standing up from the buds", de: "Fiederblätter, die aufrecht aus den Knospen stehen" }, "base", 14, {
    50: leaves(plant, 50, take(shootEnds[50], 230, "exposure"), { ...silky, prefix: "tuft", blade: leaf, count: 3, spreadDeg: 34 }),
    100: leaves(plant, 100, take(shootEnds[100], 100, "exposure"), { ...silky, prefix: "tuft", blade: leafCoarse, count: 3, spreadDeg: 36 }),
    200: blossom(plant, 200, take(shootEnds[200], 50, "exposure"), { ...silky, prefix: "tuft", form: "mass", flowerM: 0.16, lengthM: 0.26, widthM: 0.18, hang: 0 }),
  }, { en: "1:50: at 230 shoot ends four leaves drawn 12 cm (true 5 to 10 cm), standing steeply, each drawn as the narrow outline of the still folded pinnate leaf (thirteen leaflets of 0.3 mm on paper would be all ink); 1:100: three such leaves drawn 22 cm; 1:200: one upright mass of 26 cm; 1:500: the crown masses alone carry the leaves.", de: "1:50: an 230 Triebenden vier Blätter, 12 cm gezeichnet (wahr 5 bis 10 cm), steil aufgerichtet, jedes als schmaler Umriss des noch gefalteten Fiederblatts gezeichnet (dreizehn Fiedern von 0,3 mm auf dem Papier wären nur Tinte); 1:100: drei solche Blätter, 22 cm gezeichnet; 1:200: eine aufrechte Masse von 26 cm; 1:500: allein die Kronenmassen tragen das Laub." }, "leaf-sun"),
  part("corymbs", { en: "Cream flat flower heads all over the crown", de: "Cremeweisse flache Blütenstände über der ganzen Krone" }, "base", 6, per((s) => clusters(plant, skin[s], { ...cream, prefix: "corymb", seed: "corymb", ...spray.corymb[s], out: 0.06, tilt: 0.45 })), { en: "1:50: 680 groups of flat corymbs of 38 by 30 cm on the crown and over its outline, thinner at the back, the edge made of flower heads of 8 to 12 cm; 1:100: 330 of 50 cm; 1:200: 150 of 70 cm; 1:500: 40 of 1.2 m.", de: "1:50: 680 Gruppen flacher Schirmrispen von 38 auf 30 cm auf der Krone und über ihrem Umriss, hinten lichter, der Rand aus Blütenständen von 8 bis 12 cm; 1:100: 330 von 50 cm; 1:200: 150 von 70 cm; 1:500: 40 von 1,2 m." }, "leaf-sun"),
  part("berry-clusters", { en: "Hanging bunches of berries", de: "Hängende Beerenbüschel" }, "base", 9, per((s) => sprays(plant, hung(s, { 50: 300, 100: 140, 200: 70, 500: 30 }[s]), { ...orange, prefix: "cluster", seed: "cluster", ...spray.berry[s], rise: -0.9, lift: 0.35, sinkM: -0.03 })), { en: "1:50: 300 hanging bunches of 20 cm, each some thirteen berries drawn 6 cm on a spiral (true: many berries of 1 cm), on the face and most along the lower rim; 1:100: 140; 1:200: 70; 1:500: 30 of 80 cm.", de: "1:50: 300 hängende Büschel von 20 cm, jedes aus etwa dreizehn Beeren in einer Spirale, 6 cm gezeichnet (wahr: viele Beeren von 1 cm), auf der Oberfläche und am dichtesten am unteren Rand; 1:100: 140; 1:200: 70; 1:500: 30 von 80 cm." }, "leaf-sun"),
  part("late-berries", { en: "Bunches of berries left on the bare shoots", de: "An den kahlen Trieben verbliebene Beerenbüschel" }, "base", 3, per((s) => (s === 500 ? [] : sprays(plant, kept[s], { ...red, prefix: "berry", seed: "berry", ...spray.berry[s], ringM: spray.berry[s].member[0] * 1.2, rise: -0.9, lift: 0, sinkM: 0 }))), { en: "1:50: 110 bunches of 18 cm at the shoot ends; 1:100: 50; 1:200: 24; 1:500: left out.", de: "1:50: 110 Büschel von 18 cm an den Triebenden; 1:100: 50; 1:200: 24; 1:500: weggelassen." }, "leaf-sun"),
  part("litter", { en: "Fallen leaflets and leaf stalks", de: "Abgefallene Fiederblättchen und Blattstiele" }, "centre", 10, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 18, leafM: 0.06, widthM: 0.022, density: 0.6, thicknessM: 0.012 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 9, leafM: 0.08, widthM: 0.03, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 3.1, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 3.2, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered groups of leaflets of 5 by 1.6 cm; 1:100: scattered groups, the leaflets drawn 8 by 3 cm; 1:200: six patches; 1:500: one disc under the crown.", de: "1:50: verstreute Gruppen aus Fiederblättchen von 5 auf 1,6 cm; 1:100: verstreute Gruppen, die Blättchen 8 auf 3 cm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 90, {
    50: snow(plant, 50, { ...cold, prefix: "snow", on: [...plant.levels[50].wood.filter(limbs), ...grown[50]], depthM: 0.05, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...cold, prefix: "snow", on: [...plant.levels[100].wood.filter(limbs), ...grown[100]], depthM: 0.06, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...cold, prefix: "snow", on: [...plant.levels[200].wood.filter(limbs), ...grown[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...cold, prefix: "snow", on: [...plant.levels[500].wood.filter(limbs), ...grown[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on the stretches of limb and shoot from 22 mm that rise less than 50 degrees; the steep limbs hold little; 1:100: on wood from 28 mm; 1:200: from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf den Abschnitten von Ast und Trieb ab 22 mm, die flacher als 50 Grad steigen; die steilen Äste halten wenig; 1:100: auf Holz ab 28 mm; 1:200: ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

const crown = <T>(early: T, mid: T = early, late: T = mid) => ({ "early-leaves": early, "mid-leaves": mid, "late-leaves": late });
const season: Season = {
  asset: "rowan",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf lobes and tuned by eye against descriptions of Sorbus aucuparia in winter, blossom and fruit (sources in the ticket report of modeller m07).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laublappen gewachsen und nach Augenmass an Beschreibungen von Sorbus aucuparia im Winter, in Blüte und Frucht abgestimmt (Quellen im Ticketbericht von Modellierer m07)." } },
  poses: { "late-summer-calm": { en: "Calm", de: "Windstille" }, "fresh-breeze": { en: "Fresh breeze", de: "Frische Brise" }, gale: { en: "Gale", de: "Sturm" } },
  summary: { en: "An open-grown rowan of about 40 years, 10 m high: a clear silver-grey stem of 2.3 m with horizontal lenticels, a continuous leader with nine steeply ascending limbs and an ovoid, airy crown.", de: "Eine frei gewachsene Eberesche von etwa 40 Jahren, 10 m hoch: ein astfreier, silbergrauer Stamm von 2,3 m mit waagerechten Lentizellen, ein durchgehender Leittrieb mit neun steil aufsteigenden Ästen und eine eiförmige, lichte Krone." },
  materials: [
    tint("rowan-leaf-light", { en: "Outer sprigs in the light", de: "Äussere Zweiglein im Licht" }, "#6a9a52"),
    tint("rowan-twig", { en: "Grey-brown shoots", de: "Graubraune Triebe" }, "#84786c", { emissivity: 0.95 }),
    tint("rowan-bud", { en: "Dark violet bud scales with white felt", de: "Dunkelviolette Knospenschuppen mit weissem Filz" }, "#4e3a4a"),
    tint("rowan-leaf-young", { en: "Grey-green silky unfolding leaves", de: "Graugrüne, seidig behaarte, sich entfaltende Blätter" }, "#a3ae84"),
    tint("rowan-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrüne junge Blätter" }, "#7da04b"),
    tint("rowan-leaf-late", { en: "Dull late-summer leaves", de: "Stumpfe Spätsommerblätter" }, "#577540"),
    tint("rowan-leaf-lime", { en: "Leaflets turning, yellow-green", de: "Sich verfärbende Fiedern, gelbgrün" }, "#a8b24a"),
    tint("rowan-leaf-scarlet", { en: "Scarlet autumn leaflets", de: "Scharlachrote Herbstfiedern" }, "#cb5630"),
    tint("rowan-leaf-crimson", { en: "Dark crimson last leaflets", de: "Dunkel karminrote letzte Fiedern" }, "#8c3a30"),
    tint("rowan-leaf-autumn", { en: "Orange autumn leaflets", de: "Orange Herbstfiedern" }, "#d38a36"),
    tint("rowan-leaf-yellow", { en: "Yellow autumn leaflets", de: "Gelbe Herbstfiedern" }, "#d6b548"),
    tint("rowan-leaf-snowed", { en: "Foliage under snow", de: "Laub unter Schnee" }, "#dde5e0"),
    tint("rowan-leaf-red", { en: "Deep red autumn leaflets", de: "Tiefrote Herbstfiedern" }, "#a8402e"),
    tint("rowan-leaf-brown", { en: "Brown last leaflets", de: "Braune letzte Fiedern" }, "#8a5a38"),
    tint("rowan-leaf-dry", { en: "Leaflets browning from the edge in drought", de: "Bei Trockenheit vom Rand her bräunende Fiedern" }, "#93885a"),
    tint("rowan-flower-bud", { en: "Greenish-white flower buds", de: "Grünlichweisse Blütenknospen" }, "#cfd6ae"),
    tint("rowan-flower", { en: "Cream-white flowers", de: "Cremeweisse Blüten" }, "#eee5c2"),
    tint("rowan-flower-spent", { en: "Browning spent flowers", de: "Bräunende, verblühte Blüten" }, "#c2ab84"),
    tint("rowan-berry-turning", { en: "Berries turning orange", de: "Sich orange färbende Beeren" }, "#de8f30"),
    tint("rowan-berry-green", { en: "Green to yellow unripe berries", de: "Grüne bis gelbe unreife Beeren" }, "#a3a84c"),
    tint("rowan-berry-late", { en: "Dark red berries after frost", de: "Dunkelrote Beeren nach Frost" }, "#a83a26"),
    tint("rowan-litter", { en: "Fallen leaflets, yellow to red-brown", de: "Abgefallene Fiedern, gelb bis rotbraun" }, "#a8683a"),
    tint("rowan-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "rowan-bark": "#9a9a94", "rowan-bark-young": "#8f8a80", "rowan-wood": "#d2b48c", "rowan-leaf-sun": "#4a7438", "rowan-leaf-shade": "#3b5f30", "rowan-berry": "#d5532a" },
  tissues: [
    { id: "early-leaves", title: { en: "Leaf lobes that turn first, outside and on top", de: "Laublappen, die zuerst färben, aussen und oben" }, materials: ["rowan-leaf-sun"], ids: EARLY, pivot: "centre" },
    { id: "mid-leaves", title: { en: "Leaf lobes that turn next", de: "Laublappen, die danach färben" }, materials: ["rowan-leaf-sun"], ids: MID, regions: ["leaf-sun"], strokes: marks(plant, /^(leaf|arc)-/u), pivot: "centre" },
    { id: "late-leaves", title: { en: "Leaf lobes low and inside, last to turn", de: "Laublappen unten und innen, zuletzt gefärbt" }, materials: ["rowan-leaf-sun"], ids: LATE, pivot: "centre" },
    { id: "berries", title: { en: "Berry corymbs", de: "Fruchtstände" }, materials: ["rowan-berry"], regions: ["fruit"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { ...crown(look(0)), berries: look(0) }, { twigs: look(1), "bare-twigs": look(1), buds: look(1), "late-berries": look([0.6, 0.25, 0], 1, "rowan-berry-late"), litter: look([0.6, 0.2, 0]) }, { en: "Bare: an open crown of ascending limbs with few stout shoots and large dark violet buds; the last berry clusters go.", de: "Kahl: eine offene Krone aus aufsteigenden Ästen mit wenigen kräftigen Trieben und grossen dunkelvioletten Knospen; die letzten Fruchtstände verschwinden." }),
    stage(plant, "leaf-out", { ...crown(look([0, 0, 0, 0, 0, 0.12, 0.3, 0.5, 0.7], [0.7, 0.7, 0.7, 0.7, 0.7, 0.75, 0.82, 0.88, 0.94], ["rowan-leaf-young", "rowan-leaf-fresh"])), berries: look(0) }, { twigs: look(1), "bare-twigs": look(1), buds: look([1, 0.3, 0], [1, 1.3]), "leaf-tufts": look([0.15, 0.6, 1, 1, 1], 1, ["rowan-leaf-young", "rowan-leaf-fresh"]) }, { en: "Folded, silky grey-green pinnate leaves stand upright from the buds and spread; only at the end the first lobes close.", de: "Gefaltete, seidig graugrüne Fiederblätter stehen aufrecht aus den Knospen und breiten sich aus; erst am Ende schliessen sich die ersten Lappen." }),
    stage(plant, "flowering", { ...crown(look([0.7, 1, 1, 1, 1, 1, 1, 1, 1], [0.94, 1, 1, 1, 1, 1, 1, 1, 1], ["rowan-leaf-fresh", "rowan-leaf-sun"])), berries: look(0) }, { "sprigs-low": look([0, 0, 0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5], 1, "rowan-leaf-shade"), fronds: look([0, 0, 0, 0.6, 1, 1, 1, 1, 1], 1, ["rowan-leaf-fresh", "rowan-leaf-light"]), twigs: look(1), "bare-twigs": look([1, 1, 0, 0, 0, 0, 0, 0, 0]), "leaf-tufts": look([1, 1, 0, 0, 0, 0, 0, 0, 0]), corymbs: look([0, 0, 0, 0.6, 1, 1, 1, 1, 1], [0.6, 0.6, 0.6, 0.8, 1, 1, 1, 1, 1], ["rowan-flower-bud", "rowan-flower-bud", "rowan-flower-bud", "rowan-flower", "rowan-flower", "rowan-flower", "rowan-flower"]) }, { en: "The crown closes and flat cream-white corymbs open on the shoot ends among the full leaves.", de: "Die Krone schliesst sich, und flache, cremeweisse Schirmrispen öffnen sich an den Triebenden zwischen dem vollen Laub." }),
    stage(plant, "full-leaf", { ...crown(look(1)), berries: look([0, 0, 0.5, 1, 1], [0.45, 0.45, 0.55, 0.7, 0.85], "rowan-berry-green") }, { fronds: look(1), sprigs: look([0, 0.6, 1, 1, 1]), "sprigs-low": look([0.5, 0.8, 1, 1, 1]), twigs: look(1), corymbs: look([1, 0.5, 0.1, 0, 0], [1, 0.85, 0.7, 0.7, 0.7], ["rowan-flower", "rowan-flower-spent"]), "berry-clusters": look([0, 0, 0.5, 1, 1], [0.45, 0.45, 0.55, 0.7, 0.85], ["rowan-berry-green", "rowan-berry-turning"]) }, { en: "Airy dark green crown; the corymbs brown and set green berries that yellow.", de: "Lichte, dunkelgrüne Krone; die Schirmrispen bräunen und setzen grüne Beeren an, die gelb werden." }),
    stage(plant, "fruit-ripe", { ...crown(look(1)), berries: look(1, [0.85, 1], ["rowan-berry-green", "rowan-berry"]) }, { fronds: look(1), sprigs: look(1), "sprigs-low": look(1), twigs: look(1), "berry-clusters": look(1, [0.85, 1.1], ["rowan-berry-turning", "rowan-berry"]) }, { en: "Heavy, drooping corymbs of orange-red berries all over the crown and under its rim, among green leaves.", de: "Schwere, hängende Fruchtstände orangeroter Beeren über die ganze Krone und unter ihrem Rand, im grünen Laub." }),
    stage(plant, "autumn-colour", { ...crown(look(1, 1, ["rowan-leaf-sun", "rowan-leaf-lime", "rowan-leaf-yellow", "rowan-leaf-autumn", "rowan-leaf-scarlet"]), look(1, 1, ["rowan-leaf-sun", "rowan-leaf-lime", "rowan-leaf-lime", "rowan-leaf-yellow", "rowan-leaf-autumn"]), look(1, 1, ["rowan-leaf-sun", "rowan-leaf-sun", "rowan-leaf-lime", "rowan-leaf-lime", "rowan-leaf-yellow"])), berries: look([1, 0.75, 0.5], 1, ["rowan-berry", "rowan-berry-late"]) }, { fronds: look(1, 1, ["rowan-leaf-light", "rowan-leaf-lime", "rowan-leaf-yellow", "rowan-leaf-autumn", "rowan-leaf-scarlet"]), sprigs: look(1, 1, ["rowan-leaf-light", "rowan-leaf-yellow", "rowan-leaf-scarlet", "rowan-leaf-red"]), "sprigs-low": look(1, 1, ["rowan-leaf-shade", "rowan-leaf-late", "rowan-leaf-lime", "rowan-leaf-autumn"]), twigs: look(1), "berry-clusters": look([1, 0.8, 0.6, 0.5, 0.45], 1.1, ["rowan-berry", "rowan-berry-late"]), litter: look([0, 0.1, 0.3]) }, { en: "Leaflets turn deep red outside and on top, orange below, yellow low and inside; birds strip half the berry clusters.", de: "Die Fiedern werden aussen und oben tiefrot, darunter orange, unten und innen gelb; Vögel plündern die Hälfte der Fruchtstände." }),
    stage(plant, "leaf-fall", { ...crown(look([1, 0.6, 0.15, 0, 0, 0, 0, 0, 0], [1, 0.9], ["rowan-leaf-red", "rowan-leaf-crimson", "rowan-leaf-brown"]), look([1, 0.75, 0.3, 0.05, 0, 0, 0, 0, 0], [1, 0.9], ["rowan-leaf-autumn", "rowan-leaf-scarlet", "rowan-leaf-red"]), look([1, 0.9, 0.5, 0.12, 0, 0, 0, 0, 0], [1, 0.9], ["rowan-leaf-yellow", "rowan-leaf-autumn"])), berries: look([0.5, 0, 0, 0, 0, 0, 0, 0, 0], 1, "rowan-berry-late") }, { fronds: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "rowan-leaf-scarlet"), sprigs: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "rowan-leaf-red"), "sprigs-low": look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "rowan-leaf-autumn"), twigs: look(1), "bare-twigs": look([0, 1, 1, 1, 1, 1, 1, 1, 1]), buds: look([0, 0, 0.3, 0.5, 0.7, 0.8, 0.9, 1, 1]), "berry-clusters": look([0.45, 0, 0, 0, 0, 0, 0, 0, 0], 1.1, "rowan-berry-late"), "late-berries": look([0, 0.6, 1, 1, 1, 0.9, 0.8, 0.7, 0.6], 1, "rowan-berry-late"), "last-leaves": look([0, 0.5, 1, 1, 0.8, 0.55, 0.35, 0.2, 0], 1, ["rowan-leaf-yellow", "rowan-leaf-autumn"]), "last-leaves-dark": look([0, 0.5, 1, 1, 0.75, 0.5, 0.3, 0.15, 0], 1, ["rowan-leaf-scarlet", "rowan-leaf-red"]), litter: look([0.3, 0.8, 1]) }, { en: "Leaflets and leaf stalks drop, from the top down; bare grey limbs with a few remaining red berry clusters.", de: "Fiedern und Blattstiele fallen, von oben nach unten; kahle graue Äste mit einzelnen verbliebenen roten Fruchtständen." }),
  ],
  weather: {
    snow: { tissues: { ...crown({ share: 1, size: 1, material: "rowan-leaf-snowed" }), berries: { share: 1, size: 1 } }, parts: ["snow"], looks: { "sprigs": { share: 1, size: 1, material: "rowan-leaf-snowed" }, "sprigs-low": { share: 1, size: 1, material: "rowan-leaf-snowed" }, "fronds": { share: 1, size: 1, material: "rowan-leaf-snowed" } }, notes: { en: "Snow ridges on the flatter stretches of limb and shoot; an early snow pales the leaves and bends the crown.", de: "Schneegrate auf den flacheren Abschnitten von Ast und Trieb; früher Schnee lässt das Laub erblassen und biegt die Krone." } },
    drought: { tissues: { ...crown({ share: 0.75, size: 0.92, material: "rowan-leaf-dry" }, { share: 0.8, size: 0.93, material: "rowan-leaf-dry" }, { share: 0.6, size: 0.92, material: "rowan-leaf-dry" }), berries: { share: 0.7, size: 0.85 } }, parts: [], looks: { "sprigs": { share: 0.8, size: 0.95, material: "rowan-leaf-dry" }, "sprigs-low": { share: 0.8, size: 0.95, material: "rowan-leaf-dry" }, "fronds": { share: 0.8, size: 0.95, material: "rowan-leaf-dry" } }, notes: { en: "Suffers in heat and drought: leaflets brown from the edge and are shed early, berries stay small.", de: "Leidet unter Hitze und Trockenheit: die Fiedern bräunen vom Rand her und fallen früh, die Beeren bleiben klein." } },
  },
  swatches: swatchesFor({ "rowan-leaf-light": "green", "rowan-twig": "grey", "rowan-bud": "dark", "rowan-leaf-young": "fresh", "rowan-leaf-fresh": "fresh", "rowan-leaf-late": "green", "rowan-leaf-lime": "fresh", "rowan-leaf-scarlet": "red", "rowan-leaf-crimson": "red", "rowan-leaf-autumn": "orange", "rowan-leaf-yellow": "yellow", "rowan-leaf-snowed": "snow", "rowan-leaf-red": "red", "rowan-leaf-brown": "brown", "rowan-leaf-dry": "yellow", "rowan-flower-bud": "white", "rowan-flower": "white", "rowan-flower-spent": "yellow", "rowan-berry-green": "yellow", "rowan-berry-turning": "orange", "rowan-berry-late": "red", "rowan-litter": "orange", "rowan-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
console.log("masses no wood reaches at 1:50:", unreached(plant, 50, all[50]).join(" ") || "none");
console.log("peak", peaks(plant, season));

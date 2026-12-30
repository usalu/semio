/** 💜️ The seasons of the common lilac (Syringa vulgaris): `node common-lilac.ts [out.json]` writes `🗂️catalog/🌳️vegetation/common-lilac/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m08.md`: stiff upright grey stems, stout opposite shoots that fork in a narrow V because the end bud is missing, a pair of plump green-brown buds at every shoot end, dry capsule panicles left standing, whips of suckers at the foot.
 * The authored panicles stay the blossom (so that frost can brown them); a shoot is grown to the foot of every one of them.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — shoots to the authored blossom
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { axisSolid, blob, blossom, buds, census, culms, ends, exposure, fruit, grow, leaves, litter, look, mul, add, nodes, part, unit, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig, UP } from "../kit/🟦️.ts";
import { faceSites } from "../q3-b/asset.ts";
import { blade, bloomsOf, endSite, organs, pairedTips, rooted, slender, spurs, swatchTable, woodTwigs } from "./lib.ts";

const plant = readPlant("common-lilac");

const habit: Habit = { seed: "lilac", spacingM: 0.29, stepM: 0.12, killM: 0.24, inertia: 0.78, light: 0.4, hostRadiusM: 0.06, tipRadiusM: 0.005, maxLengthM: 1.6, reachM: 1.0, coneDeg: 80, slender: 20, lateralShare: 0.6, tip: "straight", lofts: 170, minLengthM: 0.22, reach: 0.74 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.4, stepM: 0.18, killM: 0.34, tipRadiusM: 0.01, lofts: 90, minLengthM: 0.35, reachM: 1.3 },
  200: { ...habit, spacingM: 0.38, stepM: 0.22, killM: 0.32, tipRadiusM: 0.02, lofts: 40, minLengthM: 0.5, reachM: 1.8, maxLengthM: 2.4 },
  500: { ...habit, spacingM: 0.62, stepM: 0.36, killM: 0.55, tipRadiusM: 0.05, lofts: 16, minLengthM: 0.8, reachM: 4, maxLengthM: 4.5, hostRadiusM: 0.4, slender: 12 },
};
const masses = (m: { readonly id: string }): boolean => !m.id.includes("suckers");
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant.levels[s].wood, grow(plant, s, habits[s], { masses }))])) as unknown as Record<Scale, Twig[]>;
const blooms = Object.fromEntries(SCALES.map((s) => [s, bloomsOf(plant, s, "lilac-flower")])) as unknown as Record<Scale, ReturnType<typeof bloomsOf>>;
const spurred = Object.fromEntries(SCALES.map((s) => [s, spurs(plant, [...plant.levels[s].wood, ...grown[s]], blooms[s].map((b) => ({ key: b.id, p: b.foot, axis: b.axis })), { seed: "spur", back: 0.45, turn: 0.75, chain: true, maxM: 0.8, hostRadiusM: 0.06, baseRadiusM: s === 50 ? 0.009 : s === 100 ? 0.014 : 0.026, tipRadiusM: habits[s].tipRadiusM, slender: 24 }).twigs.filter((t) => t.lengthM >= 0.12 * (s / 50) && t.lengthM <= 0.5 * (s / 50))])) as unknown as Record<Scale, Twig[]>;
const forked = { 50: ends(plant, 50, grown[50], { seed: "lilac", phyllotaxis: "opposite", nodes: 1, everyM: 0.1, angleDeg: 24, lengthM: 0.19, radiusM: 0.005, lift: 0.12, keep: 0.7 }), 100: ends(plant, 100, grown[100], { seed: "lilac", phyllotaxis: "opposite", nodes: 1, everyM: 0.14, angleDeg: 24, lengthM: 0.26, radiusM: 0.01, lift: 0.12, keep: 0.55 }), 200: [], 500: [] } as Record<Scale, Twig[]>;
const stems500 = woodTwigs(plant.levels[200].wood.filter((w) => w.id.startsWith("s")));
const leaders500 = spurs(plant, plant.levels[200].wood, plant.levels[500].masses.filter(masses).map((m) => ({ key: m.id, p: add(m.centre, [0, m.radii[1] * 0.98, 0]), axis: [0, 1, 0] as const })), { seed: "leader", back: 0.4, turn: 0.4, maxM: 4, hostRadiusM: 0.06, baseRadiusM: 0.018, tipRadiusM: 0.008, slender: 30 }).twigs;
const twigs = { ...Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...spurred[s], ...forked[s]]])), 500: [...stems500, ...leaders500] } as unknown as Record<Scale, Twig[]>;
const bloomSites = (s: Scale): Site[] => take(tips(plant, grown[s]), { 50: 40, 100: 18, 200: 8, 500: 0 }[s], "chance", { least: 0.4, seed: "panicle" });
const freeTips = (s: Scale): Site[] => tips(plant, forked[s].length > 0 ? forked[s] : grown[s]);
const sunk = (sites: readonly Site[], byM: number): Site[] => sites.map((site) => ({ ...site, p: add(site.p, mul(site.axis, -byM)) }));
const sideNodes = (s: Scale, everyM: number, lastM: number): Site[] => nodes(plant, [...grown[s], ...forked[s]], { everyM, phyllotaxis: "opposite", angleDeg: 55, lastM, to: 0.9 });
const tuftSites = (s: Scale, ends: number, sides: number, everyM: number): Site[] => sunk([...take(freeTips(s), ends, "exposure"), ...take(sideNodes(s, everyM, 0.5), sides, "chance", { least: 0.3, seed: "tuft" })], s === 50 ? 0.022 : 0.028);
const showSites = (s: Scale, count: number): Site[] => pairedTips(take(freeTips(s), count, "chance", { least: 0.45, seed: "show" }), 15);
const cones = (s: Scale, sites: readonly Site[], lengthM: number, widthM: number) => sites.map((site, i) => axisSolid(plant, site.bone, [add(site.p, mul(site.axis, -widthM * 0.3)), add(site.p, mul(unit(add(site.out, mul(UP, 0.35))), lengthM))], [widthM / 2, widthM * 0.12], { ...mauve, prefix: "flower" }, i + 1));
const faces = (s: Scale, seed: string, per: number, lift: number, most: number): Site[] => faceSites(plant, s, "lilac-leaf-sun", { seed, per, lift, most, sink: 0.2, only: (id) => !id.includes("suckers") && !id.includes("core") });
const faceCones = (s: Scale, sites: readonly Site[], lengthM: number, widthM: number) => sites.map((site, i) => { const up = unit(add(mul(site.out, 0.45), mul(UP, 0.8))); return axisSolid(plant, site.bone, [site.p, add(site.p, mul(up, lengthM * 0.5)), add(site.p, mul(up, lengthM * 1.25))], [widthM * 0.42, widthM / 2, widthM * 0.1], { ...mauve, prefix: "cone" }, i + 1); });
const clumps = (s: Scale, sites: readonly Site[], radiusM: number) => sites.map((site, i) => blob(plant, site.bone, add(site.p, mul(site.out, radiusM * 0.6)), site.out, UP, [radiusM, radiusM * 0.7, radiusM], { ...young, prefix: "clump" }, i + 1));

const wood = { material: "lilac-twig", tone: 0.5, prefix: "twig" };
const whip = { material: "lilac-sucker", tone: 0.5, prefix: "sucker" };
const bud = { material: "lilac-bud", tone: 0.5 };
const knob = { material: "lilac-flower-bud", tone: 0.5 };
const mauve = { material: "lilac-flower", tone: 0.85 };
const young = { material: "lilac-leaf-young", tone: 0.7 };
const dry = { material: "lilac-capsule", tone: 0.45 };
const fallen = { material: "lilac-litter", tone: 0.55 };
const white = { material: "lilac-snow", tone: 0.96 };

const leaf = blade({ lengthM: 0.1, widthM: 0.074, widest: 0.3, stalk: 0.2, notch: 0.5 });
const leafCoarse = blade({ lengthM: 0.16, widthM: 0.12, widest: 0.3, stalk: 0.18, notch: 0.5 });

const capsules = (s: Scale, sites: readonly Site[], floretM: number, lengthM: number, widthM: number): ReturnType<typeof blossom> => {
  const rings = blossom(plant, s, sites, { ...dry, prefix: "capsule", form: "panicle", tiers: 2, flowerM: floretM, count: 4, lengthM, widthM, hang: 0 });
  const stalks = sites.map((site, i) => axisSolid(plant, site.bone, [site.p, add(site.p, mul(site.out, lengthM * 0.95))], [Math.max(site.r * 0.8, floretM * 0.4), floretM * 0.4], { ...dry, prefix: "rachis" }, i + 1));
  return [...organs("panicle", 3, rings), ...organs("panicle", 1, stalks)];
};
const suckers = (s: Scale, count: number, thicknessM: number) => culms(plant, s, { ...whip, bone: plant.asset.rig.root, centre: [0, 0.02, 0], radiusM: 0.3, count, heightM: 0.8, thicknessM, leanDeg: 20, broken: 0 });

const parts = [
  part("twigs", { en: "Stiff opposite shoots, forking in a narrow V", de: "Steife gegenständige Triebe, eng v-förmig gegabelt" }, "base", 9, {
    50: twigSolids(plant, twigs[50], wood),
    100: twigSolids(plant, twigs[100], wood),
    200: twigSolids(plant, twigs[200], wood),
    500: slender(twigSolids(plant, twigs[500], wood)),
  }, { en: "1:50: upright branches of 10 mm at the ends through every leaf lobe, one shoot to the foot of each of the 33 panicles and a V of two end shoots; 1:100: the same at 20 mm, wider apart, to 15 panicles; 1:200: leaders at 40 mm and shoots to 8 panicles; 1:500: the seven stems, which the plant leaves out at this scale, and one leader into each crown mass at their true 2 to 8 cm, as slender outlines.", de: "1:50: aufrechte Zweige mit 10 mm an den Enden durch jeden Laubballen, je ein Trieb zum Fuß der 33 Rispen und ein V aus zwei Endtrieben; 1:100: dasselbe mit 20 mm in weiterem Abstand, zu 15 Rispen; 1:200: Leittriebe mit 40 mm und Triebe zu 8 Rispen; 1:500: die sieben Stämme, die die Pflanze in diesem Maßstab auslässt, und je ein Leittrieb in jede Kronenmasse in wahren 2 bis 8 cm, als schlanke Umrisse." }, "stem-bark"),
  part("suckers", { en: "Whips of suckers at the foot", de: "Ausläuferruten am Fuß" }, "base", 1.5, {
    50: suckers(50, 14, 0.012),
    100: suckers(100, 8, 0.02),
    200: suckers(200, 4, 0.04),
  }, { en: "1:50: 14 unbranched whips of 12 mm, 55 to 80 cm high, leaning out of the root collar; 1:100: 8 whips at 20 mm; 1:200: 4 at 40 mm; 1:500: below the printable feature.", de: "1:50: 14 unverzweigte Ruten von 12 mm, 55 bis 80 cm hoch, aus dem Wurzelhals nach außen geneigt; 1:100: 8 Ruten mit 20 mm; 1:200: 4 mit 40 mm; 1:500: unter der druckbaren Größe." }, "stem-bark"),
  part("buds", { en: "Paired plump end buds", de: "Paarige, pralle Endknospen" }, "base", 0.2, {
    50: buds(plant, 50, pairedTips(take(freeTips(50), 80, "exposure"), 26), { ...bud, prefix: "bud", lengthM: 0.015, widthM: 0.0108 }),
    100: buds(plant, 100, take(freeTips(100), 60, "exposure"), { ...bud, prefix: "bud", lengthM: 0.028, widthM: 0.0212 }),
  }, { en: "1:50: two ovoid buds of 12 mm (drawn 15 by 11 mm) side by side at 80 shoot ends; 1:100: each pair one mark of 28 by 21 mm on the shoot end; 1:200 and 1:500: below the printable feature.", de: "1:50: zwei eiförmige Knospen von 12 mm (gezeichnet 15 auf 11 mm) nebeneinander an 80 Triebenden; 1:100: jedes Paar ein Zeichen von 28 auf 21 mm auf dem Triebende; 1:200 und 1:500: unter der druckbaren Größe." }),
  part("panicle-buds", { en: "Dense green-purple young panicles", de: "Dichte, grünpurpurne junge Rispen" }, "base", 0.8, {
    50: fruit(plant, 50, bloomSites(50), { ...knob, prefix: "knob", form: "cone", sizeM: 0.085, widthM: 0.04, hang: 0, ridges: 3 }),
    100: fruit(plant, 100, bloomSites(100), { ...knob, prefix: "knob", form: "cone", sizeM: 0.1, widthM: 0.05, hang: 0, ridges: 0 }),
    200: fruit(plant, 200, bloomSites(200), { ...knob, prefix: "knob", form: "cone", sizeM: 0.14, widthM: 0.07, hang: 0, ridges: 0 }),
  }, { en: "1:50: a knobbly cone of 85 by 40 mm on the foot of every panicle; 1:100: 10 by 5 cm, smooth; 1:200: 14 by 7 cm on the 8 panicle shoots; 1:500: carried by the flowers part.", de: "1:50: ein höckeriger Kegel von 85 auf 40 mm auf dem Fuß jeder Rispe; 1:100: 10 auf 5 cm, glatt; 1:200: 14 auf 7 cm an den 8 Rispentrieben; 1:500: vom Teil Blüten getragen." }, "flowers"),
  part("flowers", { en: "Paired panicles at the outer shoot ends", de: "Rispenpaare an den äußeren Triebenden" }, "base", 6, {
    50: cones(50, showSites(50, 44), 0.17, 0.085),
    100: cones(100, showSites(100, 26), 0.2, 0.1),
    200: cones(200, take(freeTips(200), 22, "chance", { least: 0.4, seed: "show" }), 0.26, 0.14),
    500: blossom(plant, 500, tips(plant, leaders500), { ...mauve, prefix: "flower", form: "mass", flowerM: 0.12, lengthM: 0.24, widthM: 0.13, hang: 0 }),
  }, { en: "The plant carries 33 panicles, most of them inside its leaf lobes; a lilac in flower is covered. 1:50: a pair of upright cones of 17 by 8.5 cm on 44 shoot ends of the outer half of the shrub, as the species carries them, from the pair of end buds; 1:100: pairs of 20 by 10 cm on 26 ends; 1:200: one cone of 26 by 14 cm on 22 ends; 1:500, where the plant has none: one upright mass of 24 by 13 cm on each leader.", de: "Die Pflanze trägt 33 Rispen, die meisten in ihren Laubballen; ein blühender Flieder ist übersät. 1:50: je ein Paar aufrechter Kegel von 17 auf 8,5 cm an 44 Triebenden der äußeren Strauchhälfte, wie die Art sie trägt, aus dem Endknospenpaar; 1:100: Paare von 20 auf 10 cm an 26 Enden; 1:200: je ein Kegel von 26 auf 14 cm an 22 Enden; 1:500, wo die Pflanze keine hat: je eine aufrechte Masse von 24 auf 13 cm auf jedem Leittrieb." }, "flowers"),
  part("face-flowers", { en: "Panicles standing on the outer faces of the leaf lobes", de: "Rispen, die auf den Außenseiten der Laubballen stehen" }, "base", 8, {
    50: faceCones(50, faces(50, "cone", 5, 0.55, 80), 0.19, 0.09),
    100: faceCones(100, faces(100, "cone", 4, 0.55, 44), 0.22, 0.11),
    200: faceCones(200, faces(200, "cone", 3, 0.55, 24), 0.28, 0.15),
  }, { en: "A lilac in flower is covered with upright cones. 1:50: 80 panicles of 19 by 9 cm standing on the upper and outer faces of the leaf lobes, leaning a little outwards; 1:100: 44 of 22 by 11 cm; 1:200: 24 of 28 by 15 cm; 1:500: the masses on the leaders.", de: "Ein blühender Flieder ist mit aufrechten Kegeln bedeckt. 1:50: 80 Rispen von 19 auf 9 cm, die auf den oberen und äußeren Seiten der Laubballen stehen, leicht nach außen geneigt; 1:100: 44 von 22 auf 11 cm; 1:200: 24 von 28 auf 15 cm; 1:500: die Massen auf den Leittrieben." }, "flowers"),
  part("face-leaves", { en: "Heart-shaped leaves standing out of the leaf lobes", de: "Herzförmige Blätter, die aus den Laubballen ragen" }, "base", 4, {
    50: leaves(plant, 50, faces(50, "face", 9, 0.2, 200), { material: "lilac-leaf-sun", tone: 0.6, prefix: "face", blade: leaf, count: 2, stepDeg: 180, spreadDeg: 52 }),
    100: leaves(plant, 100, faces(100, "face", 6, 0.2, 110), { material: "lilac-leaf-sun", tone: 0.6, prefix: "face", blade: leafCoarse, count: 2, stepDeg: 180, spreadDeg: 52 }),
  }, { en: "1:50: at 200 places on the faces of the leaf lobes a pair of heart-shaped leaves of 10 by 7.4 cm standing out, so that the outline of the shrub is leaves; 1:100: pairs drawn 16 by 12 cm at 110 places; 1:200 and 1:500: the lobes alone.", de: "1:50: an 200 Stellen auf den Seiten der Laubballen ein Paar herzförmiger Blätter von 10 auf 7,4 cm, das herausragt, sodass der Umriss des Strauchs aus Blättern besteht; 1:100: Paare, 16 auf 12 cm gezeichnet, an 110 Stellen; 1:200 und 1:500: allein die Ballen." }, "leaf-sun"),
  part("leaf-tufts", { en: "Heart-shaped leaves in pairs at the shoot ends and nodes", de: "Herzförmige Blätter paarweise an Triebenden und Knoten" }, "base", 5, {
    50: leaves(plant, 50, tuftSites(50, 95, 120, 0.13), { ...young, prefix: "tuft", blade: leaf, count: 4, stepDeg: 90, spreadDeg: 58 }),
    100: leaves(plant, 100, tuftSites(100, 70, 50, 0.2), { ...young, prefix: "tuft", blade: leafCoarse, count: 2, stepDeg: 180, spreadDeg: 58 }),
  }, { en: "1:50: two opposite pairs of heart-shaped leaves of 10 by 7.4 cm at 128 shoot ends and at 120 nodes of the outer half metre of the shoots; 1:100: one pair drawn 16 by 12 cm at 85 ends and 50 nodes; 1:200 and 1:500: the leaf clumps part.", de: "1:50: zwei gegenständige Paare herzförmiger Blätter von 10 auf 7,4 cm an 128 Triebenden und an 120 Knoten des äußeren halben Meters der Triebe; 1:100: ein Paar, 16 auf 12 cm gezeichnet, an 85 Enden und 50 Knoten; 1:200 und 1:500: der Teil Laubbüschel." }, "leaf-sun"),
  part("leaf-clumps", { en: "Clumps of young leaves at the shoot ends", de: "Büschel jungen Laubs an den Triebenden" }, "base", 2, {
    200: clumps(200, take(tips(plant, twigs[200]), 44, "exposure"), 0.11),
    500: clumps(500, tips(plant, leaders500), 0.22),
  }, { en: "Only while the shrub leafs out and its leaf lobes are still away, so that it is not bare at the coarse scales: 1:200: one clump of 22 cm at 44 shoot ends; 1:500: one clump of 44 cm on each leader; 1:50 and 1:100: empty, the leaf tufts are drawn leaf by leaf.", de: "Nur solange der Strauch austreibt und seine Laubballen noch fehlen, damit er in den groben Maßstäben nicht kahl ist: 1:200: je ein Büschel von 22 cm an 44 Triebenden; 1:500: je ein Büschel von 44 cm auf jedem Leittrieb; 1:50 und 1:100: leer, die Blattbüschel sind Blatt für Blatt gezeichnet." }, "leaf-sun"),
  part("capsules", { en: "Thin panicles of beaked capsules", de: "Dünne Rispen geschnäbelter Kapseln" }, "base", 0.6, {
    50: capsules(50, bloomSites(50), 0.014, 0.15, 0.05),
    100: capsules(100, bloomSites(100), 0.022, 0.18, 0.08),
    200: blossom(plant, 200, bloomSites(200), { ...dry, prefix: "capsule", form: "mass", flowerM: 0.05, lengthM: 0.16, widthM: 0.05, hang: 0 }),
  }, { en: "1:50: on every panicle shoot a rachis of 15 cm with two rings of four capsules of 14 mm and one at the end, a narrow head 5 cm wide; 1:100: the same with capsules drawn 22 mm; 1:200: one narrow mass of 16 by 5 cm; 1:500: below the printable feature.", de: "1:50: an jedem Rispentrieb eine Spindel von 15 cm mit zwei Ringen aus vier Kapseln von 14 mm und einer am Ende, ein schmaler Stand von 5 cm Breite; 1:100: dasselbe mit 22 mm groß gezeichneten Kapseln; 1:200: eine schmale Masse von 16 auf 5 cm; 1:500: unter der druckbaren Größe." }, "flowers"),
  part("litter", { en: "Fallen leaves under the shrub", de: "Falllaub unter dem Strauch" }, "centre", 4, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 2.2, rings: 24, leafM: 0.1, widthM: 0.07, density: 0.22 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 2.2, rings: 13, leafM: 0.13, widthM: 0.09, density: 0.22 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 1.1, rings: 8, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 1.3, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered arcs of leaves of 10 by 7 cm; 1:100: arcs drawn 13 by 9 cm; 1:200: eight patches; 1:500: one disc under the shrub.", de: "1:50: verstreute Bögen aus Blättern von 10 auf 7 cm; 1:100: Bögen, 13 auf 9 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter dem Strauch." }),
  part("snow", { en: "Snow on the upper side of stems and shoots", de: "Schnee auf der Oberseite von Stämmen und Trieben" }, "centre", 18, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50], ...spurred[50]], depthM: 0.04, minRadiusM: 0.005, maxSlopeDeg: 72 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.045, minRadiusM: 0.011, maxSlopeDeg: 62 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.06, minRadiusM: 0.02, maxSlopeDeg: 65 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood, depthM: 0.1, minRadiusM: 0.04, maxSlopeDeg: 70 }),
  }, { en: "1:50: a ridge of 3.5 cm on every stretch of stem and shoot that rises less than 62 degrees (the upright stems stay bare); 1:100: on wood from 22 mm; 1:200: from 4 cm; 1:500: on the root collar only.", de: "1:50: ein 3,5 cm hoher Grat auf jedem Abschnitt von Stamm und Trieb, der flacher als 62 Grad steigt (die aufrechten Stämme bleiben frei); 1:100: auf Holz ab 22 mm; 1:200: ab 4 cm; 1:500: nur auf dem Wurzelhals." }),
];

const tops = [1, 2, 3, 4, 5, 6, 7].flatMap((i) => [`lobe-s${i}-top`, `lobe-s${i}-sat`]);
const mids = [...[1, 2, 3, 4, 5, 6, 7].map((i) => `lobe-s${i}-mid`), "lobe-suckers"];
const none = look(0);
const bare = { "top-leaves": none, "mid-leaves": none, "shade-leaves": none, panicles: none };
const season: Season = {
  asset: "common-lilac",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the stems of the asset through its leaf lobes and to the foot of each authored panicle, tuned by eye against descriptions of Syringa vulgaris in winter, leaf, flower and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Stämmen des Assets durch seine Laubballen und zum Fuß jeder gezeichneten Rispe gewachsen und nach Augenmaß an Beschreibungen von Syringa vulgaris im Winter, in Laub, Blüte und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "flowering-calm": { en: "Calm", de: "Windstille" }, "flowering-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  summary: { en: "A mature common lilac (Syringa vulgaris) of seven upright suckering stems that open into a vase about 4 m high; heart-shaped leaves fill the upper two thirds, upright cone-shaped panicles stand at the shoot tips, and their dry capsules stay on the stiff forked shoots.", de: "Ein ausgewachsener Gewöhnlicher Flieder (Syringa vulgaris) aus sieben aufrechten Ausläuferstämmen, die sich zu einer etwa 4 m hohen Vase öffnen; herzförmige Blätter füllen die oberen zwei Drittel, an den Triebspitzen stehen aufrechte kegelförmige Rispen, und ihre trockenen Kapseln bleiben an den steifen, gegabelten Trieben stehen." },
  materials: [
    tint("lilac-twig", { en: "Smooth brown bark of young shoots", de: "Glatte braune Rinde junger Triebe" }, "#877763", { emissivity: 0.95 }),
    tint("lilac-sucker", { en: "Olive-grey bark of young suckers", de: "Olivgraue Rinde junger Ausläufer" }, "#857c6a"),
    tint("lilac-bud", { en: "Green-brown bud scales", de: "Grünbraune Knospenschuppen" }, "#7d7a45"),
    tint("lilac-flower-bud", { en: "Green-purple closed flower buds", de: "Grünpurpurne geschlossene Blütenknospen" }, "#7c6a7e"),
    tint("lilac-flower-opening", { en: "Deep purple buds about to open", de: "Tiefpurpurne Knospen kurz vor dem Aufblühen" }, "#8a6c9e"),
    tint("lilac-flower-faded", { en: "Fading, browning panicles", de: "Verblühende, bräunende Rispen" }, "#a08a8e"),
    tint("lilac-flower-rust", { en: "Rusty-brown spent panicles", de: "Rostbraune verblühte Rispen" }, "#8b6248"),
    tint("lilac-flower-frost", { en: "Panicles browned by frost", de: "Vom Frost gebräunte Rispen" }, "#75584a"),
    tint("lilac-leaf-young", { en: "Fresh green unfolding leaves", de: "Frischgrüne austreibende Blätter" }, "#8fb356"),
    tint("lilac-leaf-fresh", { en: "Mid-green young leaves", de: "Mittelgrüne junge Blätter" }, "#6c9a49"),
    tint("lilac-leaf-mildew", { en: "Tired dark leaves under a grey mildew bloom", de: "Müdes dunkles Laub mit grauem Mehltaubelag" }, "#6d7f5f"),
    tint("lilac-leaf-tired", { en: "Dark, tired late-summer leaves", de: "Dunkles, müdes Spätsommerlaub" }, "#4f6b3d"),
    tint("lilac-leaf-limp", { en: "Limp inner leaves in drought", de: "Schlaffe innere Blätter bei Trockenheit" }, "#75874f"),
    tint("lilac-leaf-lime", { en: "Leaves paling to yellow-green", de: "Zu Gelbgrün verblassende Blätter" }, "#879a4e"),
    tint("lilac-leaf-yellowish", { en: "Pale yellowish leaves", de: "Blass gelbliche Blätter" }, "#b6b662"),
    tint("lilac-leaf-autumn", { en: "Yellowish-green, brown-edged leaves", de: "Gelblichgrüne, braun gerandete Blätter" }, "#9da455"),
    tint("lilac-leaf-curled", { en: "Curled brown-edged leaves before they drop", de: "Eingerollte, braunrandige Blätter vor dem Fall" }, "#8f8548"),
    tint("lilac-leaf-dry", { en: "Limp leaves in drought", de: "Schlaffe Blätter bei Trockenheit" }, "#8a9357"),
    tint("lilac-leaf-frost", { en: "Young leaves darkened by frost", de: "Vom Frost dunkel verfärbte junge Blätter" }, "#5b6040"),
    tint("lilac-capsule-green", { en: "Green unripe capsules", de: "Grüne unreife Kapseln" }, "#869650"),
    tint("lilac-capsule", { en: "Brown dry capsules", de: "Braune trockene Kapseln" }, "#7b5f41"),
    tint("lilac-litter", { en: "Fallen leaves, olive to brown", de: "Falllaub, oliv bis braun" }, "#857a45"),
    tint("lilac-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "lilac-bark": "#8d8780", "lilac-wood": "#d9cba6", "lilac-leaf-sun": "#527a3f", "lilac-leaf-shade": "#3e6135", "lilac-flower": "#b79bc6" },
  tissues: [
    { id: "top-leaves", title: { en: "Leaf lobes at the stem tops", de: "Laubballen an den Stammspitzen" }, materials: ["lilac-leaf-sun"], ids: [...tops, "crown-top"], strokes: tops, pivot: "centre" },
    { id: "mid-leaves", title: { en: "Leaf lobes of the flanks and the suckers", de: "Laubballen der Flanken und der Ausläufer" }, materials: ["lilac-leaf-sun"], ids: [...mids, "crown-s", "crown-core"], strokes: mids, pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaves of the inner shrub", de: "Schattenlaub im Strauchinneren" }, materials: ["lilac-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "panicles", title: { en: "Flower panicles", de: "Blütenrispen" }, materials: ["lilac-flower"], regions: ["flowers"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), suckers: look(1), buds: look(1, [1, 1.2]), capsules: look([0.6, 0.4]), litter: look([1, 0.2]) }, { en: "Bare stiff stems; every shoot ends in a pair of plump buds, a few dry capsule panicles stand on.", de: "Kahle steife Stämme; jeder Trieb endet in einem Paar praller Knospen, einige trockene Kapselrispen stehen noch." }),
    stage(plant, "leaf-out", { "top-leaves": look([0, 0, 0, 0, 1], [0.5, 0.5, 0.5, 0.5, 0.88], ["lilac-leaf-young", "lilac-leaf-fresh"]), "mid-leaves": look([0, 0, 0, 0.3, 1], [0.5, 0.5, 0.5, 0.62, 0.88], ["lilac-leaf-young", "lilac-leaf-fresh"]), "shade-leaves": look([0, 0, 0, 0, 1]), panicles: none }, { twigs: look(1), suckers: look(1), buds: look([1, 0.4, 0], [1.2, 1.6]), "leaf-tufts": look([0, 0.9, 1], [0.4, 0.55, 0.7], ["lilac-leaf-young", "lilac-leaf-fresh"]), "leaf-clumps": look([0, 0.9, 1, 1, 0.3], [0.5, 1], ["lilac-leaf-young", "lilac-leaf-fresh"]), "panicle-buds": look([0, 0.6, 1], [0.3, 0.6, 1], ["lilac-flower-bud", "lilac-flower-opening"]), flowers: look([0, 0, 0.5, 1], [0.25, 0.3, 0.45, 0.6], ["lilac-flower-bud", "lilac-flower-opening"]), capsules: look([0.4, 0.25]), litter: look([0.2, 0]) }, { en: "Pairs of fresh green heart-shaped leaves unfold at every shoot end, small and separate at first; small dense green-purple panicles rise between them, and only towards the end the leaves close into lobes.", de: "Paare frischgrüner Herzblätter entfalten sich an jedem Triebende, anfangs klein und einzeln; dazwischen steigen kleine, dichte, grünpurpurne Rispen auf, und erst gegen Ende schließt sich das Laub zu Ballen." }),
    stage(plant, "flowering", { "top-leaves": look(1, [0.88, 0.94, 1, 1, 1, 1, 1, 1, 1], ["lilac-leaf-fresh", "lilac-leaf-sun"]), "mid-leaves": look(1, [0.88, 0.94, 1, 1, 1, 1, 1, 1, 1], ["lilac-leaf-fresh", "lilac-leaf-sun"]), "shade-leaves": look(1), panicles: look([0, 1, 1], 1, ["lilac-flower-opening", "lilac-flower"]) }, { twigs: look(1), suckers: look(1), "leaf-tufts": look([1, 1, 1, 0.6, 0.3, 0.3, 0.3, 0.3, 0.3], [0.7, 1], ["lilac-leaf-fresh", "lilac-leaf-sun"]), "leaf-clumps": look([0.3, 0, 0], 1, "lilac-leaf-fresh"), "face-leaves": look([0, 0, 0, 0.6, 1, 1, 1, 1, 1], 1, ["lilac-leaf-fresh", "lilac-leaf-sun"]), "face-flowers": look([0, 0, 0, 0.5, 1, 1, 1, 1, 1], [0.6, 0.6, 0.6, 0.8, 1, 1, 1, 1, 1], ["lilac-flower-opening", "lilac-flower"]), "panicle-buds": look([1, 0, 0]), flowers: look(1, [0.6, 1, 1], ["lilac-flower-opening", "lilac-flower"]), capsules: look([0.25, 0.15]) }, { en: "The authored shrub, its leaves not yet full size: upright lilac panicles, mostly in pairs, at the shoot tips over mid-green leaves; they open from deep purple buds.", de: "Der gezeichnete Strauch, das Laub noch nicht ausgewachsen: aufrechte lila Rispen, meist paarweise, an den Triebspitzen über mittelgrünem Laub; sie öffnen sich aus tiefpurpurnen Knospen." }),
    stage(plant, "full-leaf", { "top-leaves": look(1), "mid-leaves": look(1), "shade-leaves": look(1), panicles: look([1, 0.6, 0], 1, ["lilac-flower", "lilac-flower-rust"]) }, { twigs: look(1), suckers: look(1), "leaf-tufts": look(0.3, 1, "lilac-leaf-sun"), "face-leaves": look(1), "face-flowers": look([1, 0.5, 0, 0, 0], [1, 0.8, 0.6, 0.6, 0.6], ["lilac-flower", "lilac-flower-rust"]), flowers: look([1, 0.5, 0], [1, 0.8, 0.6], ["lilac-flower", "lilac-flower-rust"]), capsules: look([0.15, 0.6, 1], 1, ["lilac-flower-rust", "lilac-capsule-green"]) }, { en: "Dense matt green; the panicles shrink to thin rusty heads with small green capsules.", de: "Dichtes, mattes Grün; die Rispen schrumpfen zu dünnen, rostbraunen Ständen mit kleinen grünen Kapseln." }),
    stage(plant, "fruit-ripe", { "top-leaves": look(1, 1, ["lilac-leaf-sun", "lilac-leaf-mildew"]), "mid-leaves": look(1, 1, ["lilac-leaf-sun", "lilac-leaf-tired"]), "shade-leaves": look(1), panicles: none }, { twigs: look(1), suckers: look(1), "leaf-tufts": look(0.3, 1, ["lilac-leaf-sun", "lilac-leaf-mildew"]), "face-leaves": look(1, 1, ["lilac-leaf-sun", "lilac-leaf-mildew"]), capsules: look(1, 1, ["lilac-capsule-green", "lilac-capsule"]), buds: look([0, 1], [0.5, 0.9]) }, { en: "Dark, tired foliage, often grey with mildew; brown beaked capsules at the shoot tips.", de: "Dunkles, müdes Laub, oft grau vom Mehltau; braune, geschnäbelte Kapseln an den Triebspitzen." }),
    stage(plant, "leaf-fall", { "top-leaves": look([1, 1, 0.5, 0.1, 0, 0, 0, 0, 0], [1, 1, 0.9, 0.8, 0.7, 0.7, 0.7, 0.7, 0.7], ["lilac-leaf-mildew", "lilac-leaf-lime", "lilac-leaf-yellowish", "lilac-leaf-autumn", "lilac-leaf-autumn", "lilac-leaf-autumn", "lilac-leaf-autumn"]), "mid-leaves": look([1, 1, 0.7, 0.25, 0, 0, 0, 0, 0], [1, 1, 0.9, 0.8, 0.7, 0.7, 0.7, 0.7, 0.7], ["lilac-leaf-tired", "lilac-leaf-tired", "lilac-leaf-lime", "lilac-leaf-yellowish", "lilac-leaf-curled", "lilac-leaf-curled", "lilac-leaf-curled"]), "shade-leaves": look([1, 1, 0.5, 0, 0, 0, 0, 0, 0]), panicles: none }, { twigs: look(1), suckers: look(1), "face-leaves": look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "lilac-leaf-mildew"), "leaf-tufts": look([0.3, 0.6, 0.85, 0.85, 0.7, 0.5, 0.35, 0.15, 0], [1, 0.9, 0.8, 0.7], ["lilac-leaf-mildew", "lilac-leaf-lime", "lilac-leaf-yellowish", "lilac-leaf-autumn", "lilac-leaf-curled"]), capsules: look([1, 0.6]), buds: look(1, [0.9, 1]), litter: look([0, 0.4, 0.85, 1]) }, { en: "Hardly any colour: yellowish green at the tops, brown-edged on the flanks, the leaves curl and drop until only pairs at the shoot ends are left.", de: "Kaum Färbung: gelblich grün an den Spitzen, braun gerandet an den Flanken, rollen sich die Blätter ein und fallen, bis nur noch Paare an den Triebenden bleiben." }),
  ],
  weather: {
    snow: { tissues: { "top-leaves": { share: 1, size: 1, material: "lilac-snow" }, panicles: { share: 1, size: 1, material: "lilac-snow" } }, parts: ["snow"], notes: { en: "Little snow holds on the upright stems; it lies in the forks and on leaning shoots, and whitens leaves and panicles when it comes late.", de: "Auf den aufrechten Stämmen hält wenig Schnee; er liegt in den Gabeln und auf geneigten Trieben und macht Laub und Rispen weiß, wenn er spät kommt." } },
    drought: { tissues: { "top-leaves": { share: 1, size: 0.92, material: "lilac-leaf-dry" }, "mid-leaves": { share: 1, size: 0.9, material: "lilac-leaf-limp" }, panicles: { share: 0.8, size: 1, material: "lilac-flower-faded" } }, parts: [], notes: { en: "The leaves hang limp and fold along the midrib, the lobes shrink and open; panicles fade early.", de: "Die Blätter hängen schlaff und falten sich an der Mittelrippe, die Ballen schrumpfen und öffnen sich; die Rispen verblühen früh." } },
    frost: { tissues: { panicles: { share: 0.9, size: 1, material: "lilac-flower-frost" }, "top-leaves": { share: 1, size: 0.95, material: "lilac-leaf-frost" } }, parts: [], notes: { en: "A late frost browns the opening panicles the plant carries itself and darkens the tenderest leaves at the stem tops; panicles from later buds and the wood are unharmed.", de: "Spätfrost bräunt die sich öffnenden Rispen, die die Pflanze selbst trägt, und färbt die zartesten Blätter an den Stammspitzen dunkel; Rispen aus späteren Knospen und das Holz bleiben unversehrt." } },
  },
  swatches: swatchTable({
    "lilac-bark": ["neutral-tint", "hull", "shade", "tone-dark", "brown-black"],
    "lilac-wood": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "lilac-leaf-sun": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "lilac-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "lilac-flower": ["ultramarine-pale", "magenta", "sky", "white", "burnt-orange"],
    "lilac-twig": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "brown-black"],
    "lilac-sucker": ["neutral-tint-pale", "hull-lift", "shade", "tone-light", "brown-black"],
    "lilac-bud": ["sap-green", "hull-lift", "grass", "tone-dark", "mustard"],
    "lilac-flower-bud": ["neutral-tint", "magenta", "sky", "tone-dark", "burnt-orange-flat"],
    "lilac-flower-faded": ["neutral-tint-pale", "hull-lift", "cream", "tone-light", "mustard"],
    "lilac-flower-opening": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "lilac-leaf-tired": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "lilac-leaf-limp": ["sap-green-pale", "hull", "grass", "tone-light", "teal-flat"],
    "lilac-flower-rust": ["burnt-sienna", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "lilac-flower-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "lilac-leaf-young": ["sap-green-pale", "cyan", "grass", "white", "mustard"],
    "lilac-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "lilac-leaf-mildew": ["neutral-tint-pale", "visor", "grass", "tone-dark", "teal-flat"],
    "lilac-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "lilac-leaf-yellowish": ["yellow-ochre-pale", "glow", "sunflower", "white", "mustard"],
    "lilac-leaf-autumn": ["yellow-ochre-pale", "glow", "sunflower", "tone-light", "mustard"],
    "lilac-leaf-curled": ["yellow-ochre", "hull-lift", "shade", "tone-dark", "mustard-flat"],
    "lilac-leaf-dry": ["yellow-ochre-pale", "hull", "sunflower", "tone-light", "mustard-flat"],
    "lilac-leaf-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "lilac-capsule-green": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "lilac-capsule": ["burnt-sienna", "hull-deep", "shade", "black", "brown-black"],
    "lilac-litter": ["yellow-ochre", "hull", "shade", "tone-dark", "mustard-flat"],
    "lilac-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

console.log("grown", SCALES.map((s) => `${s}: ${grown[s].length} + ${spurred[s].length} + ${forked[s].length}`).join(", "));
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

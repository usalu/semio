/** 🌹️ The seasons of the shrub rose (Rosa, modern repeat-flowering shrub rose): `node shrub-rose.ts [out.json]` writes `🗂️catalog/🌳️vegetation/shrub-rose/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m08.md`: bare green-brown canes that rise steeply, arch out and nod, set with reddish prickles; thin side shoots on the arches, each ending where a bloom stood, a few orange-red hips left on them; red-bronze shoots in spring, flushes of bloom through the summer.
 * The authored blooms stay the flowers (frost, drought and snow act on them); a flower stalk is grown to every one of them, and the hip sits on its end.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — shoots to the authored blossom
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, axisSolid, blossom, buds, census, cross, ends, exposure, featureOf, fruit, leaves, litter, look, mul, nodes, outline, part, readPlant, rnd, SCALES, snow, stage, take, tint, tips, turn, twigSolids, unit, UP, writeSeason, type Scale, type Site, type Twig } from "../kit/🟦️.ts";
import { bloomsOf, endSite, slender, spurs, swatchTable } from "./lib.ts";
import { faceSites } from "../q3-b/asset.ts";

const plant = readPlant("shrub-rose", { wood: ["rose-cane"], foliage: ["rose-leaf"] });

const cane = (w: { readonly id: string }): boolean => w.id.startsWith("cane");
const canes = (s: Scale): Twig[] => plant.levels[s].wood.filter(cane).map((w) => ({ key: w.id, bone: w.bone, order: 0, path: w.path, radii: w.radii, lengthM: w.path.slice(1).reduce((sum, p, i) => sum + Math.hypot(...p.map((x, j) => x - w.path[i]![j]!)), 0) }));
const arched = (twig: Twig): Twig => { const [a, b] = [twig.path[0]!, twig.path.at(-1)!]; const L = Math.hypot(...b.map((x, i) => x - a[i]!)); const path = [0, 0.25, 0.5, 0.75, 1].map((f) => add(add(mul(a, 1 - f), mul(b, f)), mul(UP, L * (0.2 * Math.sin(Math.PI * f) - 0.14 * f * f)))); return { ...twig, path, radii: path.map((_, i) => twig.radii[0]! + (twig.radii.at(-1)! - twig.radii[0]!) * (i / 4)) }; };
const thin = (twig: Twig): Twig => ({ ...twig, radii: twig.radii.map((_, i) => 0.0032 - 0.0012 * (i / (twig.radii.length - 1))) });
const SIDE: Record<Scale, { readonly nodes: number; readonly everyM: number; readonly lengthM: number; readonly keep: number }> = { 50: { nodes: 3, everyM: 0.13, lengthM: 0.19, keep: 0.8 }, 100: { nodes: 2, everyM: 0.18, lengthM: 0.2, keep: 0.85 }, 200: { nodes: 1, everyM: 0.2, lengthM: 0.22, keep: 0.8 }, 500: { nodes: 1, everyM: 0.2, lengthM: 0.24, keep: 0.35 } };
const grown = Object.fromEntries(SCALES.map((s) => [s, ends(plant, s, canes(s), { seed: "rose", phyllotaxis: "alternate", angleDeg: 48, radiusM: 0.003, lift: -0.12, minLengthM: 0.2, ...SIDE[s] }).map(thin).map(arched)])) as unknown as Record<Scale, Twig[]>;
const blooms = Object.fromEntries(SCALES.map((s) => [s, bloomsOf(plant, s, "rose-petal")])) as unknown as Record<Scale, ReturnType<typeof bloomsOf>>;
const stalked = Object.fromEntries(SCALES.map((s) => [s, spurs(plant, [...plant.levels[s].wood.filter(cane), ...grown[s]], blooms[s].map((b) => ({ key: b.id, p: b.centre, axis: unit(add(mul(UP, 0.6), [rnd(`${b.id}/x`) - 0.5, 0, rnd(`${b.id}/z`) - 0.5])) })), { seed: "stalk", back: 0.4, turn: 0.5, maxM: 0.5, hostRadiusM: 0.02, baseRadiusM: 0.003, tipRadiusM: 0.002, slender: 30 }).twigs.filter((t) => Math.hypot(...t.path[t.path.length - 1]!.map((x, i) => x - t.path[0]![i]!)) >= 1.2 * featureOf(s))])) as unknown as Record<Scale, Twig[]>;
const faces = (s: Scale, seed: string, per: number, lift: number, most: number): Site[] => faceSites(plant, s, "rose-leaf", { seed, per, lift, most });
const flushed = Object.fromEntries(SCALES.map((s) => [s, spurs(plant, [...plant.levels[s].wood.filter(cane), ...grown[s]], faces(s, "flush", 2, 0.45, { 50: 40, 100: 22, 200: 12, 500: 8 }[s]).map((site) => ({ key: site.key, p: site.p, axis: site.out })), { seed: "flush", back: 0.35, turn: 0.5, maxM: 0.4, hostRadiusM: 0.02, baseRadiusM: 0.003, tipRadiusM: 0.002, slender: 30 }).twigs.filter((t) => t.lengthM >= 1.2 * featureOf(s))])) as unknown as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...stalked[s], ...flushed[s]]])) as unknown as Record<Scale, Twig[]>;
const hipSites = (s: Scale): Site[] => stalked[s].map((t) => endSite(plant, t, (p) => exposure(plant, p)));
const flushSites = (s: Scale): Site[] => flushed[s].map((t) => endSite(plant, t, (p) => exposure(plant, p)));
const along = (s: Scale, everyM: number): Site[] => nodes(plant, [...canes(s), ...grown[s]], { everyM, phyllotaxis: "alternate", angleDeg: 55, from: 0.08, to: 0.95 });

const green = { material: "rose-cane", tone: 0.4, prefix: "lateral" };
const thorn = { material: "rose-prickle", tone: 0.35, prefix: "prickle" };
const bronze = { material: "rose-shoot", tone: 0.4 };
const hip = { material: "rose-hip", tone: 0.4 };
const pink = { material: "rose-petal", tone: 0.06 };
const fallen = { material: "rose-litter", tone: 0.5 };
const white = { material: "rose-snow", tone: 0.96 };

const leaf = outline({ kind: "simple", lengthM: 0.09, widthM: 0.034, pointed: 0.6, stalk: 0.12 });
const leafCoarse = outline({ kind: "simple", lengthM: 0.14, widthM: 0.052, pointed: 0.6, stalk: 0.12 });

const prickles = (s: Scale, count: number, lengthM: number) => take(nodes(plant, canes(s), { everyM: 0.035, phyllotaxis: "alternate", angleDeg: 78, from: 0.04, to: 0.97 }), count, "chance", { seed: "prickle" }).map((site, i) => {
  const foot = add(site.p, mul(unit(add(site.out, mul(site.axis, -Math.cos((78 * Math.PI) / 180)))), site.r * 0.8));
  const hook = unit(add(site.out, mul(turn(site.axis, cross(site.axis, site.out), 0), -0.45)));
  return { ...axisSolid(plant, site.bone, [foot, add(foot, mul(hook, lengthM))], [lengthM * 0.3, 0.0008], thorn, i + 1), slender: true as const };
});

const parts = [
  part("laterals", { en: "Thin side shoots and flower stalks on the arching canes", de: "Dünne Seitentriebe und Blütenstiele an den überhängenden Ruten" }, "base", 0.5, {
    50: slender(twigSolids(plant, twigs[50], green, false)),
    100: slender(twigSolids(plant, twigs[100], green, false)),
    200: slender(twigSolids(plant, twigs[200], green, false)),
    500: slender(twigSolids(plant, [...grown[500], ...flushed[500]], green, false)),
  }, { en: "At every scale at their true 4 to 9 mm, as slender outlines like the canes of the plant: 1:50: about 110 alternate side shoots of 10 to 20 cm, nodding, on every stretch of cane and a stalk to each of the 55 blooms; 1:100: about 55 shoots and 33 stalks; 1:200: about 26 and 22; 1:500: about 12 shoots, the stalks of 3 to 6 cm are left out.", de: "In jedem Maßstab in wahren 4 bis 9 mm, als schlanke Umrisse wie die Ruten der Pflanze: 1:50: etwa 110 wechselständige, nickende Seitentriebe von 10 bis 20 cm an jedem Rutenabschnitt und ein Stiel zu jeder der 55 Blüten; 1:100: etwa 55 Triebe und 33 Stiele; 1:200: etwa 26 und 22; 1:500: etwa 12 Triebe, die Stiele von 3 bis 6 cm entfallen." }, "cane-bark"),
  part("prickles", { en: "Reddish hooked prickles", de: "Rötliche, hakige Stacheln" }, "base", 0.05, {
    50: prickles(50, 170, 0.012),
  }, { en: "1:50: 170 prickles along the canes, their 8 mm drawn 12 mm long and hooked back, as slender marks; 1:100, 1:200 and 1:500: below the printable feature.", de: "1:50: 170 Stacheln entlang der Ruten, ihre 8 mm 12 mm lang und rückwärts gekrümmt gezeichnet, als schlanke Zeichen; 1:100, 1:200 und 1:500: unter der druckbaren Größe." }, "cane-bark"),
  part("sprouts", { en: "Young shoots with folded leaflets", de: "Junge Triebe mit gefalteten Blättchen" }, "base", 0.6, {
    50: leaves(plant, 50, [...take(along(50, 0.07), 110, "chance", { seed: "sprout" }), ...take(tips(plant, grown[50]), 60, "exposure")], { ...bronze, prefix: "sprout", blade: leaf, count: 3, stepDeg: 137.5, spreadDeg: 40 }),
    100: leaves(plant, 100, [...take(along(100, 0.1), 80, "chance", { seed: "sprout" }), ...take(tips(plant, grown[100]), 40, "exposure")], { ...bronze, prefix: "sprout", blade: leafCoarse, count: 2, stepDeg: 137.5, spreadDeg: 40 }),
    200: blossom(plant, 200, take(along(200, 0.14), 60, "chance", { seed: "sprout" }), { ...bronze, prefix: "sprout", form: "mass", flowerM: 0.06, lengthM: 0.1, widthM: 0.07, hang: 0 }),
    500: blossom(plant, 500, take(along(500, 0.25), 26, "chance", { seed: "sprout" }), { ...bronze, prefix: "sprout", form: "mass", flowerM: 0.12, lengthM: 0.2, widthM: 0.13, hang: 0 }),
  }, { en: "1:50: three leaves at 110 nodes, each drawn as one folded blade of 9 by 3.4 cm (five leaflets of 2 cm would print as ink only), of canes and side shoots and at 60 shoot ends, growing out of nothing; 1:100: two blades drawn 14 cm at 120 places; 1:200: one mass of 10 cm at 60 nodes; 1:500: one mass of 20 cm at 26 nodes, so that the sprouting shrub is not bare.", de: "1:50: drei Blätter an 110 Knoten, jedes als eine gefaltete Spreite von 9 auf 3,4 cm gezeichnet (fünf Blättchen von 2 cm würden nur als Tinte drucken), von Ruten und Seitentrieben und an 60 Triebenden, die aus dem Nichts wachsen; 1:100: zwei Spreiten, 14 cm gezeichnet, an 120 Stellen; 1:200: eine Masse von 10 cm an 60 Knoten; 1:500: eine Masse von 20 cm an 26 Knoten, damit der austreibende Strauch nicht kahl ist." }, "leaf-canopy"),
  part("sprays", { en: "Leaves standing out of the leaf tufts", de: "Blätter, die aus den Laubbüscheln ragen" }, "base", 0.5, {
    50: leaves(plant, 50, faces(50, "spray", 3, 0.25, 150), { material: "rose-leaf", tone: 0.5, prefix: "spray", blade: leaf, count: 3, stepDeg: 137.5, spreadDeg: 48 }),
    100: leaves(plant, 100, faces(100, "spray", 3, 0.25, 90), { material: "rose-leaf", tone: 0.5, prefix: "spray", blade: leafCoarse, count: 2, stepDeg: 137.5, spreadDeg: 48 }),
  }, { en: "1:50: at 150 places on the outer faces of the leaf tufts three leaves, each one blade of 9 by 3.4 cm, standing out of the tuft, so that the outline of the shrub is leaves; they come with the tufts and fall with them. 1:100: two blades drawn 14 cm at 90 places; 1:200 and 1:500: the tufts alone.", de: "1:50: an 150 Stellen auf den Außenseiten der Laubbüschel je drei Blätter, jedes eine Spreite von 9 auf 3,4 cm, die aus dem Büschel ragen, sodass der Umriss des Strauchs aus Blättern besteht; sie kommen mit den Büscheln und fallen mit ihnen. 1:100: zwei Spreiten, 14 cm gezeichnet, an 90 Stellen; 1:200 und 1:500: allein die Büschel." }, "leaf-canopy"),
  part("hips", { en: "Hips on the flower stalks", de: "Hagebutten an den Blütenstielen" }, "base", 0.3, {
    50: fruit(plant, 50, hipSites(50), { ...hip, prefix: "hip", form: "pome", sizeM: 0.024, widthM: 0.02, hang: 0.35, stalkM: 0.004 }),
    100: fruit(plant, 100, hipSites(100), { ...hip, prefix: "hip", form: "pome", sizeM: 0.026, widthM: 0.0215, hang: 0.35, stalkM: 0.004 }),
    200: fruit(plant, 200, hipSites(200), { ...hip, prefix: "hip", form: "mass", sizeM: 0.05, widthM: 0.043, hang: 0.35, stalkM: 0 }),
  }, { en: "1:50: one hip drawn 24 by 20 mm on the end of each of the 55 flower stalks; 1:100: 33 hips drawn 26 by 21 mm; 1:200: 22 marks of 5 cm, each a cluster; 1:500: below the printable feature.", de: "1:50: eine Hagebutte, 24 auf 20 mm gezeichnet, am Ende jedes der 55 Blütenstiele; 1:100: 33 Hagebutten, 26 auf 21 mm gezeichnet; 1:200: 22 Zeichen von 5 cm, je ein Büschel; 1:500: unter der druckbaren Größe." }, "rose-blooms"),
  part("flush", { en: "Blooms at the ends of the side shoots", de: "Blüten an den Enden der Seitentriebe" }, "base", 0.5, {
    50: blossom(plant, 50, flushSites(50), { ...pink, prefix: "flush", form: "mass", flowerM: 0.09, lengthM: 0.065, widthM: 0.09, hang: 0 }),
    100: blossom(plant, 100, flushSites(100), { ...pink, prefix: "flush", form: "mass", flowerM: 0.1, lengthM: 0.075, widthM: 0.1, hang: 0 }),
    200: blossom(plant, 200, flushSites(200), { ...pink, prefix: "flush", form: "mass", flowerM: 0.13, lengthM: 0.1, widthM: 0.13, hang: 0 }),
    500: blossom(plant, 500, flushSites(500), { ...pink, prefix: "flush", form: "mass", flowerM: 0.22, lengthM: 0.16, widthM: 0.22, hang: 0 }),
  }, { en: "The plant carries its blooms on top of the arches, where the side views hide most of them; a shrub rose in flush flowers on every side shoot. 1:50: one bloom of 9 cm on the ends of the 36 outermost side shoots; 1:100: 20 of 10 cm; 1:200: 12 of 13 cm; 1:500: 8 marks of 22 cm, each a cluster.", de: "Die Pflanze trägt ihre Blüten auf den Bögen, wo die Seitenansichten die meisten verdecken; eine Strauchrose im Flor blüht an jedem Seitentrieb. 1:50: je eine Blüte von 9 cm an den Enden der 36 äußersten Seitentriebe; 1:100: 20 mit 10 cm; 1:200: 12 mit 13 cm; 1:500: 8 Zeichen von 22 cm, je ein Büschel." }, "rose-blooms"),
  part("flush-buds", { en: "Pointed flower buds on the side shoots", de: "Spitze Blütenknospen an den Seitentrieben" }, "base", 0.1, {
    50: buds(plant, 50, flushSites(50), { material: "rose-bud", tone: 0.5, prefix: "fbud", lengthM: 0.034, widthM: 0.018 }),
    100: buds(plant, 100, flushSites(100), { material: "rose-bud", tone: 0.5, prefix: "fbud", lengthM: 0.045, widthM: 0.026 }),
    200: buds(plant, 200, flushSites(200), { material: "rose-bud", tone: 0.5, prefix: "fbud", lengthM: 0.07, widthM: 0.045 }),
  }, { en: "1:50: one pointed bud of 34 by 18 mm on each of the 36 side shoots that will carry a bloom, which opens in its place; 1:100: 20 buds drawn 45 by 26 mm; 1:200: 12 marks of 7 cm; 1:500: below the printable feature.", de: "1:50: je eine spitze Knospe von 34 auf 18 mm an den 36 Seitentrieben, die eine Blüte tragen werden; sie öffnet sich an ihrer Stelle; 1:100: 20 Knospen, 45 auf 26 mm gezeichnet; 1:200: 12 Zeichen von 7 cm; 1:500: unter der druckbaren Größe." }, "rose-blooms"),
  part("flush-hips", { en: "Hips on the side shoots", de: "Hagebutten an den Seitentrieben" }, "base", 0.2, {
    50: fruit(plant, 50, flushSites(50), { ...hip, prefix: "fhip", form: "pome", sizeM: 0.024, widthM: 0.02, hang: 0.35, stalkM: 0.004 }),
    100: fruit(plant, 100, flushSites(100), { ...hip, prefix: "fhip", form: "pome", sizeM: 0.028, widthM: 0.023, hang: 0.35, stalkM: 0.004 }),
    200: fruit(plant, 200, flushSites(200), { ...hip, prefix: "fhip", form: "mass", sizeM: 0.05, widthM: 0.043, hang: 0.35, stalkM: 0 }),
  }, { en: "1:50: one hip drawn 24 by 20 mm where each bloom of the side shoots stood; 1:100: 20 hips of 28 by 23 mm; 1:200: 12 marks of 5 cm; 1:500: below the printable feature.", de: "1:50: je eine Hagebutte, 24 auf 20 mm gezeichnet, wo eine Blüte der Seitentriebe stand; 1:100: 20 Hagebutten von 28 auf 23 mm; 1:200: 12 Zeichen von 5 cm; 1:500: unter der druckbaren Größe." }, "rose-blooms"),
  part("litter", { en: "Fallen leaflets under the shrub", de: "Abgefallene Blättchen unter dem Strauch" }, "centre", 0.8, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 0.95, rings: 16, leafM: 0.045, widthM: 0.028, density: 0.22 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 0.95, rings: 9, leafM: 0.06, widthM: 0.035, density: 0.22 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 0.55, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 0.65, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: scattered arcs of leaflets of 45 by 28 mm; 1:100: arcs drawn 60 by 35 mm; 1:200: six patches; 1:500: one disc under the shrub.", de: "1:50: verstreute Bögen aus Blättchen von 45 auf 28 mm; 1:100: Bögen, 60 auf 35 mm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe unter dem Strauch." }),
  part("snow", { en: "Snow on the arches of the canes", de: "Schnee auf den Bögen der Ruten" }, "centre", 3, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: plant.levels[50].wood, depthM: 0.03, minRadiusM: 0.005, maxSlopeDeg: 55 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: plant.levels[100].wood, depthM: 0.04, minRadiusM: 0.005, maxSlopeDeg: 55 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: plant.levels[200].wood, depthM: 0.05, minRadiusM: 0.005, maxSlopeDeg: 50 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood.filter((w) => !cane(w)), depthM: 0.1, maxSlopeDeg: 50 }),
  }, { en: "1:50: a ridge of 3 cm on the root crown and on every stretch of cane that rises less than 55 degrees, so the arches and nodding tips; 1:100: 4 cm; 1:200: 5 cm; 1:500: on the root crown only.", de: "1:50: ein 3 cm hoher Grat auf dem Wurzelhals und auf jedem Rutenabschnitt, der flacher als 55 Grad steigt, also auf Bögen und nickenden Spitzen; 1:100: 4 cm; 1:200: 5 cm; 1:500: nur auf dem Wurzelhals." }),
];

const none = look(0);
const lobes = (parity: number): string[] => ["c", 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].flatMap((n) => [1, 2, 3, 4, 5, 6, 7].filter((k) => k % 2 === parity).map((k) => `leaves-${n}-${k}$`));
const hips = (...of: Parameters<typeof look>) => ({ hips: look(...of), "flush-hips": look(...of) });
const season: Season = {
  asset: "shrub-rose",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the canes of the asset through its leaf clusters and to each authored bloom, tuned by eye against descriptions of repeat-flowering shrub roses in winter, shoot, flower and hip (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ruten des Assets durch seine Laubbüschel und zu jeder gezeichneten Blüte gewachsen und nach Augenmaß an Beschreibungen öfterblühender Strauchrosen im Winter, im Austrieb, in Blüte und mit Hagebutten abgestimmt (Quellen im Ticketbericht)." } },
  poses: { flowering: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A modern shrub rose (Rosa): eleven green-brown prickly canes rise steeply from the grafted root crown, arch outwards and nod at their tips, forming a fountain 1.66 m across and 1.50 m high; pinnate leaves clothe the arches, clusters of blooms 9 cm across come in flushes, and hips follow. The repeat-flowering rose of borders, front gardens and parks.", de: "Eine moderne Strauchrose (Rosa): elf grünbraune, bestachelte Ruten steigen steil aus dem veredelten Wurzelhals auf, neigen sich bogig nach außen und nicken an den Spitzen; so entsteht eine Fontäne von 1,66 m Breite und 1,50 m Höhe; gefiederte Blätter bekleiden die Bögen, Büschel von 9 cm großen Blüten erscheinen in Schüben, Hagebutten folgen. Die öfterblühende Rose der Rabatten, Vorgärten und Parks." },
  materials: [
    tint("rose-prickle", { en: "Reddish prickles", de: "Rötliche Stacheln" }, "#96503f"),
    tint("rose-shoot", { en: "Red-bronze young shoots and leaflets", de: "Rotbronzene junge Triebe und Blättchen" }, "#8c4f3d"),
    tint("rose-leaf-fresh", { en: "Fresh glossy green leaflets", de: "Frisch glänzend grüne Blättchen" }, "#5f8f43"),
    tint("rose-shoot-turning", { en: "Bronze-green leaflets losing their red", de: "Bronzegrüne Blättchen, die ihr Rot verlieren" }, "#a69650"),
    tint("rose-leaf-lime", { en: "Leaflets paling to yellow-green", de: "Zu Gelbgrün verblassende Blättchen" }, "#8a9c48"),
    tint("rose-leaf-yellow", { en: "Clear yellow autumn leaflets", de: "Klar gelbe Herbstblättchen" }, "#c9b24e"),
    tint("rose-leaf-russet", { en: "Yellow leaflets taking a russet flush", de: "Gelbe Blättchen mit rostrotem Anflug" }, "#b08c4a"),
    tint("rose-leaf-autumn", { en: "Leaflets turning yellow and reddish", de: "Gelb und rötlich färbende Blättchen" }, "#b09a4c"),
    tint("rose-leaf-red", { en: "Leaflets flushed reddish in autumn", de: "Im Herbst rötlich überlaufene Blättchen" }, "#a07a4e"),
    tint("rose-leaf-spotted", { en: "Yellow, black-spotted last leaflets", de: "Gelbe, schwarzfleckige letzte Blättchen" }, "#a39248"),
    tint("rose-leaf-dry", { en: "Dull leaflets in drought", de: "Stumpfe Blättchen bei Trockenheit" }, "#77864d"),
    tint("rose-leaf-frost", { en: "Soft leaves darkened by frost", de: "Vom Frost dunkel verfärbtes weiches Laub" }, "#56603c"),
    tint("rose-bud", { en: "Green pointed flower buds", de: "Grüne, spitze Blütenknospen" }, "#7f9a52"),
    tint("rose-bud-pink", { en: "Buds showing pink", de: "Knospen, die Rosa zeigen" }, "#c9788f"),
    tint("rose-petal-faded", { en: "Paler late blooms", de: "Blassere späte Blüten" }, "#e6b3be"),
    tint("rose-petal-frost", { en: "Blooms browned by frost", de: "Vom Frost gebräunte Blüten" }, "#9a7458"),
    tint("rose-petal-limp", { en: "Small, scorched blooms in drought", de: "Kleine, versengte Blüten bei Trockenheit" }, "#d6a79f"),
    tint("rose-hip-green", { en: "Green young hips", de: "Grüne junge Hagebutten" }, "#86a04e"),
    tint("rose-hip", { en: "Orange-red ripe hips", de: "Orangerote reife Hagebutten" }, "#c8552c"),
    tint("rose-hip-winter", { en: "Darkened, wrinkled winter hips", de: "Nachgedunkelte, runzlige Winterhagebutten" }, "#a2432a"),
    tint("rose-litter", { en: "Fallen leaflets, yellow to brown", de: "Abgefallene Blättchen, gelb bis braun" }, "#94803f"),
    tint("rose-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "rose-leaf": "#3f6a36", "rose-petal": "#df8ea6", "rose-cane": "#72794a", "rose-wood": "#d6cba0" },
  tissues: [
    { id: "leaves", title: { en: "Leaf clusters of the sunny side", de: "Laubbüschel der Sonnenseite" }, materials: ["rose-leaf"], ids: lobes(1), pivot: "centre" },
    { id: "inner-leaves", title: { en: "Leaf clusters between them", de: "Laubbüschel dazwischen" }, materials: ["rose-leaf"], ids: lobes(0), pivot: "centre" },
    { id: "blooms", title: { en: "Blooms", de: "Blüten" }, materials: ["rose-petal"], regions: ["rose-blooms"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { leaves: none, "inner-leaves": none, blooms: none }, { laterals: look(1), prickles: look(1), sprouts: look([0.14, 0], 0.8, "rose-leaf-spotted"), ...hips([0.7, 0.4], [1, 0.9], ["rose-hip", "rose-hip-winter"]), litter: look([1, 0.3]) }, { en: "Bare green-brown arching canes with reddish prickles; orange-red hips darken on their stalks, the last spotted leaves drop.", de: "Kahle grünbraune, überhängende Ruten mit rötlichen Stacheln; orangerote Hagebutten dunkeln an ihren Stielen nach, die letzten fleckigen Blätter fallen." }),
    stage(plant, "leaf-out", { leaves: look([0, 0, 0, 0, 0, 0, 0.2, 0.45, 0.7], [0.6, 0.6, 0.6, 0.6, 0.6, 0.6, 0.66, 0.73, 0.8], ["rose-shoot", "rose-shoot", "rose-shoot-turning", "rose-leaf-fresh"]), "inner-leaves": look([0, 0, 0, 0, 0, 0, 0.1, 0.3, 0.5], [0.6, 0.6, 0.6, 0.6, 0.6, 0.6, 0.66, 0.73, 0.8], ["rose-shoot", "rose-shoot", "rose-shoot-turning", "rose-leaf-fresh"]), blooms: none }, { laterals: look(1), prickles: look(1), sprouts: look([0, 0.7, 1], [0.2, 0.5, 0.8]), ...hips([0.4, 0.1], 0.9, "rose-hip-winter"), litter: look([0.3, 0]) }, { en: "Red-bronze shoots with folded leaflets break from every node of the canes; only towards the end the first leaf clusters close.", de: "Rotbronzene Triebe mit gefalteten Blättchen brechen aus jedem Knoten der Ruten; erst gegen Ende schließen sich die ersten Laubbüschel." }),
    stage(plant, "budding", { leaves: look([0.7, 0.9, 1, 1, 1, 1, 1, 1, 1], [0.8, 0.9, 1, 1, 1, 1, 1, 1, 1], ["rose-leaf-fresh", "rose-leaf"]), "inner-leaves": look([0.5, 0.8, 1, 1, 1, 1, 1, 1, 1], [0.8, 0.9, 1, 1, 1, 1, 1, 1, 1], ["rose-leaf-fresh", "rose-leaf"]), blooms: look([0, 0.7, 1], [0.3, 0.4, 0.5], ["rose-bud", "rose-bud", "rose-bud", "rose-bud-pink"]) }, { laterals: look(1), prickles: look(1), sprouts: look([1, 0.4, 0, 0, 0], [0.8, 1], ["rose-shoot", "rose-shoot-turning", "rose-leaf-fresh"]), sprays: look([0, 0, 0, 0.5, 1, 1, 1, 1, 1], 1, ["rose-leaf-fresh", "rose-leaf"]), "flush-buds": look([0, 0.7, 1], [0.6, 1], ["rose-bud", "rose-bud", "rose-bud", "rose-bud-pink"]), ...hips([0.1, 0], 0.9, "rose-hip-winter") }, { en: "Full glossy foliage; pointed green buds show pink at the shoot tips.", de: "Volles, glänzendes Laub; spitze grüne Knospen zeigen an den Triebspitzen Rosa." }),
    stage(plant, "flowering", { leaves: look(1), "inner-leaves": look(1), blooms: look(1, [0.5, 1, 1], ["rose-bud-pink", "rose-petal"]) }, { laterals: look(1), prickles: look(1), sprays: look(1), "flush-buds": look([1, 0.3, 0], 1, "rose-bud-pink"), flush: look([0, 0.7, 1], 1, ["rose-bud-pink", "rose-petal"]) }, { en: "The authored shrub in its first flush: open pink blooms on the arches, the tips and every side shoot.", de: "Der gezeichnete Strauch im ersten Flor: offene rosa Blüten auf den Bögen, an den Spitzen und an jedem Seitentrieb." }),
    stage(plant, "repeat-flowering", { leaves: look(1), "inner-leaves": look(1), blooms: look([1, 0.3], [1, 0.8], ["rose-petal", "rose-petal-faded"]) }, { laterals: look(1), prickles: look(1), sprays: look(1), flush: look([1, 0.4, 0.3], 1, ["rose-petal", "rose-petal-faded"]), ...hips([0, 0.75], [0.45, 0.85], "rose-hip-green") }, { en: "Fewer, scattered, smaller blooms; green hips swell where the first flush stood.", de: "Weniger, verstreute, kleinere Blüten; wo der erste Flor stand, schwellen grüne Hagebutten." }),
    stage(plant, "autumn-hips", { leaves: look(1, 1, ["rose-leaf", "rose-leaf-lime", "rose-leaf-yellow", "rose-leaf-autumn"]), "inner-leaves": look(1, 1, ["rose-leaf", "rose-leaf", "rose-leaf-lime", "rose-leaf-russet", "rose-leaf-red"]), blooms: look([0.3, 0.08], 0.8, "rose-petal-faded") }, { laterals: look(1), prickles: look(1), sprays: look(1, 1, ["rose-leaf", "rose-leaf-lime", "rose-leaf-yellow", "rose-leaf-autumn"]), flush: look([0.3, 0.08], 1, "rose-petal-faded"), ...hips([0.75, 1], [0.85, 1], ["rose-hip-green", "rose-hip"]), litter: look([0, 0.3]) }, { en: "Orange-red hips, a last few flowers, leaves turning yellow here and reddish there.", de: "Orangerote Hagebutten, einige letzte Blüten, das Laub färbt sich hier gelb, dort rötlich." }),
    stage(plant, "leaf-fall", { leaves: look([1, 1, 0.8, 0.55, 0.3, 0.1, 0, 0, 0], [1, 1, 0.95, 0.9, 0.85, 0.8, 0.8, 0.8, 0.8], ["rose-leaf-autumn", "rose-leaf-spotted"]), "inner-leaves": look([1, 1, 0.9, 0.7, 0.5, 0.3, 0.12, 0, 0], [1, 1, 0.95, 0.9, 0.85, 0.8, 0.8, 0.8, 0.8], ["rose-leaf-red", "rose-leaf-spotted"]), blooms: look([0.08, 0], 0.8, "rose-petal-faded") }, { laterals: look(1), prickles: look(1), sprouts: look([0, 0.3, 0.5, 0.5, 0.45, 0.4, 0.3, 0.2, 0.14], [1, 0.8], ["rose-leaf-autumn", "rose-leaf-spotted"]), sprays: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "rose-leaf-autumn"), flush: look([0.08, 0], 1, "rose-petal-faded"), ...hips([1, 0.7], 1, "rose-hip"), litter: look([0.3, 0.6, 0.9, 1]) }, { en: "Most leaflets drop, cluster after cluster; the rest hang yellow and spotted, and canes, prickles and hips show.", de: "Die meisten Blättchen fallen, Büschel um Büschel; der Rest hängt gelb und fleckig, und Ruten, Stacheln und Hagebutten werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { leaves: { share: 1, size: 1, material: "rose-snow" }, blooms: { share: 0.8, size: 1, material: "rose-snow" } }, parts: ["snow"], notes: { en: "Snow lies on the arches and nodding tips of the canes and whitens whatever leaves and blooms are left.", de: "Schnee liegt auf den Bögen und nickenden Spitzen der Ruten und macht weiß, was an Laub und Blüten noch da ist." } },
    drought: { tissues: { leaves: { share: 1, size: 0.9, material: "rose-leaf-dry" }, "inner-leaves": { share: 1, size: 0.9, material: "rose-leaf-dry" }, blooms: { share: 0.6, size: 0.8, material: "rose-petal-limp" } }, parts: [], notes: { en: "The foliage dulls and thins from within; blooms stay small, scorch and are fewer.", de: "Das Laub wird stumpf und lichtet sich von innen; die Blüten bleiben klein, versengen und werden weniger." } },
    frost: { tissues: { leaves: { share: 1, size: 0.95, material: "rose-leaf-frost" }, blooms: { share: 0.7, size: 0.9, material: "rose-petal-frost" } }, parts: [], notes: { en: "Frost darkens the soft outer leaves and browns the open blooms and buds on the arches; the canes shoot again from lower eyes.", de: "Frost färbt das weiche äußere Laub dunkel und bräunt die offenen Blüten und Knospen auf den Bögen; die Ruten treiben aus tieferen Augen neu aus." } },
  },
  swatches: swatchTable({
    "rose-leaf": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "rose-petal": ["alizarin-pale", "magenta", "cherry", "white", "burnt-orange"],
    "rose-cane": ["sap-green", "hull", "grass", "tone-dark", "brown-black"],
    "rose-wood": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "rose-prickle": ["burnt-sienna", "magenta", "cherry", "black", "burnt-orange-flat"],
    "rose-shoot": ["burnt-sienna", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "rose-leaf-fresh": ["sap-green-pale", "cyan", "grass", "tone-light", "teal"],
    "rose-shoot-turning": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "burnt-orange-flat"],
    "rose-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "rose-leaf-yellow": ["yellow-ochre-pale", "glow", "sunflower", "white", "mustard"],
    "rose-leaf-russet": ["burnt-sienna-pale", "hull-lift", "sunflower", "tone-dark", "burnt-orange-flat"],
    "rose-leaf-autumn": ["yellow-ochre", "glow", "sunflower", "tone-light", "mustard"],
    "rose-leaf-red": ["burnt-sienna-pale", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "rose-leaf-spotted": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-dark", "mustard-flat"],
    "rose-leaf-dry": ["yellow-ochre", "hull", "grass", "tone-dark", "teal-flat"],
    "rose-leaf-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "rose-bud": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "rose-bud-pink": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "rose-petal-faded": ["alizarin-pale", "magenta", "cream", "white", "cream"],
    "rose-petal-frost": ["burnt-sienna", "hull-deep", "shade", "tone-dark", "brown-black"],
    "rose-petal-limp": ["burnt-sienna-pale", "hull-lift", "cream", "tone-light", "mustard"],
    "rose-hip-green": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "rose-hip": ["alizarin", "magenta", "cherry", "black", "burnt-orange-flat"],
    "rose-hip-winter": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "rose-litter": ["yellow-ochre", "hull", "shade", "tone-dark", "mustard-flat"],
    "rose-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

console.log("grown", SCALES.map((s) => `${s}: ${grown[s].length} + ${stalked[s].length}`).join(", "));
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

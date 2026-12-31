/** 🦕️ The seasons of the dawn redwood (Metasequoia glyptostroboides): `node dawn-redwood.ts [out.json]` writes `🗂️catalog/🌳️vegetation/dawn-redwood/🍂️season/🔣️.json`.
 *
 * Deciduous: the feathery branchlets fall whole. The bare crown is grown from the opposite limbs of the asset into its spray masses; opposite short ends, hanging tassels of pollen cones on the upper shoots in winter, round cones on stalks, apple-green feathers at leafing out, a russet carpet after the fall.
 *
 * @see ./lib.ts — limb axes, swatches
 * @see ../kit/🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pinnate } from "../r6/lib.ts";
import { add, along, blossom, catkins, census, ends, fruit, GOLDEN, grow, leaves, len, litter, look, mul, nodes, outline, part, readPlant, rnd, SCALES, snow, square, stage, sub, sway, take, tint, tips, twigSolids, unit, UP, writeSeason, type Dress, type Habit, type Plant, type Scale, type Twig, type Vec } from "../kit/🟦️.ts";
import { axisOf, hulls, swatches, type Hull } from "./lib.ts";

const authored = JSON.parse(readFileSync(join(import.meta.dirname, "../r6/dawn-masses.json"), "utf8")) as { readonly crown: Plant["crown"]; readonly levels: Record<Scale, Plant["levels"][Scale]["masses"]> };
/** 🫧️ The plant with the volumes its branches grow into; the drawn foliage is single sprays. */
const read: Plant = (() => { const plain = readPlant("dawn-redwood"); return { ...plain, crown: authored.crown, levels: Object.fromEntries(SCALES.map((s) => [s, { ...plain.levels[s], masses: authored.levels[s] }])) as unknown as Plant["levels"] }; })();
/** 🗼️ The centre line of an upright stem polyhedron with its true taper: its points binned by height. */
function stemAxis(h: Hull, bins = 8): { readonly path: Vec[]; readonly radii: number[] } {
  const groups = Array.from({ length: bins }, (_, i) => h.points.filter((p) => Math.min(bins - 1, Math.floor(((p[1] - h.lo[1]) / Math.max(h.hi[1] - h.lo[1], 1e-9)) * bins)) === i)).filter((g) => g.length >= 3);
  const path = groups.map((g) => mul(g.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / g.length));
  return { path, radii: groups.map((g, i) => g.reduce((sum, p) => sum + Math.hypot(p[0] - path[i]![0], p[2] - path[i]![2]), 0) / g.length) };
}
/** 🫀️ A centre line with its radii drawn in, so that what grows from its skin starts inside the true limb and stays attached when the foliage is gone. */
const inner = (axis: { readonly path: Vec[]; readonly radii: number[] }, share: number) => ({ path: axis.path, radii: axis.radii.map((r) => r * share) });
/** 🪵️ The plant with the true centre lines of its limbs (the kit reads a curved limb polyhedron as the long axis of its box). */
const plant: Plant = { ...read, levels: Object.fromEntries(SCALES.map((s) => {
  const limbs = new Map([...hulls(read, s, (solid) => solid.id.startsWith("wood-branch")).map((h) => [h.id, inner(axisOf(h), 0.55)] as const), ...hulls(read, s, (solid) => solid.id === "stem-leader" || solid.id === "stem-trunk-4").map((h) => [h.id, inner(stemAxis(h), 0.8)] as const)]);
  return [s, { ...read.levels[s], wood: read.levels[s].wood.map((w) => (limbs.has(w.id) ? { ...w, ...limbs.get(w.id)! } : w)) }];
})) as unknown as Plant["levels"] };

const habit: Habit = { seed: "metasequoia", spacingM: 0.6, stepM: 0.2, killM: 0.5, inertia: 0.8, light: 0.1, hostRadiusM: 0.12, tipRadiusM: 0.005, maxLengthM: 1.7, reachM: 1, coneDeg: 65, turnDeg: 22, slender: 40, lateralShare: 0.5, tip: "upturned", tipLift: 0.08, tipShare: 0.4, lofts: 140, minLengthM: 0.35 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.85, stepM: 0.28, killM: 0.7, tipRadiusM: 0.01, lofts: 110, minLengthM: 0.5, reachM: 1.4, maxLengthM: 2 },
  200: { ...habit, spacingM: 1.2, stepM: 0.4, killM: 1, tipRadiusM: 0.02, lofts: 60, minLengthM: 0.6, reachM: 2, maxLengthM: 2.6 },
  500: { ...habit, spacingM: 1.4, stepM: 0.5, killM: 1.1, tipRadiusM: 0.05, lofts: 30, minLengthM: 0.7, reachM: 2.8, maxLengthM: 3.2 },
};
const limb = (w: { readonly id: string }): boolean => w.id.startsWith("wood-branch") || w.id === "stem-leader" || w.id === "stem-trunk-4";
/** 🗼️ The tier of a limb or spray mass (1 the lowest, 11 the top spray), so that every tier gets its share of the branch budget instead of the long branches of the lowest taking all. */
const tierOf = (id: string): number => (/-(\d+)-\d+$/u.exec(id) ?? /tier-(\d+)$/u.exec(id) ?? [0, 11]).slice(1).map(Number)[0]!;
const SHARE = [0, 0.14, 0.14, 0.12, 0.12, 0.1, 0.1, 0.08, 0.07, 0.05, 0.04, 0.04];
const grown = Object.fromEntries(SCALES.map((s) => [s, SHARE.flatMap((share, tier) => (share === 0 ? [] : grow(plant, s, { ...habits[s], seed: `metasequoia-${tier}`, spacingM: habits[s].spacingM * (1.12 - 0.05 * tier), killM: habits[s].killM! * (1.12 - 0.05 * tier), lofts: Math.max(1, Math.round(habits[s].lofts * share)), maxLengthM: habits[s].maxLengthM! * (1.15 - 0.06 * tier), minLengthM: habits[s].minLengthM * (1.1 - 0.05 * tier) }, { from: (w) => limb(w) && (tierOf(w.id) === tier || (tier === 11 && !w.id.startsWith("wood-branch"))), masses: (m) => tierOf(m.id) === tier })))])) as unknown as Record<Scale, Twig[]>;
/** 🌿️ Loose ascending branches between the upper tiers, where the spray masses of the asset leave the stem bare: `count` a gap at uneven heights on the golden angle, turned up at the end. */
function loose(scale: Scale, count: number): Twig[] {
  const minR = { 50: 0.005, 100: 0.01, 200: 0.02, 500: 0.05 }[scale];
  const stems = plant.levels[scale].wood.filter((w) => w.id.startsWith("stem-"));
  const stemAt = (y: number) => stems.map((w) => ({ w, lo: Math.min(...w.path.map((q) => q[1])), hi: Math.max(...w.path.map((q) => q[1])) })).filter((x) => y >= x.lo - 0.4 && y <= x.hi + 0.4).sort((a, b) => a.hi - a.lo - (b.hi - b.lo))[0]?.w;
  const made: Twig[] = [];
  for (let tier = 3; tier <= 9; tier++) for (let j = 0; j < count; j++) {
    const key = `metasequoia/loose-${tier}/${j}`;
    const y0 = 2.2 + 2.55 * (tier - 1) + 2.55 * (0.3 + (0.6 * (j + rnd(`${key}/h`))) / count);
    const host = stemAt(y0);
    if (host === undefined) continue;
    const theta = (tier * 3 + j) * GOLDEN + 0.4 * sway(`${key}/turn`);
    const out: Vec = [Math.cos(theta), 0, Math.sin(theta)];
    const reach = (3.3 - 0.27 * (y0 - 2.2) / 2.55) * (0.8 + 0.25 * rnd(`${key}/r`));
    const rise = 0.5 + 0.25 * rnd(`${key}/rise`);
    const path: Vec[] = Array.from({ length: 5 }, (_, i) => {
      const t = i / 4;
      return add(mul(out, 0.02 + reach * t), [0, y0 + reach * (rise * t + 0.22 * Math.max(0, (t - 0.55) / 0.45) ** 2), 0]);
    });
    const base = Math.max(minR, 0.008 + 0.012 * reach);
    const radii = path.map((_, i) => Math.max(minR, base * (1 - i / 4) ** 0.85 + 0.003));
    made.push({ key, bone: host.bone, order: 1, path, radii, lengthM: path.slice(1).reduce((sum, q, i) => sum + len(sub(q, path[i]!)), 0) });
  }
  return made;
}
const LOOSE = { 50: loose(50, 5), 100: loose(100, 4), 200: loose(200, 3), 500: loose(500, 2) } as Record<Scale, Twig[]>;
/** 🪶️ The feathery spray of a branch: branchlets in two rows along its outer two thirds, one flat sheet that opens about its foot on the branch. */
const pads = (scale: Scale, twigs: readonly Twig[], dress: Dress, r: number): VolumeSolid[] => twigs.filter((t) => t.lengthM >= 0.45).map((t, i) => {
  const path = Array.from({ length: 7 }, (_, k) => along(t.path, t.radii, t.lengthM * (0.2 + (0.8 * k) / 6)).p);
  const d = unit(sub(path[6]!, path[0]!));
  path.push(add(path[6]!, mul(d, r * 0.6)));
  const flat = Math.hypot(d[0], d[2]) < 0.2 ? ([1, 0, 0] as Vec) : unit([d[2], 0, -d[0]]);
  const tilt = 0.75 * sway(`${t.key}/tilt`);
  const across = unit(add(mul(flat, Math.cos(tilt)), mul(unit(sub(UP, mul(d, d[1]))), Math.sin(tilt))));
  const long = r * Math.min(1.25, Math.max(0.6, t.lengthM / 1.3)) * 1.35;
  const [pairs, thick, rib] = scale === 50 ? [6, 0.014, 0.022] : scale === 100 ? [5, 0.022, 0.04] : scale === 200 ? [4, 0.042, 0.07] : [3, 0.1, 0.16];
  return pinnate(plant.frames as never, { id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, bone: t.bone, material: dress.material, tone: dress.tone }, path, UP, { pairs, long: (u) => long * Math.sin(Math.PI * Math.min(1, 0.25 + 0.7 * u)) ** 0.7, slim: 0.86, forwardDeg: 36, across, from: 0.04, rachisM: rib, ragged: 0.15, fill: 0.36 }, thick).solid as VolumeSolid;
});
const paired = { 50: ends(plant, 50, grown[50], { seed: "metasequoia", phyllotaxis: "opposite", nodes: 1, everyM: 0.3, angleDeg: 55, lengthM: 0.4, radiusM: 0.005, lift: 0.12, keep: 0.55 }), 100: ends(plant, 100, grown[100], { seed: "metasequoia", phyllotaxis: "opposite", nodes: 1, everyM: 0.4, angleDeg: 55, lengthM: 0.45, radiusM: 0.01, lift: 0.12, keep: 0.6 }), 200: [], 500: [] } as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...paired[s]]])) as unknown as Record<Scale, Twig[]>;
const leafy = Object.fromEntries(SCALES.map((s) => [s, [...grown[s].filter((t) => t.order === 1), ...LOOSE[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "metasequoia-twig", tone: 0.4, prefix: "twig" };
const tassel = { material: "metasequoia-pollen-cone", tone: 0.6 };
const cone = { material: "metasequoia-cone", tone: 0.4 };
const feather = { material: "metasequoia-foliage-young", tone: 0.74 };
const fallen = { material: "metasequoia-litter", tone: 0.5 };
const white = { material: "metasequoia-snow", tone: 0.96 };

const sides = (s: Scale, everyM: number, seed: string) => take(nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 60, from: 0.25, to: 0.95 }).filter((x) => x.key.endsWith(".0")), 1, "chance", { seed });
const upper = (s: Scale, count: number) => take(tips(plant, grown[s]).filter((x) => x.p[1] > 0.55 * plant.asset.dimensions.heightM), count, "exposure");
const frond = outline({ kind: "pinnate", lengthM: 0.1, widthM: 0.038, leaflets: 21, stalk: 0.06 });
const frondCoarse = outline({ kind: "pinnate", lengthM: 0.16, widthM: 0.07, leaflets: 9, stalk: 0.06 });

const parts = [
  part("twigs", { en: "Opposite reddish-brown twigs", de: "Gegenständige rotbraune Zweige" }, "base", 240, { 50: twigSolids(plant, twigs[50], wood), 100: twigSolids(plant, twigs[100], wood), 200: twigSolids(plant, twigs[200], wood), 500: twigSolids(plant, twigs[500], wood) }, { en: "1:50: the limbs of the asset run on through their spray masses as ascending branches, ends at the printable 10 mm, with opposite pairs of short twigs behind most ends; 1:100: fewer branches, ends at 20 mm, one pair; 1:200: branches at 40 mm; 1:500: 24 branches at 100 mm that close the outline of the bare cone.", de: "1:50: die Äste des Assets laufen als aufsteigende Zweige durch ihre Laubmassen weiter, Enden in druckbaren 10 mm, mit gegenständigen Paaren kurzer Zweige hinter den meisten Enden; 1:100: weniger Zweige, Enden mit 20 mm, ein Paar; 1:200: Zweige mit 40 mm; 1:500: 24 Zweige mit 100 mm, die den Umriss des kahlen Kegels schliessen." }, "branch-bark"),
  part("loose-branches", { en: "Loose ascending branches between the upper tiers", de: "Lose aufsteigende Äste zwischen den oberen Etagen" }, "base", 60, { 50: twigSolids(plant, LOOSE[50], { ...wood, prefix: "loose" }), 100: twigSolids(plant, LOOSE[100], { ...wood, prefix: "loose" }), 200: twigSolids(plant, LOOSE[200], { ...wood, prefix: "loose" }), 500: twigSolids(plant, LOOSE[500], { ...wood, prefix: "loose" }) }, { en: "The dawn redwood branches all along the stem, not in tiers alone: 1:50 five ascending branches of 1 to 3 m at uneven heights in every gap of the upper seven tiers, turned up at the end, ends at 10 mm; 1:100: four at 20 mm; 1:200: three a gap at 40 mm; 1:500: two a gap at 100 mm.", de: "Der Urweltmammutbaum verzweigt sich den ganzen Stamm entlang, nicht nur in Etagen: 1:50 fünf aufsteigende Äste von 1 bis 3 m in ungleichen Höhen in jeder Lücke der oberen sieben Etagen, am Ende aufgebogen, Enden mit 10 mm; 1:100: vier mit 20 mm; 1:200: drei je Lücke mit 40 mm; 1:500: zwei je Lücke mit 100 mm." }, "branch-bark"),
  part("sprays", { en: "Feathery sprays along the branches", de: "Gefiederte Wedel entlang der Äste" }, "base", 60, { 50: pads(50, leafy[50], { ...feather, prefix: "spray" }, 0.28), 100: pads(100, leafy[100], { ...feather, prefix: "spray" }, 0.32), 200: pads(200, leafy[200], { ...feather, prefix: "spray" }, 0.34), 500: pads(500, LOOSE[500], { ...feather, prefix: "spray" }, 0.5) }, { en: "The branchlets of a branch lie in two rows and make a flat feathery spray: 1:50 one soft flat lens about each first branch and each loose branch, as long as the branch, 30 to 50 cm wide and 20 to 40 cm deep; it opens as a thin tuft along the branch, swells to the spray and thins the same way, and they fill the notches between the spray masses of the asset; 1:100: 35 to 55 cm wide; 1:200: 40 to 60 cm; 1:500: on the loose branches alone, 1.1 m.", de: "Die Kurztriebe eines Astes stehen zweizeilig und bilden einen flachen, gefiederten Wedel: 1:50 eine weiche flache Linse um jeden ersten Zweig und jeden losen Ast, so lang wie der Ast, 30 bis 50 cm breit und 20 bis 40 cm tief; sie öffnet sich als dünnes Büschel entlang des Astes, schwillt zum Wedel und lichtet sich ebenso, und sie füllen die Kerben zwischen den Laubmassen des Assets; 1:100: 35 bis 55 cm breit; 1:200: 40 bis 60 cm; 1:500: nur an den losen Ästen, 1,1 m." }, "foliage-sun"),
  part("pollen-tassels", { en: "Hanging tassels of pollen cones", de: "Hängende Quasten aus Pollenzapfen" }, "base", 1.5, {
    50: catkins(plant, 50, upper(50, 30), { ...tassel, prefix: "tassel", lengthM: 0.2, widthM: 0.012, count: 1, hang: 0.95 }),
    100: catkins(plant, 100, upper(100, 30), { ...tassel, prefix: "tassel", lengthM: 0.24, widthM: 0.02, count: 1, hang: 0.95 }),
  }, { en: "1:50: a tassel of 16 to 24 cm, 12 mm thick, hanging from the ends of the 30 most exposed shoots of the upper crown; 1:100: 30 tassels at 20 mm; 1:200 and 1:500: below the printable feature. The pointed buds of 3 to 5 mm are below the printable feature at every scale.", de: "1:50: eine Quaste von 16 bis 24 cm, 12 mm dick, an den Enden der 30 freiesten Triebe der oberen Krone; 1:100: 30 Quasten mit 20 mm; 1:200 und 1:500: unter der druckbaren Grösse. Die spitzen Knospen von 3 bis 5 mm liegen in jedem Massstab unter der druckbaren Grösse." }, "foliage-sun"),
  part("cones", { en: "Round cones on stalks", de: "Runde Zapfen an Stielen" }, "base", 1.2, {
    50: fruit(plant, 50, take(sides(50, 0.5, "cone"), 40, "chance", { least: 0.3, seed: "cones" }), { ...cone, prefix: "cone", form: "berry", sizeM: 0.022, widthM: 0.02, stalkM: 0.035, hang: 0.9, stalk: { ...cone, prefix: "stalk" } }),
    100: fruit(plant, 100, take(sides(100, 0.8, "cone"), 40, "chance", { least: 0.3, seed: "cones" }), { ...cone, prefix: "cone", form: "berry", sizeM: 0.025, widthM: 0.023, stalkM: 0.04, hang: 0.9, stalk: { ...cone, prefix: "stalk" } }),
  }, { en: "1:50: 40 globose cones of 22 mm hanging on stalks of 35 mm from the outer twigs; 1:100: 40 cones of 25 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: 40 kugelige Zapfen von 22 mm, die an 35 mm langen Stielen von den äusseren Zweigen hängen; 1:100: 40 Zapfen von 25 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "foliage-sun"),
  part("feathers", { en: "Feathery deciduous branchlets", de: "Gefiederte, abfallende Kurztriebe" }, "base", 20, {
    50: leaves(plant, 50, take(sides(50, 0.22, "feather"), 120, "chance", { seed: "feathers" }), { ...feather, prefix: "feather", blade: frond, count: 2, stepDeg: 180, spreadDeg: 62 }),
    100: leaves(plant, 100, take(sides(100, 0.35, "feather"), 150, "chance", { seed: "feathers" }), { ...feather, prefix: "feather", blade: frondCoarse, count: 2, stepDeg: 180, spreadDeg: 62 }),
    200: blossom(plant, 200, take(tips(plant, grown[200]), 60, "exposure"), { ...feather, prefix: "feather", form: "mass", flowerM: 0.2, lengthM: 0.36, widthM: 0.2, hang: 0 }),
  }, { en: "1:50: opposite pairs of branchlets of 10 cm with their two rows of flat needles, as sheets with the true feather outline, at 120 nodes; 1:100: 150 pairs of 16 cm with nine broad needle pairs; 1:200: one mass of 36 cm at 60 shoot ends; 1:500: the spray masses of the plant alone carry the foliage.", de: "1:50: gegenständige Paare von 10 cm langen Kurztrieben mit ihren zwei Reihen flacher Nadeln, als Blätter mit wahrem Fiederumriss, an 120 Knoten; 1:100: 150 Paare von 16 cm mit neun breiten Nadelpaaren; 1:200: eine Masse von 36 cm an 60 Triebenden; 1:500: allein die Laubmassen der Pflanze tragen das Laub." }, "foliage-sun"),
  part("litter", { en: "Fallen branchlets under the tree", de: "Abgefallene Kurztriebe unter dem Baum" }, "centre", 25, {
    50: litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 3.6, rings: 14, leafM: 0, carpet: true, thicknessM: 0.012 }),
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 4.6, rings: 9, leafM: 0, carpet: true, thicknessM: 0.02 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 4.4, rings: 6, leafM: 0, carpet: true, thicknessM: 0.04 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 4.4, rings: 1, leafM: 0, carpet: true, thicknessM: 0.1 }),
  }, { en: "A fallen branchlet of 10 by 3.5 cm lies flat and cannot be printed singly: 1:50 fourteen thin patches of the soft carpet; 1:100: nine; 1:200: six; 1:500: one disc under the crown.", de: "Ein abgefallener Kurztrieb von 10 auf 3,5 cm liegt flach und lässt sich nicht einzeln drucken: 1:50 vierzehn dünne Flecken des weichen Teppichs; 1:100: neun; 1:200: sechs; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on limbs and twigs", de: "Schnee auf Ästen und Zweigen" }, "centre", 200, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood.filter(limb), ...grown[50].filter((t) => t.order === 1), ...LOOSE[50]], depthM: 0.05, minRadiusM: 0.012 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: plant.levels[100].wood.filter(limb), depthM: 0.06, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: plant.levels[200].wood.filter(limb), depthM: 0.08, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood.filter(limb), depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "A ridge on every stretch of limb that rises less than 50 degrees: 5 cm at 1:50 (also on the first branches grown from the limbs), 6 cm at 1:100, 8 cm at 1:200, 12 cm at 1:500.", de: "Ein Grat auf jedem Astabschnitt, der flacher als 50 Grad steigt: 5 cm bei 1:50 (auch auf den ersten aus den Ästen gewachsenen Zweigen), 6 cm bei 1:100, 8 cm bei 1:200, 12 cm bei 1:500." }),
];

const both = (share: Parameters<typeof look>[0], size: Parameters<typeof look>[1], sun: Parameters<typeof look>[2], shade: Parameters<typeof look>[2] = sun) => ({ "sun-foliage": look(share, size, sun), "shade-foliage": look(share, size, shade) });
const season: Season = {
  asset: "dawn-redwood",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Bare crown grown with the season kit from the limbs of the asset into its spray masses and tuned by eye against the descriptions of Metasequoia glyptostroboides in the habitat calendar (German Wikipedia: Urweltmammutbaum; The Gymnosperm Database).", de: "Kahle Krone mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubmassen gewachsen und nach Augenmass an den Beschreibungen von Metasequoia glyptostroboides im Standortkalender abgestimmt (deutsche Wikipedia: Urweltmammutbaum; The Gymnosperm Database)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A dawn redwood (Metasequoia glyptostroboides) of 30 m: a strongly tapered trunk of reddish-brown, fibrous bark, buttressed and deeply fluted at the foot with a hollow under every lower branch, carries opposite branches in ten tiers that build a narrow cone 8.8 m across at the base and pointed at the top.", de: "Ein Urweltmammutbaum (Metasequoia glyptostroboides) von 30 m: ein stark abholziger Stamm mit rotbrauner, faseriger Borke, am Fuss mit Brettwurzeln und tiefen Kehlen und einer Höhlung unter jedem unteren Ast, trägt gegenständige Äste in zehn Etagen, die einen schmalen, unten 8,8 m breiten und oben spitzen Kegel bilden." },
  materials: [
    tint("metasequoia-twig", { en: "Reddish-brown twig", de: "Rotbrauner Zweig" }, "#8d5d45", { emissivity: 0.95 }),
    tint("metasequoia-foliage-young", { en: "Bright apple-green young needles", de: "Leuchtend apfelgrüne junge Nadeln" }, "#a3c868"),
    tint("metasequoia-foliage-late", { en: "Yellowing late-summer needles", de: "Vergilbende Spätsommernadeln" }, "#9aaa50"),
    tint("metasequoia-foliage-late-shade", { en: "Yellowing late-summer shade needles", de: "Vergilbende Schattennadeln im Spätsommer" }, "#8a9c4e"),
    tint("metasequoia-foliage-fresh", { en: "Fresh green outer sprays", de: "Frischgrüne äussere Wedel" }, "#84ad56"),
    tint("metasequoia-foliage-apricot", { en: "Apricot needles on the turn", de: "Aprikosenfarbene Nadeln im Umfärben" }, "#d9b06a"),
    tint("metasequoia-foliage-pink", { en: "Salmon pink autumn needles", de: "Lachsrosa Herbstnadeln" }, "#dd9c7c"),
    tint("metasequoia-foliage-salmon", { en: "Salmon to orange-brown autumn needles", de: "Lachsfarbene bis orangebraune Herbstnadeln" }, "#d08a60"),
    tint("metasequoia-foliage-copper", { en: "Copper autumn needles", de: "Kupferne Herbstnadeln" }, "#c46a3a"),
    tint("metasequoia-foliage-rust", { en: "Foxy red-brown last needles", de: "Fuchsrotbraune letzte Nadeln" }, "#8f5233"),
    tint("metasequoia-foliage-dry", { en: "Needles browning in drought", de: "Bei Trockenheit bräunende Nadeln" }, "#9a8a50"),
    tint("metasequoia-foliage-frost", { en: "Young needles killed by late frost", de: "Vom Spätfrost getötete junge Nadeln" }, "#8a7a4c"),
    tint("metasequoia-pollen-cone", { en: "Closed yellow-brown pollen cones", de: "Geschlossene gelbbraune Pollenzapfen" }, "#9b8752"),
    tint("metasequoia-cone-green", { en: "Green young cone", de: "Grüner junger Zapfen" }, "#7b9950"),
    tint("metasequoia-cone", { en: "Brown ripe cone", de: "Brauner reifer Zapfen" }, "#7a5a40", { emissivity: 0.95 }),
    tint("metasequoia-litter", { en: "Russet fallen branchlets", de: "Rostrote abgefallene Kurztriebe" }, "#9a5f3c"),
    tint("metasequoia-litter-old", { en: "Weathered brown litter", de: "Verwitterte braune Streu" }, "#75553d"),
    tint("metasequoia-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "metasequoia-bark": "#8a5b44", "metasequoia-wood": "#b5754d", "metasequoia-foliage-sun": "#6f9f4f", "metasequoia-foliage-shade": "#557f40" },
  tissues: [
    { id: "sun-foliage", title: { en: "Sun sprays", de: "Sonnenlaub" }, materials: ["metasequoia-foliage-sun"], pivot: "base" },
    { id: "shade-foliage", title: { en: "Shade sprays", de: "Schattenlaub" }, materials: ["metasequoia-foliage-shade"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", both(0, 1, undefined), { twigs: look(1), "loose-branches": look(1), "pollen-tassels": look(1), cones: look([1, 0.6]), litter: look([1, 0.3], [1, 0.8], ["metasequoia-litter", "metasequoia-litter-old"]) }, { en: "Bare: opposite reddish-brown twigs, hanging tassels of closed pollen cones on the upper shoots, round cones on stalks.", de: "Kahl: gegenständige rotbraune Zweige, hängende Quasten geschlossener Pollenzapfen an den oberen Trieben, runde Zapfen an Stielen." }),
    stage(plant, "leafing-out", both([0, 0, 0.35, 0.75, 1], 1, "metasequoia-foliage-young"), { twigs: look(1), "loose-branches": look(1), "pollen-tassels": look([1, 0.4, 0]), cones: look([0.6, 0]), litter: look([0.3, 0], 0.8, "metasequoia-litter-old"), sprays: look([0.4, 1, 1, 1, 1], [0.2, 0.4, 0.75, 1, 1], "metasequoia-foliage-young"), feathers: look([0.3, 1, 1], [0.3, 1, 1]) }, { en: "Apple-green tufts break along the twigs and lengthen into feathers; the structure shows through until the sprays close about the limbs.", de: "Entlang der Zweige brechen apfelgrüne Büschel auf und strecken sich zu Fiedern; das Gerüst bleibt sichtbar, bis sich das Laub um die Äste schliesst." }),
    stage(plant, "full-leaf", both(1, 1, ["metasequoia-foliage-young", "metasequoia-foliage-late"], ["metasequoia-foliage-young", "metasequoia-foliage-late-shade"]), { twigs: look(1), "loose-branches": look(1), sprays: look(1, 1, ["metasequoia-foliage-young", "metasequoia-foliage-late"]), feathers: look(1, 1, ["metasequoia-foliage-young", "metasequoia-foliage-fresh"]), cones: look([0, 1], [0.5, 1], "metasequoia-cone-green") }, { en: "The summer cone: full, soft, fresh to mid green sprays; green cones swell.", de: "Der Sommerkegel: volles, weiches, frisch- bis mittelgrünes Laub; grüne Zapfen schwellen." }),
    stage(plant, "autumn-colour", both(1, 1, ["metasequoia-foliage-late", "metasequoia-foliage-apricot", "metasequoia-foliage-pink", "metasequoia-foliage-salmon", "metasequoia-foliage-copper"], ["metasequoia-foliage-late-shade", "metasequoia-foliage-late", "metasequoia-foliage-apricot", "metasequoia-foliage-pink", "metasequoia-foliage-salmon"]), { twigs: look(1), "loose-branches": look(1), sprays: look(1, 1, ["metasequoia-foliage-late", "metasequoia-foliage-apricot", "metasequoia-foliage-salmon", "metasequoia-foliage-copper", "metasequoia-foliage-copper"]), feathers: look(1, 1, ["metasequoia-foliage-fresh", "metasequoia-foliage-apricot", "metasequoia-foliage-pink", "metasequoia-foliage-pink"]), cones: look(1, 1, ["metasequoia-cone-green", "metasequoia-cone"]) }, { en: "The crown turns salmon pink at the outer sprays, then copper from the top down; the cones brown.", de: "Die Krone färbt sich an den äusseren Wedeln lachsrosa, dann vom Wipfel her kupfern; die Zapfen bräunen." }),
    stage(plant, "leaf-fall", both([1, 0.7, 0.3, 0.05, 0], 1, ["metasequoia-foliage-copper", "metasequoia-foliage-rust"], ["metasequoia-foliage-salmon", "metasequoia-foliage-copper", "metasequoia-foliage-rust"]), { twigs: look(1), "loose-branches": look(1), sprays: look([1, 0.85, 0.55, 0.2, 0], 1, ["metasequoia-foliage-copper", "metasequoia-foliage-rust"]), feathers: look([1, 0.7, 0.3, 0], 1, ["metasequoia-foliage-pink", "metasequoia-foliage-salmon", "metasequoia-foliage-copper", "metasequoia-foliage-rust"]), cones: look(1), litter: look([0, 0.6, 1, 1], [0.5, 1, 1, 1]), "pollen-tassels": look([0, 0, 1], [0.5, 1]) }, { en: "Whole branchlets drop: a thinning rust-brown crown over a russet carpet; the pollen tassels of next spring appear.", de: "Ganze Kurztriebe fallen: eine sich lichtende rostbraune Krone über einem rostroten Teppich; die Pollenquasten des nächsten Frühjahrs erscheinen." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches.", de: "Schneegrate auf Ästen und Zweigen." } },
    drought: { tissues: { "sun-foliage": { share: 1, size: 1, material: "metasequoia-foliage-dry" }, "shade-foliage": { share: 1, size: 1, material: "metasequoia-foliage-dry" } }, parts: [], notes: { en: "The moisture-loving tree browns and sheds branchlets early, from the inside.", de: "Der feuchtigkeitsliebende Baum bräunt und wirft Kurztriebe früh ab, von innen her." } },
    frost: { tissues: { "sun-foliage": { share: 1, size: 1, material: "metasequoia-foliage-frost" }, "shade-foliage": { share: 1, size: 1, material: "metasequoia-foliage-frost" } }, parts: [], notes: { en: "A late frost kills the early soft shoots; the tree leafs out again.", de: "Spätfrost tötet den frühen weichen Austrieb; der Baum treibt erneut aus." } },
  },
  swatches: swatches({ "metasequoia-bark": "brown", "metasequoia-wood": "brown", "metasequoia-foliage-sun": "green", "metasequoia-foliage-shade": "green", "metasequoia-twig": "brown", "metasequoia-foliage-young": "fresh", "metasequoia-foliage-late": "green", "metasequoia-foliage-late-shade": "green", "metasequoia-foliage-copper": "red", "metasequoia-foliage-fresh": "fresh", "metasequoia-foliage-pink": "pink", "metasequoia-foliage-apricot": "yellow", "metasequoia-foliage-salmon": "red", "metasequoia-foliage-rust": "brown", "metasequoia-foliage-dry": "yellow", "metasequoia-foliage-frost": "dark", "metasequoia-pollen-cone": "yellow", "metasequoia-cone-green": "fresh", "metasequoia-cone": "dark", "metasequoia-litter": "brown", "metasequoia-litter-old": "dark", "metasequoia-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

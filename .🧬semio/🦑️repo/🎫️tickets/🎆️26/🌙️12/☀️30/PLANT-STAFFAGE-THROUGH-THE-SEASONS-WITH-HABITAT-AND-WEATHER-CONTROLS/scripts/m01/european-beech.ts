/** 🌳️ The seasons of the European beech (Fagus sylvatica): `node european-beech.ts [out.json]` writes `🗂️catalog/🌳️vegetation/european-beech/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m01.md`: smooth silver-grey limbs that run out into long, slender, sweeping shoots, the lower ones sagging with lifted ends, the upper ones steeply ascending; flat herringbone sprays of thin side shoots; long spindle-shaped copper-brown buds; tan dead leaves kept on the low branches; leaves flushing from the low crown upwards and colouring from the top and outside inwards.
 *
 * The asset carries every leaf cluster on a straight stick of even thickness. Each stick is replaced by one swept, tapered shoot on the same course that runs on to the far side of its cluster, and the sprays are grown from these shoots into the clusters.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — centre lines of the polyhedron limbs, swatches
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { writeSeason, add, along, blossom, buds, catkins, outward, local, census, cross, depthIn, DOWN, exit, fruit, grow, leaves, len, litter, look, mul, nodes, outline, part, readPlant, rnd, SCALES, smooth, snow, square, stage, sub, sway, take, tint, tips, twigSolids, unit, UP, type Habit, type Plant, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";
import { carriers, drifts, looks, rooted, withStyles, zoned } from "../f01/lib.ts";
import { kept, swatchesFor, tubed } from "./lib.ts";

const plant = tubed(readPlant("european-beech"));
const isStick = (w: { readonly id: string }): boolean => w.id.startsWith("tw-");
const limbsOf = (s: Scale): Wood[] => plant.levels[s].wood.filter((w) => !isStick(w));

/** 🌿️ The long shoots of the beech at a scale: one for every stick of the asset (a stick that stands or hangs nearly plumb leans outwards by up to half its length, so that no shoot is a post), from the limb it leaves (its foot set back along that limb by up to 1.6 m, so that the shoots of a limb end do not leave from one point) to the far side of its leaf cluster, sagging where it runs level, lifted at the end, tapering from at most 0.62 of the limb to `tipRadiusM`. */
function longShoots(scale: Scale, tipRadiusM: number): Twig[] {
  const level = plant.levels[scale];
  const hosts = limbsOf(scale).flatMap((w) => w.path.map((p, i) => ({ p, r: w.radii[i]!, w, s: w.path.slice(1, i + 1).reduce((sum, q, j) => sum + len(sub(q, w.path[j]!)), 0) })));
  const nearest = (p: Vec) => hosts.reduce((best, h) => (len(sub(h.p, p)) < len(sub(best.p, p)) ? h : best), hosts[0]!);
  return level.wood.filter(isStick).map((w): Twig => {
    const ends = [w.path[0]!, w.path.at(-1)!] as const;
    const [foot, b] = len(sub(nearest(ends[0]).p, ends[0])) <= len(sub(nearest(ends[1]).p, ends[1])) ? [ends[0], ends[1]] : [ends[1], ends[0]];
    const key = `shoot/${w.id}`;
    const end0 = nearest(foot);
    const back = along(end0.w.path, end0.w.radii, Math.max(Math.min(end0.s, 0.3), end0.s - 1.6 * rnd(`${key}/back`) ** 1.5));
    const [a, host] = len(sub(end0.p, foot)) < 0.25 && len(sub(b, back.p)) > 1 ? [back.p, { p: back.p, r: back.r }] : [foot, end0];
    const d = unit(sub(b, a));
    const more = Math.max(0, ...level.masses.filter((m) => depthIn(m, b) < 1).map((m) => exit(m, b, d, 0.86)));
    const steep = Math.max(0, Math.abs(d[1]) - 0.75) / 0.25;
    const end = add(add(b, mul(d, Math.min(more, 1.4))), mul(outward(plant, b), steep * 0.55 * len(sub(b, a))));
    const length = len(sub(end, a));
    const level01 = 1 - Math.abs(d[1]);
    const sag = square(d, DOWN);
    const side = unit(cross(d, UP));
    const amounts = { sag: level01 * (0.035 + 0.05 * rnd(`${key}/sag`)), bow: (0.05 + 0.06 * Math.abs(d[1])) * sway(`${key}/bow`), lift: 0.03 + 0.05 * level01 * rnd(`${key}/lift`), wave: 0.02 * sway(`${key}/wave`) };
    const points = [0, 0.2, 0.4, 0.6, 0.8, 1].map((t) => add(add(add(add(a, mul(sub(end, a), t)), mul(sag, length * amounts.sag * Math.sin(Math.PI * t))), mul(side, length * (amounts.bow * Math.sin(Math.PI * t) + amounts.wave * Math.sin(3 * Math.PI * t)))), mul(UP, length * amounts.lift * t ** 3)));
    const base = Math.max(tipRadiusM * 1.6, Math.min(host.r * 0.62, length / 80, 0.03));
    const curve = smooth(points, points.map((_, i) => base + (tipRadiusM - base) * (i / 5) ** 0.75), 7);
    return { key, bone: w.bone, order: 1, path: curve.path, radii: curve.values, lengthM: curve.path.slice(1).reduce((sum, p, i) => sum + len(sub(p, curve.path[i]!)), 0) };
  });
}

const tipRadius: Record<Scale, number> = { 50: 0.005, 100: 0.01, 200: 0.02, 500: 0.05 };
const swung = Object.fromEntries(SCALES.map((s) => [s, longShoots(s, tipRadius[s])])) as unknown as Record<Scale, Twig[]>;
const shoots = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, [...swung[s], ...carriers(plant, s, [...limbsOf(s), ...swung[s]], { seed: "beech-carrier", deeper: 0.36, tipRadiusM: tipRadius[s] })])])) as unknown as Record<Scale, Twig[]>;

/** 🌲️ The plant with its long shoots as wood, so that the sprays grow from them. */
const shot = (s: Scale): Plant => ({ ...plant, levels: { ...plant.levels, [s]: { ...plant.levels[s], wood: [...limbsOf(s), ...shoots[s].map((t): Wood => ({ id: t.key, bone: t.bone, material: "beech-bark-young", path: t.path, radii: t.radii }))] } } });
const spray: Habit = { seed: "beech-spray", spacingM: 0.6, stepM: 0.18, killM: 0.45, inertia: 0.72, light: 0.03, hostRadiusM: 0.05, tipRadiusM: 0.005, maxLengthM: 1.7, reachM: 0.95, coneDeg: 62, forkDeg: 46, turnDeg: 20, slender: 60, lateralShare: 0.6, tip: "upturned", tipLift: 0.05, tipShare: 0.3, lofts: 250, minLengthM: 0.45 };
const fromShoots = { from: (w: Wood): boolean => w.id.startsWith("shoot/") };
const sprayOf: Record<Scale, Habit | undefined> = { 50: spray, 100: { ...spray, spacingM: 0.8, stepM: 0.25, killM: 0.62, tipRadiusM: 0.01, lofts: 110, minLengthM: 0.5 }, 200: undefined, 500: undefined };
const sprays = Object.fromEntries(SCALES.map((s) => [s, sprayOf[s] === undefined ? [] : kept(`beech-sprays-${s}`, [sprayOf[s], shoots[s].map((t) => [t.path[0], t.path.at(-1)])], () => grow(shot(s), s, sprayOf[s]!, fromShoots))])) as unknown as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...shoots[s], ...sprays[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "beech-bark-young", tone: 0.5 };
const copper = { material: "beech-bud", tone: 0.34 };
const tan = { material: "beech-leaf-kept", tone: 0.6 };
const fresh = { material: "beech-leaf-unfolding", tone: 0.8 };
const tassel = { material: "beech-tassel", tone: 0.74 };
const husk = { material: "beech-cupule", tone: 0.4 };
const fallen = { material: "beech-litter", tone: 0.5 };
const white = { material: "beech-snow", tone: 0.96 };

/** 🌰️ The buds of the beech at their true size: a spindle of `lengthM` that tapers from `radiusM` to a point and stands off the twig as the place points; thinner than the printable feature, so declared slender and drawn as a fine line. */
const spindles = (sites: readonly Site[], dress: { readonly material: string; readonly tone: number; readonly prefix: string }, lengthM: number, radiusM: number): VolumeSolid[] => sites.map((site, i) => {
  const at = (p: Vec) => local(plant.frames[site.bone]!, p).map((x) => Math.round(x * 1e4) / 1e4) as unknown as [number, number, number];
  return { id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: dress.material, role: "body", tone: dress.tone, slender: true, kind: "capsule", p0: at(sub(site.p, mul(site.axis, 0.004))), p1: at(add(site.p, mul(site.out, lengthM))), r0: radiusM, r1: Math.round(radiusM * 4000) / 10000 } as VolumeSolid;
});

const low = (sites: readonly Site[], belowM: number): Site[] => sites.filter((s) => s.p[1] < belowM);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "distichous", angleDeg: 48, lastM, from: 0.25, to: 0.95 });
const onShoots = (s: Scale, everyM: number, lastM: number) => nodes(plant, shoots[s], { everyM, phyllotaxis: "distichous", angleDeg: 48, lastM, from: 0.3, to: 0.97 });
const keptLeaf = outline({ kind: "simple", lengthM: 0.085, widthM: 0.055, pointed: 0.35 });
const keptLeafCoarse = outline({ kind: "simple", lengthM: 0.13, widthM: 0.085, pointed: 0.35 });
const youngLeaf = outline({ kind: "simple", lengthM: 0.06, widthM: 0.038, pointed: 0.4 });
const youngLeafCoarse = outline({ kind: "simple", lengthM: 0.09, widthM: 0.055, pointed: 0.4 });
const mass = (s: Scale, sites: readonly Site[], dress: { material: string; tone: number }, prefix: string, sizeM: number, hang = 0.2) => blossom(plant, s, sites, { ...dress, prefix, form: "mass", flowerM: sizeM * 0.7, lengthM: sizeM, widthM: sizeM * 0.7, hang });

const tuftSites = { 50: take(onShoots(50, 0.3, 2.6), 230, "chance", { seed: "tuft" }), 100: take(onShoots(100, 0.45, 2.6), 130, "chance", { seed: "tuft" }) };

const parts = [
  part("shoots", { en: "Long sweeping shoots that carry the leaf clusters", de: "Lange, geschwungene Triebe, die die Laubbüschel tragen" }, "base", 620, {
    50: twigSolids(plant, shoots[50], { ...wood, prefix: "shoot" }),
    100: twigSolids(plant, shoots[100], { ...wood, prefix: "shoot" }),
    200: twigSolids(plant, shoots[200], { ...wood, prefix: "shoot" }),
    500: twigSolids(plant, shoots[500], { ...wood, prefix: "shoot" }),
  }, { en: "Every scale: one tapered shoot for each straight stick of the asset, on its course and on to the far side of its leaf cluster, so the bare crown keeps the leafed outline. 1:50: ends of 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm.", de: "Jeder Maßstab: ein verjüngter Trieb für jeden geraden Stecken des Assets, auf dessen Verlauf und weiter bis zur fernen Seite seines Laubbüschels, sodass die kahle Krone den belaubten Umriss behält. 1:50: Enden von 10 mm; 1:100: 20 mm; 1:200: 40 mm; 1:500: 100 mm." }, "limb-bark"),
  part("sprays", { en: "Flat herringbone sprays of thin side shoots", de: "Flache, fischgrätartige Fächer dünner Seitentriebe" }, "base", 90, {
    50: twigSolids(plant, sprays[50], { ...wood, prefix: "spray" }),
    100: twigSolids(plant, sprays[100], { ...wood, prefix: "spray" }),
  }, { en: "1:50: 250 side shoots of up to 1.7 m with ends of 10 mm, grown from the long shoots into the leaf clusters; 1:100: 110 at 20 mm; 1:200 and 1:500: the long shoots alone, side shoots would merge into a tone.", de: "1:50: 250 Seitentriebe bis 1,7 m mit Enden von 10 mm, aus den Langtrieben in die Laubbüschel gewachsen; 1:100: 110 mit 20 mm; 1:200 und 1:500: nur die Langtriebe, Seitentriebe würden zu einem Ton verschmelzen." }, "limb-bark"),
  part("buds", { en: "Long, spindle-shaped, copper-brown buds", de: "Lange, spindelförmige, kupferbraune Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(tips(plant, twigs[50]), 170, "chance", { least: 0.2, seed: "bud" }), { ...copper, prefix: "bud", lengthM: 0.034, widthM: 0.0105, pressed: 0.15 }),
  }, { en: "1:50: the end bud of 170 shoots as a spindle of 34 by 10.5 mm standing off the twig (true size 20 by 3 mm, widened to the printable feature and lengthened with it so that it stays a spindle); coarser scales: the buds lie below the printable feature and the colour of the shoots carries the haze of the swelling buds.", de: "1:50: die Endknospe von 170 Trieben als abstehende Spindel von 34 auf 10,5 mm (wahre Größe 20 auf 3 mm, auf die druckbare Größe verbreitert und mit ihr verlängert, damit sie eine Spindel bleibt); gröbere Maßstäbe: die Knospen liegen unter der druckbaren Größe, die Farbe der Triebe trägt den Schimmer der schwellenden Knospen." }),
  part("kept-leaves", { en: "Dry tan leaves kept on the low branches", de: "Trockenes, lohfarbenes Laub, das an den unteren Ästen bleibt" }, "base", 4, {
    50: leaves(plant, 50, take(low(sides(50, 0.3, 1.6), 7.2), 80, "chance", { seed: "kept" }), { ...tan, prefix: "kept", blade: keptLeaf, count: 3, spreadDeg: 55, droop: 0.45 }),
    100: leaves(plant, 100, take(low(sides(100, 0.45, 1.6), 7.2), 70, "chance", { seed: "kept" }), { ...tan, prefix: "kept", blade: keptLeafCoarse, count: 2, spreadDeg: 55, droop: 0.45 }),
    200: mass(200, take(low(tips(plant, shoots[200]), 7), 34, "chance", { seed: "kept" }), tan, "kept", 0.34),
    500: mass(500, take(low(tips(plant, shoots[500]), 7), 12, "chance", { seed: "kept" }), tan, "kept", 0.6),
  }, { en: "1:50: three curled leaves of 8.5 cm at 80 nodes of the shoots below 7 m; 1:100: two leaves drawn 13 cm at 70 nodes; 1:200: 34 loose masses of 34 cm at low shoot ends; 1:500: 12 masses of 60 cm, the tan veil of the skirt.", de: "1:50: drei eingerollte Blätter von 8,5 cm an 80 Knoten der Triebe unter 7 m; 1:100: zwei Blätter, 13 cm gezeichnet, an 70 Knoten; 1:200: 34 lockere Massen von 34 cm an tiefen Triebenden; 1:500: 12 Massen von 60 cm, der lohfarbene Schleier der Schleppe." }, "leaf-sun"),
  part("leaf-tufts", { en: "Soft pleated young leaves at the shoot ends", de: "Weiche, gefaltete junge Blätter an den Triebenden" }, "base", 12, {
    50: [...blossom(plant, 50, tuftSites[50], { ...fresh, prefix: "veil", form: "mass", flowerM: 0.45, lengthM: 0.9, widthM: 0.45, hang: 0.3 }), ...leaves(plant, 50, tuftSites[50], { ...fresh, prefix: "tuft", blade: youngLeaf, count: 5, spreadDeg: 58, droop: 0.35 })],
    100: [...mass(100, tuftSites[100], fresh, "veil", 0.46, 0.45), ...leaves(plant, 100, tuftSites[100], { ...fresh, prefix: "tuft", blade: youngLeafCoarse, count: 3, spreadDeg: 58, droop: 0.35 })],
    200: mass(200, take(onShoots(200, 0.6, 2.6), 200, "chance", { seed: "tuft" }), fresh, "tuft", 0.6, 0.3),
    500: mass(500, take(onShoots(500, 0.9, 3), 160, "chance", { seed: "tuft" }), fresh, "tuft", 1, 0.3),
  }, { en: "1:50: at 230 nodes along the outer long shoots a drooping veil of 90 by 45 cm, the limp leaves of one flat side spray, with five leaves of 6 cm drawn out of it (one organ); 1:100: 130 veils of 46 cm with three leaves drawn 9 cm; 1:200: 200 masses of 60 cm along the long shoots; 1:500: 160 masses of 1 m, the pale veil over the bare wood.", de: "1:50: an 230 Knoten der äußeren Langtriebe ein hängender Schleier von 90 auf 45 cm, das schlaffe Laub eines flachen Seitenfächers, aus dem fünf Blätter von 6 cm herausgezeichnet sind (ein Organ); 1:100: 130 Schleier von 46 cm mit drei Blättern, 9 cm gezeichnet; 1:200: 200 Massen von 60 cm entlang der Langtriebe; 1:500: 160 Massen von 1 m, der helle Schleier über dem kahlen Holz." }, "leaf-sun"),
  part("tassels", { en: "Long-stalked yellowish tassels of male flowers", de: "Lang gestielte, gelbliche Büschel männlicher Blüten" }, "base", 2, {
    50: catkins(plant, 50, take(onShoots(50, 0.22, 1.2), 90, "chance", { least: 0.3, seed: "tassel" }), { ...tassel, prefix: "tassel", lengthM: 0.05, widthM: 0.014, count: 3, hang: 0.95, fanDeg: 24 }),
    100: mass(100, take(onShoots(100, 0.3, 1.2), 60, "chance", { least: 0.3, seed: "tassel" }), tassel, "tassel", 0.06, 1),
  }, { en: "1:50: three hanging tassels of 5 cm by 14 mm at 90 nodes of the young shoots; 1:100: 60 hanging masses of 6 cm; 1:200 and 1:500: inconspicuous, below the printable feature.", de: "1:50: drei hängende Büschel von 5 cm auf 14 mm an 90 Knoten der jungen Triebe; 1:100: 60 hängende Massen von 6 cm; 1:200 und 1:500: unscheinbar, unter der druckbaren Größe." }, "leaf-sun"),
  part("cupules", { en: "Bristly cupules with the beechnuts", de: "Borstige Fruchtbecher mit den Bucheckern" }, "base", 9, {
    50: fruit(plant, 50, take(onShoots(50, 0.25, 1.2), 110, "chance", { least: 0.35, seed: "cupule" }), { ...husk, prefix: "cupule", form: "mass", sizeM: 0.04, widthM: 0.032, stalkM: 0, hang: 0.1 }),
    100: fruit(plant, 100, take(onShoots(100, 0.35, 1.2), 60, "chance", { least: 0.35, seed: "cupule" }), { ...husk, prefix: "cupule", form: "mass", sizeM: 0.034, widthM: 0.026, stalkM: 0, hang: 0.1 }),
  }, { en: "1:50: 110 upright cupules on the outer long shoots, drawn 40 by 32 mm with their bristles (true body 20 to 25 mm), one solid each (the four valves open below 0.2 mm on paper); 1:100: 60, drawn 34 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: 110 aufrechte Fruchtbecher an den äußeren Langtrieben, mit ihren Borsten 40 auf 32 mm gezeichnet (wahrer Körper 20 bis 25 mm), je ein Körper (die vier Klappen öffnen sich unter 0,2 mm auf dem Papier); 1:100: 60, 34 mm gezeichnet; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("litter", { en: "Carpet of fallen copper leaves", de: "Teppich aus kupferfarbenem Falllaub" }, "centre", 60, {
    50: [...litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 11, rings: 30, leafM: 0.08, widthM: 0.05, density: 0.55 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 10, count: 44, sizeM: 1.3, heightM: 0.08 })],
    100: [...litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 11, rings: 20, leafM: 0.12, widthM: 0.075, density: 0.45 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 10, count: 30, sizeM: 1.4, heightM: 0.09 })],
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 9.6, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 10, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 90 groups of leaves of 8 by 5 cm out to the drip line and 44 drifts up to 1.3 m across and 8 cm high, the thick carpet as the elevations see it; 1:100: 60 groups, the leaves drawn 12 cm, and 30 drifts; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 90 Gruppen aus Blättern von 8 auf 5 cm bis zur Kronentraufe und 44 bis 1,3 m breite, 8 cm hohe Laubwehen, der dicke Teppich, wie ihn die Ansichten sehen; 1:100: 60 Gruppen, die Blätter 12 cm gezeichnet, und 30 Laubwehen; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 420, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbsOf(50), ...shoots[50]], depthM: 0.05, minRadiusM: 0.02 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbsOf(100), ...shoots[100]], depthM: 0.06, minRadiusM: 0.022 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: limbsOf(200), depthM: 0.08, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbsOf(500), depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and long shoot from 4 cm thick that rises less than 50 degrees; 1:100: the same at 6 cm; 1:200: on limbs from 6 cm; 1:500: on limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Langtrieb ab 4 cm Dicke, der flacher als 50 Grad steigt; 1:100: dasselbe mit 6 cm; 1:200: auf Ästen ab 6 cm; 1:500: auf Ästen ab 12 cm." }),
];

const shells = [{ id: "rim", title: { en: "outermost and top", de: "ganz außen und oben" }, share: 0.25 }, { id: "outer", title: { en: "outer crown", de: "äußere Krone" }, share: 0.25 }, { id: "middle", title: { en: "middle crown", de: "mittlere Krone" }, share: 0.25 }, { id: "inner", title: { en: "inner and low", de: "innen und unten" }, share: 0.25 }];
const leafy = [...withStyles(plant, zoned(plant, { id: "leaves", title: { en: "Sun leaf clusters", de: "Sonnenlaub-Büschel" }, material: "beech-leaf-sun" }, shells, 0.3), ["leaves-rim", "leaves-outer", "leaves-middle", "leaves-inner"]), { id: "leaves-shade", title: { en: "Shade leaf clusters of the interior", de: "Schattenlaub-Büschel im Kroneninnern" }, materials: ["beech-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" as const }];
const sticks = { sticks: look(0) };
const bare = { ...looks(leafy, () => look(0)), ...sticks };
const summer = (id: string): string => (id === "leaves-shade" ? "beech-leaf-shade" : "beech-leaf-sun");
type Zone = "leaves-rim" | "leaves-outer" | "leaves-middle" | "leaves-inner" | "leaves-shade";
const closing: Record<Zone, readonly number[]> = { "leaves-inner": [0, 1, 1, 1, 1], "leaves-shade": [0, 0.8, 1, 1, 1], "leaves-middle": [0, 0.7, 1, 1, 1], "leaves-outer": [0, 0.4, 1, 1, 1], "leaves-rim": [0, 0.2, 0.8, 1, 1] };
const ripe: Record<Zone, string> = { "leaves-rim": "beech-leaf-late", "leaves-outer": "beech-leaf-late", "leaves-middle": "beech-leaf-late", "leaves-inner": "beech-leaf-late", "leaves-shade": "beech-leaf-late" };
const L = "beech-leaf-late", T = "beech-leaf-turning", Y = "beech-leaf-yellow", O = "beech-leaf-orange", C = "beech-leaf-copper", R = "beech-leaf-russet";
/** 🍂️ The colour course of each shell through `autumn-colour` (green, yellow-green, golden yellow, orange, copper): the rim runs through all of it, every shell further in starts later and stops earlier. */
const turn: Record<Zone, readonly string[]> = { "leaves-rim": [L, T, Y, O, C], "leaves-outer": [L, T, Y, Y, O], "leaves-middle": [L, L, T, Y], "leaves-inner": [L, L, L, T], "leaves-shade": [L, L, T, Y] };
/** 🍁️ The same course carried on through `leaf-fall`, to copper and russet. */
const drop: Record<Zone, readonly string[]> = { "leaves-rim": [C, R], "leaves-outer": [O, C, R], "leaves-middle": [Y, O, C], "leaves-inner": [T, Y, O, C], "leaves-shade": [Y, O, C] };
const thinning: Record<Zone, number> = { "leaves-rim": 0.8, "leaves-outer": 0.95, "leaves-middle": 1, "leaves-inner": 1, "leaves-shade": 1 };
const falling: Record<Zone, readonly number[]> = { "leaves-rim": [0.8, 0.2, 0, 0], "leaves-outer": [0.95, 0.5, 0.1, 0], "leaves-middle": [1, 0.7, 0.2, 0], "leaves-inner": [1, 0.85, 0.35, 0], "leaves-shade": [1, 0.7, 0.25, 0] };
const z = (id: string): Zone => id as Zone;

const season: Season = {
  asset: "european-beech",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots drawn on the course of the asset's own sticks, sprays grown with the season kit into its leaf clusters; organs and colours tuned by eye against descriptions of Fagus sylvatica through the year (sources in the ticket report of modeller m01).", de: "Triebe auf dem Verlauf der Stecken des Assets gezeichnet, Fächer mit dem Jahreszeiten-Baukasten in seine Laubbüschel gewachsen; Organe und Farben nach Augenmaß an Beschreibungen von Fagus sylvatica im Jahreslauf abgestimmt (Quellen im Ticketbericht von Modellierer m01)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, gale: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("beech-twig-swell", { en: "Shoots under the red-brown haze of swelling buds", de: "Triebe im rotbraunen Schimmer schwellender Knospen" }, "#8a6a55"),
    tint("beech-bud", { en: "Copper-brown bud scales", de: "Kupferbraune Knospenschuppen" }, "#7c4f31"),
    tint("beech-bud-open", { en: "Loosened pale brown bud scales", de: "Gelockerte, hellbraune Knospenschuppen" }, "#a3774c"),
    tint("beech-leaf-unfolding", { en: "Unfolding silky pale green leaves", de: "Sich entfaltende, seidig hellgrüne Blätter" }, "#b7cf78"),
    tint("beech-leaf-may", { en: "Fresh light green May leaves", de: "Frisches, hellgrünes Mailaub" }, "#8fbb52"),
    tint("beech-leaf-late", { en: "Dull late-summer leaves", de: "Stumpfes Spätsommerlaub" }, "#4f6b31"),
    tint("beech-leaf-turning", { en: "Leaves turning yellow-green", de: "Gelbgrün umfärbendes Laub" }, "#a3b041"),
    tint("beech-leaf-yellow", { en: "Golden yellow autumn leaves", de: "Goldgelbes Herbstlaub" }, "#d3ac36"),
    tint("beech-leaf-orange", { en: "Orange autumn leaves", de: "Oranges Herbstlaub" }, "#c27f32"),
    tint("beech-leaf-copper", { en: "Glowing copper-brown autumn leaves", de: "Leuchtend kupferbraunes Herbstlaub" }, "#a55f2c"),
    tint("beech-leaf-russet", { en: "Russet leaves about to fall", de: "Rostbraunes Laub kurz vor dem Fall" }, "#8e4f29"),
    tint("beech-leaf-kept", { en: "Dry tan leaves kept over winter", de: "Trockenes, lohfarbenes Winterlaub" }, "#b58a58"),
    tint("beech-leaf-dry", { en: "Leaves scorched by drought", de: "Von Trockenheit versengtes Laub" }, "#9b8648"),
    tint("beech-leaf-frost", { en: "Young leaves browned by late frost", de: "Vom Spätfrost gebräuntes junges Laub" }, "#7a6238"),
    tint("beech-tassel", { en: "Yellowish male flower tassels", de: "Gelbliche männliche Blütenbüschel" }, "#c9be76"),
    tint("beech-tassel-spent", { en: "Spent brownish tassels", de: "Verblühte, bräunliche Büschel" }, "#9c8552"),
    tint("beech-cupule-green", { en: "Green bristly cupules", de: "Grüne, borstige Fruchtbecher" }, "#7f9a52"),
    tint("beech-cupule", { en: "Brown woody cupules", de: "Braune, holzige Fruchtbecher" }, "#6d4b31"),
    tint("beech-litter", { en: "Fallen copper-brown leaves", de: "Kupferbraunes Falllaub" }, "#9b5f34"),
    tint("beech-litter-old", { en: "Bleached leaf litter of last year", de: "Ausgebleichte Laubstreu des Vorjahres" }, "#a58563"),
    tint("beech-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "beech-bark": "#9c9e98", "beech-bark-young": "#8b8880", "beech-wood": "#d8c4a2", "beech-leaf-sun": "#3f6b2f", "beech-leaf-shade": "#35592d" },
  tissues: [
    ...leafy,
    { id: "sticks", title: { en: "Straight sticks into the leaf clusters, replaced by the long shoots", de: "Gerade Stecken in die Laubbüschel, durch die Langtriebe ersetzt" }, materials: ["beech-bark-young"], ids: ["tw-"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { shoots: look(1), sprays: look(1), buds: look(1), "kept-leaves": look([1, 0.85]), cupules: look([0.35, 0.2], 1, "beech-cupule"), litter: look([1, 0.75], 1, ["beech-litter", "beech-litter-old"]) }, { en: "Bare: smooth grey limbs, long sweeping shoots with flat sprays and slender copper buds; tan leaves rustle on the low branches, empty cupules hang on.", de: "Kahl: glatte graue Äste, lange geschwungene Triebe mit flachen Fächern und schlanken Kupferknospen; an den unteren Ästen raschelt lohfarbenes Laub, leere Fruchtbecher bleiben hängen." }),
    stage(plant, "bud-swell", bare, { shoots: look(1, 1, ["beech-bark-young", "beech-twig-swell"]), sprays: look(1, 1, ["beech-bark-young", "beech-twig-swell"]), buds: look(1, [1, 1.45], ["beech-bud", "beech-bud-open"]), "kept-leaves": look([0.85, 0.55]), cupules: look([0.2, 0.1], 1, "beech-cupule"), litter: look([0.75, 0.6], 1, "beech-litter-old") }, { en: "The buds lengthen and loosen; the fine twigs take a warm red-brown haze.", de: "Die Knospen strecken und lockern sich; das feine Geäst bekommt einen warmen rotbraunen Schimmer." }),
    stage(plant, "leaf-out", bare, { shoots: look(1, 1, ["beech-twig-swell", "beech-bark-young"]), sprays: look(1, 1, ["beech-twig-swell", "beech-bark-young"]), buds: look([1, 0, 0], 1.45, "beech-bud-open"), "kept-leaves": look([0.55, 0, 0]), cupules: look([0.1, 0], 1, "beech-cupule"), "leaf-tufts": look([0, 1, 1], [0.4, 0.8, 1], ["beech-leaf-unfolding", "beech-leaf-may"]), tassels: look([0, 0.8], [0.3, 0.7]), litter: look([0.6, 0.45], 1, "beech-litter-old") }, { en: "Within days: limp, silky, pale green leaves hang along every shoot like a veil, the limbs still showing through; the last dry leaves are pushed off.", de: "Binnen Tagen: schlaffe, seidige, hellgrüne Blätter hängen wie ein Schleier an jedem Trieb, das Geäst scheint noch durch; das letzte dürre Laub wird abgestoßen." }),
    stage(plant, "flowering", { ...looks(leafy, (id) => look(closing[z(id)], [0.45, 0.65, 0.85, 0.95, 0.95], "beech-leaf-may")), ...sticks }, { shoots: look(1), sprays: look([1, 1, 1, 1, 0.15]), "leaf-tufts": look([1, 0.6, 0], 1, "beech-leaf-may"), tassels: look([0.8, 0.3, 0], [0.7, 1], ["beech-tassel", "beech-tassel-spent"]), litter: look([0.45, 0.3], 1, "beech-litter-old") }, { en: "The leaf clusters fill out from the inside and the crown closes in light green; yellowish tassels hang among the young leaves and soon drop.", de: "Die Laubbüschel wachsen von innen her aus und die Krone schließt sich hellgrün; gelbliche Büschel hängen zwischen dem jungen Laub und fallen bald ab." }),
    stage(plant, "full-leaf", { ...looks(leafy, (id) => look(1, [0.95, 1], ["beech-leaf-may", summer(id)])), ...sticks }, { shoots: look(1), sprays: look(0.15), cupules: look([0, 1], [0.4, 1], "beech-cupule-green"), litter: look([0.3, 0.15], 1, "beech-litter-old") }, { en: "The authored summer crown: a dense, dark, glossy dome; green bristly cupules swell on the outer shoots.", de: "Die gezeichnete Sommerkrone: eine dichte, dunkle, glänzende Kuppel; an den äußeren Trieben schwellen grüne, borstige Fruchtbecher." }),
    stage(plant, "fruit-ripe", { ...looks(leafy, (id) => look(1, 1, [summer(id), ripe[z(id)]])), ...sticks }, { shoots: look(1), sprays: look(0.15), cupules: look(1, 1, ["beech-cupule-green", "beech-cupule"]), litter: look([0.15, 0.1], 1, "beech-litter-old") }, { en: "Cupules turn brown and open; the foliage dulls.", de: "Die Fruchtbecher werden braun und öffnen sich; das Laub wird stumpf." }),
    stage(plant, "autumn-colour", { ...looks(leafy, (id) => look([1, thinning[z(id)]], 1, turn[z(id)])), ...sticks }, { shoots: look(1), sprays: look([0.15, 0.4]), cupules: look([1, 0.8], 1, "beech-cupule"), litter: look([0.1, 0.4], 1, ["beech-litter-old", "beech-litter"]) }, { en: "Yellow, then orange and glowing copper, from the outer crown inwards; the inner and lower leaves stay yellow-green longest.", de: "Gelb, dann orange und leuchtend kupfern, von der äußeren Krone nach innen; das innere und untere Laub bleibt am längsten gelbgrün." }),
    stage(plant, "leaf-fall", { ...looks(leafy, (id) => look(falling[z(id)], [1, 0.85], drop[z(id)])), ...sticks }, { shoots: look(1), sprays: look([0.4, 1, 1]), buds: look([0, 0, 1]), "kept-leaves": look([0, 0, 1], 1, ["beech-leaf-copper", "beech-leaf-kept"]), cupules: look([0.8, 0.35], 1, "beech-cupule"), litter: look([0.4, 1], 1, "beech-litter") }, { en: "The copper leaves come down from the outside and the top and pile into a thick carpet; on the low branches the dry leaves stay.", de: "Das Kupferlaub fällt von außen und oben her und häuft sich zum dicken Teppich; an den unteren Ästen bleibt das dürre Laub." }),
  ],
  weather: {
    snow: { tissues: looks(leafy, (id) => (id === "leaves-shade" ? { share: 1, size: 1 } : { share: 1, size: 1, material: "beech-snow" })), parts: ["snow"], notes: { en: "Snow ridges on limbs and long shoots; foliage, where there is any, whitens and the shade leaves stay dark.", de: "Schneegrate auf Ästen und Langtrieben; Laub, wo vorhanden, wird weiß, das Schattenlaub bleibt dunkel." } },
    drought: { tissues: looks(leafy, (id) => ({ share: { "leaves-rim": 0.55, "leaves-outer": 0.75, "leaves-middle": 0.85, "leaves-inner": 0.9, "leaves-shade": 0.9 }[z(id)], size: 0.93, ...(id === "leaves-shade" ? {} : { material: "beech-leaf-dry" }) })), parts: [], notes: { en: "Beech suffers early: leaves scorch brown and fall from the top and the outside of the crown inwards.", de: "Die Buche leidet früh: das Laub verbräunt und fällt vom Wipfel und von außen nach innen." } },
    frost: { tissues: looks(leafy, (id) => ({ share: { "leaves-rim": 0.9, "leaves-outer": 0.8, "leaves-middle": 0.7, "leaves-inner": 0.6, "leaves-shade": 0.8 }[z(id)], size: 0.88, ...(id === "leaves-inner" || id === "leaves-middle" || id === "leaves-shade" ? { material: "beech-leaf-frost" } : {}) })), parts: [], notes: { en: "A late frost browns the soft young leaves, worst on the low branches in the cold air near the ground.", de: "Spätfrost bräunt das weiche junge Laub, am stärksten an den unteren Ästen in der Kaltluft am Boden." } },
  },
  swatches: swatchesFor({ "beech-bark": "bark-pale", "beech-bark-young": "bark", "beech-wood": "wood", "beech-leaf-sun": "green", "beech-leaf-shade": "green", "beech-twig-swell": "brown", "beech-bud": "copper", "beech-bud-open": "brown", "beech-leaf-unfolding": "green-pale", "beech-leaf-may": "green-pale", "beech-leaf-late": "green", "beech-leaf-turning": "yellow", "beech-leaf-yellow": "yellow", "beech-leaf-orange": "orange", "beech-leaf-copper": "copper", "beech-leaf-russet": "copper", "beech-leaf-kept": "straw", "beech-leaf-dry": "straw", "beech-leaf-frost": "dark", "beech-tassel": "straw", "beech-tassel-spent": "brown", "beech-cupule-green": "green-pale", "beech-cupule": "brown", "beech-litter": "copper", "beech-litter-old": "straw", "beech-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

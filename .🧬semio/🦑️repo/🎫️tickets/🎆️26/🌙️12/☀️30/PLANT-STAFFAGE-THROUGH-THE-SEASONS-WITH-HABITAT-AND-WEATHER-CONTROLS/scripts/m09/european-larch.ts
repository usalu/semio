/** 🍂️ The seasons of the European larch (Larix decidua): `node european-larch.ts [out.json]` writes `🗂️catalog/🌳️vegetation/european-larch/🍂️season/🔣️.json`.
 *
 * The asset draws the needled storeys only, so the bare crown is built here: under every storey a whorl of branches that leave the stem level, sag and turn up at their ends, hung with combs of straw-yellow long shoots; in leaf every shoot is a soft garland of needle tufts; small upright cones stay for years.
 *
 * @see ./lib.ts — surfaces, swatches
 * @see ../kit/🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { strewn } from "../r4/crown.ts";
import { add, along, axisSolid, blob, census, cross, DOWN, fruit, GOLDEN, len, local, look, mul, part, readPlant, rnd, SCALES, snow, square, stage, stepped, sub, sway, tint, unit, UP, writeSeason, type Dress, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";
import { hulls, swatches, type Hull } from "./lib.ts";

const plant = readPlant("european-larch");
const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: readonly number[]): [number, number, number] => [q4(p[0]!), q4(p[1]!), q4(p[2]!)];
const mean = (points: readonly Vec[]): Vec => mul(points.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / Math.max(points.length, 1));
const azimuthOf = (p: Vec): number => Math.atan2(p[2], p[0]);
const turnBetween = (a: number, b: number): number => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)));
/** ⚖️ The centroid of the surface of a crown polyhedron: the point the season transform resizes it about. */
const centroid = (h: Hull): Vec => mul(h.triangles.reduce((sum, [a, b, c], i) => add(sum, mul(add(add(h.points[a]!, h.points[b]!), h.points[c]!), h.areas[i]! / 3)), [0, 0, 0] as Vec), 1 / h.area);
const stemRadius = (y: number): number => Math.max(0.03, ...plant.levels[50].wood.filter((w) => w.id.startsWith("stem") || w.id === "leader").filter((w) => w.path[0]![1] <= y && w.path[w.path.length - 1]![1] >= y).map((w) => w.radii[0]!));

/** 🌿️ How finely a scale shows the bare crown: shorter branches between the main ones, hanging shoots every `combM` of branch (0 none), the least radius, the sections of a branch. */
type Grain = { readonly loose: number; readonly between: number; readonly combM: number; readonly sprays: boolean; readonly minR: number; readonly sections: number };
const GRAIN: Record<Scale, Grain> = {
  50: { loose: 5, between: 0, combM: 0.4, sprays: true, minR: 0.005, sections: 5 },
  100: { loose: 3, between: 0, combM: 0.5, sprays: true, minR: 0.01, sections: 4 },
  200: { loose: 3, between: 0, combM: 0, sprays: true, minR: 0.02, sections: 3 },
  500: { loose: 2, between: 0, combM: 0, sprays: false, minR: 0.05, sections: 3 },
};

/** 🪮️ A hanging shoot, alone or as a comb: `count` plumb copies stepped by `pitch` along the branch. */
type Hanger = { readonly key: string; readonly bone: string; readonly from: Vec; readonly to: Vec; readonly r0: number; readonly count: number; readonly pitch: Vec };

/** 🪵️ The bare crown of a scale: the `branches` of the whorls and the `hangers` on them. */
function skeleton(scale: Scale): { readonly branches: Twig[]; readonly hangers: Hanger[] } {
  const grain = GRAIN[scale];
  const all = hulls(plant, scale, (s) => s.material.startsWith("larch-needles"));
  const tiers = all.filter((h) => /^tier-\d+$/u.test(h.id));
  const branches: Twig[] = [];
  const hangers: Hanger[] = [];
  for (const tier of tiers) {
    const own = all.filter((h) => h.id.startsWith(`${tier.id}-`));
    const compass = [...new Set(own.map((h) => h.id.split("-").pop()!))];
    const apex = tier.hi[1] - 0.04;
    const rimAt = (theta: number): { readonly r: number; readonly y: number } => {
      const near = tier.points.filter((p) => turnBetween(azimuthOf(p), theta) < 0.3);
      const r = Math.max(...near.map((p) => Math.hypot(p[0], p[2])));
      const edge = near.filter((p) => Math.hypot(p[0], p[2]) > 0.82 * r);
      return { r, y: (Math.min(...edge.map((p) => p[1])) + Math.max(...edge.map((p) => p[1]))) / 2 };
    };
    const directions = compass.map((name) => ({ name, theta: azimuthOf(mean(own.filter((h) => h.id.endsWith(`-${name}`)).map((h) => h.centre))), reach: 1 })).sort((a, b) => a.theta - b.theta);
    const between = directions.filter((d) => rnd(`${tier.id}/${d.name}/has`) < grain.between).map((d) => {
      const next = directions[(directions.indexOf(d) + 1) % directions.length]!;
      const gap = ((next.theta - d.theta + 2 * Math.PI) % (2 * Math.PI)) || 2 * Math.PI;
      return { name: `${d.name}x`, theta: d.theta + gap * (0.4 + 0.2 * rnd(`${tier.id}/${d.name}/mid`)), reach: 0.5 + 0.35 * rnd(`${tier.id}/${d.name}/reach`) };
    });
    for (const d of [...directions, ...between]) {
      const key = `larch/${tier.id}/${d.name}`;
      const theta = d.theta + 0.12 * sway(`${key}/turn`);
      const rim = rimAt(theta);
      const out: Vec = [Math.cos(theta), 0, Math.sin(theta)];
      const side = cross(out, UP);
      const reach = rim.r * d.reach * (0.96 + 0.06 * sway(`${key}/r`));
      const tip = own.find((h) => h.id.endsWith(`-tip-${d.name}`));
      const start = stemRadius(apex) * 0.6;
      const foot = apex - Math.min(0.4, 0.7 * (apex - rim.y)) * rnd(`${key}/foot`) * (d.reach < 1 ? 1 : 0.7);
      const bend = sway(`${key}/bend`) * 0.05 * reach;
      const path: Vec[] = Array.from({ length: grain.sections + 1 }, (_, i) => {
        const t = i / grain.sections;
        const y = foot + (rim.y - foot) * (d.reach < 1 ? 0.9 : 1) * t ** 1.25 - 0.035 * reach * Math.sin(Math.PI * t) + 0.07 * reach * Math.max(0, (t - 0.72) / 0.28) ** 2;
        return add(add(mul(out, start + (reach - start) * t), [0, y, 0]), mul(side, bend * Math.sin(Math.PI * t)));
      });
      if (tip !== undefined) path.push(centroid(tip));
      const base = Math.max(grain.minR, Math.min(stemRadius(apex) * 0.55, 0.008 + 0.0095 * reach));
      const radii = path.map((_, i) => Math.max(grain.minR, base * (1 - i / (path.length - 1)) ** 0.85 + 0.004));
      const lengthM = path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);
      branches.push({ key, bone: tier.bone, order: 1, path, radii, lengthM });
      if (grain.combM > 0) for (let i = 1; i < grain.sections; i++) {
        const [a, b] = [path[i]!, path[i + 1]!];
        const run = len(sub(b, a));
        const count = Math.floor(run / grain.combM);
        if (count < 1 || i % 2 === (d.reach < 1 ? 0 : 1) || (d.reach < 1 && i > 2)) continue;
        const t = (i + 0.5) / grain.sections;
        const drop = (0.45 + 0.6 * rnd(`${key}/c${i}/drop`)) * Math.min(1, 0.5 + 2.4 * t * (1 - t)) * Math.min(1, 0.35 + reach / 3.2);
        const lean = unit(add(DOWN, add(mul(side, 0.2 * sway(`${key}/c${i}/side`)), mul(out, 0.08 * sway(`${key}/c${i}/out`)))));
        const pitch = mul(sub(b, a), 1 / count);
        const from = add(add(a, mul(pitch, 0.2 + 0.5 * rnd(`${key}/c${i}/at`))), mul(side, (i % 2 === 0 ? 0.5 : -0.5) * radii[i + 1]!));
        hangers.push({ key: `${key}/c${i}`, bone: tier.bone, from, to: add(from, mul(lean, drop)), r0: grain.minR, count, pitch });
      }
      if (grain.sprays) for (const spray of own.filter((h) => h.id.endsWith(`-spray-${d.name}`))) {
        const top = mean(spray.points.filter((p) => p[1] > spray.hi[1] - 0.15 * (spray.hi[1] - spray.lo[1])));
        const low = mean(spray.points.filter((p) => p[1] < spray.lo[1] + 0.12 * (spray.hi[1] - spray.lo[1])));
        const s = Math.min(lengthM * 0.98, Math.max(0.3, Math.hypot(low[0] * 0.75 + top[0] * 0.25, low[2] * 0.75 + top[2] * 0.25) - start) * (lengthM / Math.max(reach - start, 1e-6)));
        const at = along(path, radii, s);
        const middle = centroid(spray);
        hangers.push({ key: `${key}/spray`, bone: spray.bone, from: at.p, to: add(middle, mul(unit(sub(middle, at.p)), 0.6 * len(sub(low, middle)))), r0: Math.min(at.r * 0.7, grain.minR * 2), count: 1, pitch: [0, 0, 0] });
      }
    }
  }
  const rims = tiers.map((tier) => ({ bone: tier.bone, y: tier.hi[1], r: tier.reach })).sort((a, b) => a.y - b.y);
  for (const [k, lower] of rims.entries()) {
    const upper = rims[k + 1] ?? { y: Math.min(lower.y + 1.3, plant.asset.dimensions.heightM - 0.5), r: lower.r * 0.35 };
    for (let j = 0; j < grain.loose; j++) {
      const key = `larch/mid-${k}/${j}`;
      const share = 0.2 + (0.7 * (j + rnd(`${key}/h`))) / grain.loose;
      const y0 = lower.y + (upper.y - lower.y) * share;
      const theta = (k * 5 + j) * GOLDEN + 0.5 * sway(`${key}/turn`);
      const reach = (lower.r + (upper.r - lower.r) * share) * (0.58 + 0.3 * rnd(`${key}/r`));
      const out: Vec = [Math.cos(theta), 0, Math.sin(theta)];
      const side = cross(out, UP);
      const start = 0;
      const droop = 0.16 + 0.12 * rnd(`${key}/droop`);
      const path: Vec[] = Array.from({ length: grain.sections + 1 }, (_, i) => {
        const t = i / grain.sections;
        return add(add(mul(out, start + (reach - start) * t), [0, y0 - droop * reach * t ** 1.2 + 0.2 * reach * Math.max(0, (t - 0.6) / 0.4) ** 2, 0]), mul(side, sway(`${key}/bend`) * 0.06 * reach * Math.sin(Math.PI * t)));
      });
      const base = Math.max(grain.minR, Math.min(stemRadius(y0) * 0.45, 0.006 + 0.008 * reach));
      const radii = path.map((_, i) => Math.max(grain.minR, base * (1 - i / (path.length - 1)) ** 0.85 + 0.004));
      branches.push({ key, bone: lower.bone, order: 1, path, radii, lengthM: path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0) });
      if (grain.combM > 0) for (const i of [2]) {
        const [a, b] = [path[i]!, path[i + 1]!];
        const count = Math.floor(len(sub(b, a)) / grain.combM);
        if (count < 1) continue;
        const drop = (0.5 + 0.7 * rnd(`${key}/c${i}/drop`)) * Math.min(1, 0.4 + reach / 3);
        const lean = unit(add(DOWN, mul(side, 0.18 * sway(`${key}/c${i}/side`))));
        const pitch = mul(sub(b, a), 1 / count);
        const from = add(a, mul(pitch, 0.2 + 0.5 * rnd(`${key}/c${i}/at`)));
        hangers.push({ key: `${key}/c${i}`, bone: lower.bone, from, to: add(from, mul(lean, drop)), r0: grain.minR, count, pitch });
      }
    }
  }
  return { branches, hangers };
}
const SK = Object.fromEntries(SCALES.map((s) => [s, skeleton(s)])) as unknown as Record<Scale, ReturnType<typeof skeleton>>;

/** 🧵️ Hangers as capsules of the radius `r` (the bare shoot at its own radius when absent, else the needle garland about it). */
function hung(scale: Scale, dress: Dress, r?: number, pick: (h: Hanger) => boolean = () => true): VolumeSolid[] {
  return SK[scale].hangers.filter(pick).map((h, i) => {
    const frame = plant.frames[h.bone]!;
    const d = unit(sub(h.to, h.from));
    const [r0, r1] = r === undefined ? [h.r0, GRAIN[scale].minR] : [r, r * 0.8];
    const from = r === undefined ? h.from : add(h.from, mul(d, r));
    const slender = len(sub(h.to, from)) >= 40 * r0 ? { slender: true } : {};
    return { id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, bone: h.bone, material: dress.material, role: "body" as const, tone: dress.tone, ...slender, kind: "capsule" as const, p0: v4(local(frame, from)), p1: v4(local(frame, h.to)), r0: q4(r0), r1: q4(r1), ...(h.count > 1 ? { repeat: stepped(frame, h.count, h.from, h.pitch, 0, len(h.pitch)) } : {}) };
  });
}

/** 🧶️ One ball stepped down a share of the single hangers on the golden spiral: the pollen cones. */
const beads = (scale: Scale, dress: Dress, share: number, everyM: number, r: number): VolumeSolid[] => SK[scale].hangers.filter((h) => h.count === 1 && !h.bone.startsWith("spray-") && rnd(`${h.key}/bead`) < share).flatMap((h, i) => {
  const d = unit(sub(h.to, h.from));
  const count = Math.floor((len(sub(h.to, h.from)) - 0.1) / everyM);
  if (count < 2) return [];
  const side = square(d, [Math.cos(i * 2.4), 0.2, Math.sin(i * 2.4)]);
  return [{ ...blob(plant, h.bone, add(add(h.from, mul(d, 0.1)), mul(side, GRAIN[scale].minR * 0.4)), d, side, [r, r, r], dress, i + 1), repeat: stepped(plant.frames[h.bone]!, count, h.from, d, GOLDEN, everyM) }];
});

/** 📍️ Places on the upper side of the branches, `everyM` apart, beyond the share `from` of their length. */
const onBranches = (scale: Scale, everyM: number, from: number, seed: string): Site[] => SK[scale].branches.flatMap((t) => {
  const sites: Site[] = [];
  for (let j = 0, s = t.lengthM * from + everyM * rnd(`${t.key}/${seed}`); s < t.lengthM * 0.62; j++, s += everyM * (0.7 + 0.6 * rnd(`${t.key}/${seed}/${j}`))) {
    const at = along(t.path, t.radii, s);
    sites.push({ key: `${t.key}/${seed}/${j}`, p: at.p, axis: at.d, out: unit(add(UP, mul(cross(at.d, UP), 0.5 * sway(`${t.key}/${seed}/${j}/lean`)))), r: at.r * 0.4, bone: t.bone, order: 1, exposure: 0.5 });
  }
  return sites;
});

/** 🌿️ A branch with its side shoots and needle tufts as flat sprays: one soft lens about each of two stretches of a storey branch (one on a loose or short one), centred on the branch, so that it opens as a thin tuft and swells to the spray. */
const tufts = (scale: Scale, dress: Dress, r: number): VolumeSolid[] => SK[scale].branches.flatMap((t, i) => {
  const loose = t.key.includes("/mid-");
  const n = loose || t.lengthM < 1.2 || scale >= 200 ? 1 : 2;
  const size = r * Math.min(1.1, Math.max(0.4, t.lengthM / 3.6));
  return Array.from({ length: n }, (_, k) => {
    const [from, to] = [t.lengthM * (0.1 + (0.9 * k) / n), t.lengthM * (0.1 + (0.9 * (k + 1)) / n)];
    const [a, b, mid] = [along(t.path, t.radii, from).p, along(t.path, t.radii, to).p, along(t.path, t.radii, (from + to) / 2).p];
    const d = unit(sub(b, a));
    const wide = (loose ? [3] : n === 1 ? [2.6] : [2.3, 3])[k]! * (0.85 + 0.3 * rnd(`${t.key}/wide/${k}`));
    return blob(plant, t.bone, mid, d, square(d, UP), [len(sub(b, a)) * 0.56, size * (1.5 + 0.9 * rnd(`${t.key}/deep/${k}`)), size * wide], dress, i * 4 + k + 1);
  });
});

const bark = { material: "larch-bark-young", tone: 0.4 };
const straw = { material: "larch-shoot", tone: 0.62 };
const green = { material: "larch-needles-sun", tone: 0.7 };
const yellow = { material: "larch-pollen-cone", tone: 0.75 };
const rose = { material: "larch-conelet", tone: 0.5 };
const brown = { material: "larch-cone", tone: 0.4 };
const fallen = { material: "larch-litter", tone: 0.7 };
const white = { material: "larch-snow", tone: 0.96 };

const comb = (h: Hanger): boolean => !h.key.endsWith("/spray");
const single = (h: Hanger): boolean => h.key.endsWith("/spray");
const clad = (h: Hanger): boolean => single(h) || rnd(`${h.key}/clad`) < 0.55;
const cones = (scale: Scale, dress: Dress, everyM: number, seed: string, sizeM: number, widthM: number): VolumeSolid[] => fruit(plant, scale, onBranches(scale, everyM, 0.3, seed), { ...dress, form: "cone", sizeM, widthM, ridges: scale === 50 ? 3 : 0, hang: 0, stalkM: 0 });
const conelets = (scale: Scale, everyM: number, lengthM: number, widthM: number): VolumeSolid[] => onBranches(scale, everyM, 0.3, "young").map((s, i) => blob(plant, s.bone, add(add(s.p, mul(s.out, s.r * 0.7)), mul(s.out, lengthM * 0.42)), s.out, s.axis, [lengthM / 2, widthM / 2, widthM / 2], { ...rose, prefix: "conelet" }, i + 1));
const limbs = (scale: Scale): VolumeSolid[] => SK[scale].branches.map((t, i) => axisSolid(plant, t.bone, t.path, t.radii, { ...bark, prefix: "branch" }, i + 1));

const parts = [
  part("branches", { en: "Whorled branches, sagging and turned up at the ends", de: "Quirlige Äste, durchhängend und an den Enden aufgebogen" }, "base", 620, { 50: limbs(50), 100: limbs(100), 200: limbs(200), 500: limbs(500) }, { en: "1:50: under every storey its main branches towards the hanging sprays, from the stem to the rim of the storey, 5 to 10 cm thick at the stem, and between two storeys five loose branches at uneven heights in all directions, drooping and turned up at the end; 1:100: the main branches and three loose ones a gap, ends at 20 mm; 1:200: ends at 40 mm; 1:500: two loose ones a gap at the printable 100 mm, which keep the outline of the storeys.", de: "1:50: unter jeder Etage ihre Hauptäste zu den hängenden Zweigen, vom Stamm bis zum Rand der Etage, am Stamm 5 bis 10 cm dick, und zwischen zwei Etagen fünf lose Äste in ungleichen Höhen nach allen Seiten, hängend und am Ende aufgebogen; 1:100: die Hauptäste und drei lose je Lücke, Enden mit 20 mm; 1:200: Enden mit 40 mm; 1:500: zwei lose je Lücke mit den druckbaren 100 mm, die den Umriss der Etagen halten." }, "bark-upper"),
  part("long-shoots", { en: "Hanging straw-yellow long shoots", de: "Hängende strohgelbe Langtriebe" }, "base", 60, { 50: hung(50, { ...straw, prefix: "hanger" }, undefined, comb), 100: hung(100, { ...straw, prefix: "hanger" }, undefined, comb) }, { en: "1:50: along every second stretch of branch a comb of plumb shoots of 0.2 to 0.8 m, 40 cm apart (one stepped solid a stretch), at the printable 10 mm; the knobby short shoots of 4 to 6 mm on them are below the printable feature at every scale. 1:100: combs 50 cm apart at 20 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: entlang jedes zweiten Astabschnitts ein Kamm lotrechter Triebe von 0,2 bis 0,8 m im Abstand von 40 cm (ein gestufter Körper je Abschnitt), in druckbaren 10 mm; die knotigen Kurztriebe von 4 bis 6 mm darauf liegen in jedem Massstab unter der druckbaren Grösse. 1:100: Kämme im Abstand von 50 cm mit 20 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "bark-upper"),
  part("spray-shoots", { en: "Long branchlets of the hanging sprays", de: "Lange Zweige des hängenden Behangs" }, "base", 20, { 50: hung(50, { ...straw, prefix: "branchlet" }, undefined, single), 100: hung(100, { ...straw, prefix: "branchlet" }, undefined, single), 200: hung(200, { ...straw, prefix: "branchlet" }, undefined, single) }, { en: "The long branchlet that carries each hanging spray of the asset, from its branch through the middle of the spray: 10 mm at 1:50, 20 mm at 1:100, 40 mm at 1:200; 1:500: below the printable feature.", de: "Der lange Zweig, der jeden hängenden Behang des Assets trägt, vom Ast durch die Mitte des Behangs: 10 mm bei 1:50, 20 mm bei 1:100, 40 mm bei 1:200; 1:500: unter der druckbaren Grösse." }, "bark-upper"),
  part("needle-garlands", { en: "Needle tufts along the hanging shoots", de: "Nadelbüschel entlang der hängenden Triebe" }, "base", 30, { 50: hung(50, { ...green, prefix: "garland" }, 0.03, clad), 100: hung(100, { ...green, prefix: "garland" }, 0.04, clad), 200: hung(200, { ...green, prefix: "garland" }, 0.05, single) }, { en: "The tufts of 30 to 40 needles on the short shoots of a long shoot touch one another: 1:50 one soft garland of 60 mm about the spray branchlets and about every second comb of hanging shoots; 1:100: 80 mm; 1:200: 100 mm about the spray branchlets; 1:500: the storeys alone carry the needles.", de: "Die Büschel aus 30 bis 40 Nadeln auf den Kurztrieben eines Langtriebs berühren einander: 1:50 eine weiche Girlande von 60 mm um die Behangzweige und um jeden zweiten Kamm hängender Triebe; 1:100: 80 mm; 1:200: 100 mm um die Behangzweige; 1:500: allein die Etagen tragen die Nadeln." }, "needles-sun"),
  part("needle-tufts", { en: "Needle sprays of the branches", de: "Nadelwedel der Äste" }, "centre", 90, { 50: tufts(50, { ...green, prefix: "tuft" }, 0.12), 100: tufts(100, { ...green, prefix: "tuft" }, 0.13), 200: tufts(200, { ...green, prefix: "tuft" }, 0.14), 500: tufts(500, { ...green, prefix: "tuft" }, 0.22) }, { en: "A branch with its side shoots and their needle tufts is a flat spray: 1:50 one soft lens about each of two stretches of every storey branch and one about every loose branch, as long as the stretch, 55 to 70 cm wide and 35 to 55 cm deep, smaller on short branches; the lenses open as thin tufts along the branch and swell to the spray, and they clothe the loose branches and the outer half of every storey, whose needle mass the stages draw in to a dense core at the stem; 1:100: 60 cm wide; 1:200: one lens a branch, 80 cm; 1:500: 1.2 m.", de: "Ein Ast mit seinen Seitentrieben und deren Nadelbüscheln ist ein flacher Wedel: 1:50 eine weiche Linse um jeden von zwei Abschnitten eines Etagenastes und eine um jeden losen Ast, so lang wie der Abschnitt, 55 bis 70 cm breit und 35 bis 55 cm tief, an kurzen Ästen kleiner; die Linsen öffnen sich als dünne Büschel entlang des Astes und schwellen zum Wedel, und sie bekleiden die losen Äste und die äussere Hälfte jeder Etage, deren Nadelmasse die Phasen zu einem dichten Kern am Stamm einziehen; 1:100: 60 cm breit; 1:200: eine Linse je Ast, 80 cm; 1:500: 1,2 m." }, "needles-sun"),
  part("pollen-cones", { en: "Round yellow pollen cones", de: "Runde gelbe Pollenzapfen" }, "centre", 0.5, { 50: beads(50, { ...yellow, prefix: "pollen" }, 0.35, 0.11, 0.0052) }, { en: "1:50: pollen cones raised from 5 to 10 mm to the printable 10 mm, stepped 11 cm apart down every second spray branchlet; 1:100 and coarser: below the printable feature.", de: "1:50: Pollenzapfen, von 5 bis 10 mm auf die druckbaren 10 mm angehoben, im Abstand von 11 cm an jedem zweiten Behangzweig hinab gestuft; 1:100 und gröber: unter der druckbaren Grösse." }, "needles-sun"),
  part("conelets", { en: "Upright rose-red female conelets", de: "Aufrechte rosenrote weibliche Zäpfchen" }, "base", 0.6, { 50: conelets(50, 2.6, 0.017, 0.011) }, { en: "1:50: conelets of 17 by 11 mm standing on the upper side of the branches, on the level stretch of the branches, about one every 2.6 m; 1:100 and coarser: below the printable feature.", de: "1:50: Zäpfchen von 17 auf 11 mm, die auf der Oberseite der Äste stehen, auf dem waagrechten Abschnitt der Äste, etwa eines alle 2,6 m; 1:100 und gröber: unter der druckbaren Grösse." }, "needles-sun"),
  part("young-cones", { en: "Cones of the year", de: "Zapfen des Jahres" }, "base", 2.5, { 50: cones(50, { ...brown, prefix: "young-cone" }, 2.6, "young", 0.032, 0.021), 100: cones(100, { ...brown, prefix: "young-cone" }, 3.2, "young", 0.034, 0.023) }, { en: "1:50: upright ovoid cones of 32 by 21 mm with three rows of scales where the conelets stood; 1:100: smooth cones of 34 by 23 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: aufrechte eiförmige Zapfen von 32 auf 21 mm mit drei Schuppenreihen, wo die Zäpfchen standen; 1:100: glatte Zapfen von 34 auf 23 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "needles-sun"),
  part("old-cones", { en: "Grey-brown cones of earlier years", de: "Graubraune Zapfen früherer Jahre" }, "base", 3, { 50: cones(50, { ...brown, prefix: "old-cone" }, 2.5, "old", 0.03, 0.022), 100: cones(100, { ...brown, prefix: "old-cone" }, 3, "old", 0.034, 0.024) }, { en: "The cones that persist for years: 1:50 about one every 2.5 m of branch, 30 by 22 mm; 1:100 every 3 m, 34 by 24 mm; 1:200 and 1:500: below the printable feature.", de: "Die Zapfen, die jahrelang haften: 1:50 etwa einer alle 2,5 m Ast, 30 auf 22 mm; 1:100 alle 3 m, 34 auf 24 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "bark-upper"),
  part("litter", { en: "Fine needle litter under the tree", de: "Feine Nadelstreu unter dem Baum" }, "centre", 12, {
    50: strewn(plant, 50, { ...fallen, prefix: "litter", radiusM: 2.9, patches: 90, leaves: 18, leafM: 0.11, widthM: 0.02, spreadM: 0.55 }),
    100: strewn(plant, 100, { ...fallen, prefix: "litter", radiusM: 2.9, patches: 56, leaves: 12, leafM: 0.16, widthM: 0.03, spreadM: 0.6 }),
    200: strewn(plant, 200, { ...fallen, prefix: "litter", radiusM: 2.9, patches: 26, leaves: 8, leafM: 0.32, widthM: 0.06, spreadM: 0.8 }),
    500: strewn(plant, 500, { ...fallen, prefix: "litter", radiusM: 2.9, patches: 10, leaves: 5, leafM: 0.7, widthM: 0.14, spreadM: 1 }),
  }, { en: "Wisps of needles strewn thinly under the tree, thicker near the stem, no closed carpet: 90 handfuls of 18 at 1:50, 56 of 12 at 1:100, 26 of eight at 1:200, ten of five at 1:500, each mark a small bunch of needles raised to the printable size.", de: "Nadelbüschel, dünn unter dem Baum verstreut, zum Stamm hin dichter, kein geschlossener Teppich: 90 Handvoll von je 18 bei 1:50, 56 von je 12 bei 1:100, 26 von je acht bei 1:200, zehn von je fünf bei 1:500, jedes Zeichen ein kleines Nadelbündel, auf die druckbare Größe gebracht." }),
  part("snow", { en: "Snow on the branches", de: "Schnee auf den Ästen" }, "centre", 180, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: SK[50].branches, depthM: 0.05, minRadiusM: 0.012 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: SK[100].branches, depthM: 0.06, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: SK[200].branches, depthM: 0.08, minRadiusM: 0.022 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: SK[500].branches, depthM: 0.12, minRadiusM: 0.05 }),
  }, { en: "A ridge on the upper side of every branch stretch that rises less than 50 degrees: 5 cm at 1:50, 6 cm at 1:100, 8 cm at 1:200, 12 cm at 1:500.", de: "Ein Grat auf der Oberseite jedes Astabschnitts, der flacher als 50 Grad steigt: 5 cm bei 1:50, 6 cm bei 1:100, 8 cm bei 1:200, 12 cm bei 1:500." }),
];

type C = Parameters<typeof look>[0];
type M = Parameters<typeof look>[2];
const wood = { branches: look(1), "long-shoots": look(1), "spray-shoots": look(1), "old-cones": look(1) };
const clothed = { ...wood, "long-shoots": look(0.1) };
/** 🌲️ The four needle tissues of a stage: the storeys by `share` and `size` (a dense core at the stem that fills outwards), the hanging sprays by `share` and `size` (they swell about their branchlet). */
const needles = (storeys: { readonly share: C; readonly size?: C }, sprays: { readonly share: C; readonly size?: C }, sun: M, shade: M = sun) => ({
  "sun-storeys": look(storeys.share, storeys.size ?? 1, sun),
  "shade-storeys": look(storeys.share, storeys.size ?? 1, shade),
  "sun-sprays": look(sprays.share, sprays.size ?? 1, sun),
  "shade-sprays": look(sprays.share, sprays.size ?? 1, shade),
});
const none = needles({ share: 0 }, { share: 0 }, undefined);
const full = (sun: M, shade: M = sun) => needles({ share: 1, size: 0.6 }, { share: 1 }, sun, shade);
const TIERS = Array.from({ length: 11 }, (_, i) => `tier-${String(i + 1).padStart(2, "0")}`);
const season: Season = {
  asset: "european-larch",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "The bare crown is built under the needled storeys of the asset and tuned by eye against the descriptions of Larix decidua in the habitat calendar (Wikipedia: Larix decidua, Europäische Lärche; baumkunde.de; waldwissen.net).", de: "Die kahle Krone ist unter den benadelten Etagen des Assets aufgebaut und nach Augenmass an den Beschreibungen von Larix decidua im Standortkalender abgestimmt (Wikipedia: Larix decidua, Europäische Lärche; baumkunde.de; waldwissen.net)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature, open-grown European larch (Larix decidua) of 30 m: a straight stem with thick, deeply fissured grey-brown bark, bare to about 4.5 m, under an open, irregular cone of eleven thin branch storeys through which the stem shows; the horizontal branches sweep up at their ends and let long branchlets hang.", de: "Eine ausgewachsene, frei stehende Europäische Lärche (Larix decidua) von 30 m: ein gerader Stamm mit dicker, tief gefurchter graubrauner Borke, bis etwa 4,5 m astfrei, unter einem lichten, unregelmässigen Kegel aus elf dünnen Astetagen, durch die der Stamm sichtbar bleibt; die waagrechten Äste biegen sich an den Enden auf und lassen lange Zweige hängen." },
  materials: [
    tint("larch-shoot", { en: "Straw-yellow long shoot", de: "Strohgelber Langtrieb" }, "#b8a46c", { emissivity: 0.95 }),
    tint("larch-needles-flush", { en: "Very light yellow-green young needles", de: "Sehr helle, gelbgrüne junge Nadeln" }, "#a9c468"),
    tint("larch-needles-late", { en: "Dull grey-green late needles", de: "Stumpfe, graugrüne späte Nadeln" }, "#7f9159"),
    tint("larch-needles-turning", { en: "Late needles turning yellowish", de: "Späte, gelblich werdende Nadeln" }, "#9a9a52"),
    tint("larch-needles-lime", { en: "Lime needles on the turn", de: "Lindgrüne Nadeln im Umfärben" }, "#b4bb4c"),
    tint("larch-needles-lemon", { en: "Lemon yellow autumn needles", de: "Zitronengelbe Herbstnadeln" }, "#cdbb48"),
    tint("larch-needles-gold", { en: "Golden yellow autumn needles", de: "Goldgelbe Herbstnadeln" }, "#d6ae3c"),
    tint("larch-needles-ochre", { en: "Ochre autumn needles", de: "Ockerfarbene Herbstnadeln" }, "#c2913a"),
    tint("larch-needles-rust", { en: "Ochre to rusty last needles", de: "Ockerfarbene bis rostbraune letzte Nadeln" }, "#a9763a"),
    tint("larch-needles-dry", { en: "Needles yellowing early in drought", de: "Bei Trockenheit früh vergilbende Nadeln" }, "#a79f58"),
    tint("larch-needles-frost", { en: "Young needles browned by late frost", de: "Vom Spätfrost gebräunte junge Nadeln" }, "#7a6a45"),
    tint("larch-pollen-cone", { en: "Yellow pollen cone", de: "Gelber Pollenzapfen" }, "#d2b655"),
    tint("larch-conelet", { en: "Rose-red female conelet", de: "Rosenrotes weibliches Zäpfchen" }, "#b8506a"),
    tint("larch-cone-green", { en: "Green young cone", de: "Grüner junger Zapfen" }, "#7d9a52"),
    tint("larch-cone-ripe", { en: "Light brown ripe cone", de: "Hellbrauner reifer Zapfen" }, "#a37c52"),
    tint("larch-cone", { en: "Grey-brown old cone", de: "Graubrauner alter Zapfen" }, "#7b6a58", { emissivity: 0.95 }),
    tint("larch-litter", { en: "Yellow needle litter", de: "Gelbe Nadelstreu" }, "#c9a84c"),
    tint("larch-litter-old", { en: "Weathered brown needle litter", de: "Verwitterte braune Nadelstreu" }, "#8e7448"),
    tint("larch-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "larch-bark": "#76685a", "larch-bark-young": "#84725f", "larch-wood": "#c9a06e", "larch-needles-sun": "#739c4c", "larch-needles-shade": "#5a8242" },
  tissues: [
    { id: "sun-storeys", title: { en: "Sun needles of the storeys", de: "Sonnennadeln der Etagen" }, materials: ["larch-needles-sun"], ids: TIERS.map((t) => `${t}$`), pivot: "centre" },
    { id: "shade-storeys", title: { en: "Shade needles of the storeys", de: "Schattennadeln der Etagen" }, materials: ["larch-needles-shade"], ids: TIERS.map((t) => `${t}$`), pivot: "centre" },
    { id: "sun-sprays", title: { en: "Sun needles of the hanging sprays", de: "Sonnennadeln der hängenden Zweige" }, materials: ["larch-needles-sun"], ids: TIERS.map((t) => `${t}-`), pivot: "centre" },
    { id: "shade-sprays", title: { en: "Shade needles of the hanging sprays", de: "Schattennadeln der hängenden Zweige" }, materials: ["larch-needles-shade"], ids: TIERS.map((t) => `${t}-`), pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", none, { ...wood, "young-cones": look([1, 0.6], 1, "larch-cone"), litter: look([1, 0.4], [1, 0.8], ["larch-litter", "larch-litter-old"]) }, { en: "Bare: grey-brown branches, combs of straw-yellow hanging shoots, small upright cones.", de: "Kahl: graubraune Äste, Kämme strohgelber hängender Triebe, kleine aufrechte Zapfen." }),
    stage(plant, "flowering", none, { ...wood, "young-cones": look([0.6, 0], 1, "larch-cone"), litter: look([0.4, 0], 0.8, "larch-litter-old"), "pollen-cones": look([0.3, 1], [0.6, 1]), conelets: look([0.3, 1], [0.5, 1]), "needle-tufts": look([0, 0.5, 1], [0.16, 0.2], "larch-needles-flush") }, { en: "Yellow pollen cones and rose-red conelets on the still bare shoots; the first bright green needle tips dot the branches.", de: "Gelbe Pollenzapfen und rosenrote Zäpfchen an den noch kahlen Trieben; die ersten hellgrünen Nadelspitzen sprenkeln die Äste." }),
    stage(plant, "needle-flush", needles({ share: [0, 0, 1, 1, 1], size: [0.06, 0.06, 0.2, 0.45, 0.6] }, { share: [0, 1, 1, 1, 1], size: [0.08, 0.3, 0.6, 0.9, 1] }, "larch-needles-flush"), { ...wood, "long-shoots": look([1, 1, 0.5, 0.1, 0.1]), "pollen-cones": look([1, 0.3, 0, 0, 0]), conelets: look([1, 0], 1, ["larch-conelet", "larch-cone-green"]), "young-cones": look([0.3, 1], [0.45, 0.75], ["larch-conelet", "larch-cone-green"]), "needle-tufts": look(1, [0.2, 0.45, 0.75, 0.95, 1], "larch-needles-flush"), "needle-garlands": look([0.3, 1, 1, 1, 1], [0.15, 0.6, 0.9, 1, 1], "larch-needles-flush") }, { en: "Light yellow-green tufts open on all short shoots: a sheer veil about branches and hanging shoots that thickens, from the stem outwards, into the storeys.", de: "Auf allen Kurztrieben öffnen sich hell gelbgrüne Büschel: ein zarter Schleier um Äste und hängende Triebe, der sich vom Stamm nach aussen zu den Etagen verdichtet." }),
    stage(plant, "full-needle", full(["larch-needles-flush", "larch-needles-sun"], ["larch-needles-flush", "larch-needles-shade"]), { ...clothed, "young-cones": look(1, [0.75, 1], "larch-cone-green"), "needle-tufts": look(1, 1, ["larch-needles-flush", "larch-needles-sun"]), "needle-garlands": look(1, 1, ["larch-needles-flush", "larch-needles-sun"]) }, { en: "The summer crown: a narrow airy cone of soft light to mid green sprays, denser at the stem; green young cones.", de: "Die Sommerkrone: ein schmaler, lichter Kegel aus weichen, hell- bis mittelgrünen Wedeln, am Stamm dichter; grüne junge Zapfen." }),
    stage(plant, "cones-ripe", full(["larch-needles-sun", "larch-needles-turning"], ["larch-needles-shade", "larch-needles-late"]), { ...clothed, "young-cones": look(1, 1, ["larch-cone-green", "larch-cone-ripe"]), "needle-tufts": look(1, 1, ["larch-needles-sun", "larch-needles-late"]), "needle-garlands": look(1, 1, ["larch-needles-sun", "larch-needles-turning"]) }, { en: "Needles dull to grey-green, the inner and hanging ones first yellowish; the cones turn light brown.", de: "Die Nadeln werden stumpf graugrün, die inneren und hängenden zuerst gelblich; die Zapfen werden hellbraun." }),
    stage(plant, "autumn-gold", { "sun-storeys": look(1, 0.6, ["larch-needles-turning", "larch-needles-turning", "larch-needles-lime", "larch-needles-lemon", "larch-needles-gold"]), "shade-storeys": look(1, 0.6, ["larch-needles-late", "larch-needles-lime", "larch-needles-lemon", "larch-needles-gold", "larch-needles-ochre"]), "sun-sprays": look(1, 1, ["larch-needles-turning", "larch-needles-lime", "larch-needles-lemon", "larch-needles-gold", "larch-needles-gold"]), "shade-sprays": look(1, 1, ["larch-needles-late", "larch-needles-lime", "larch-needles-gold", "larch-needles-ochre", "larch-needles-ochre"]) }, { ...clothed, "young-cones": look(1, 1, "larch-cone-ripe"), "needle-tufts": look(1, 1, ["larch-needles-late", "larch-needles-lime", "larch-needles-lemon", "larch-needles-lemon"]), "needle-garlands": look(1, 1, ["larch-needles-turning", "larch-needles-lemon", "larch-needles-gold", "larch-needles-ochre"]) }, { en: "The whole crown turns lemon to golden yellow, the lower storeys and hanging sprays already ochre.", de: "Die ganze Krone färbt sich zitronen- bis goldgelb, die unteren Etagen und hängenden Zweige schon ocker." }),
    stage(plant, "needle-fall", needles({ share: [1, 1, 1, 0, 0], size: [0.6, 0.45, 0.2, 0.06, 0.06] }, { share: [1, 1, 1, 1, 0], size: [1, 0.8, 0.5, 0.25, 0.1] }, ["larch-needles-gold", "larch-needles-gold", "larch-needles-ochre", "larch-needles-rust"], ["larch-needles-ochre", "larch-needles-ochre", "larch-needles-rust", "larch-needles-rust"]), { ...wood, "long-shoots": look([0.2, 0.2, 0.6, 1, 1]), "young-cones": look(1, 1, ["larch-cone-ripe", "larch-cone"]), "needle-tufts": look([1, 1, 0.85, 0.5, 0], [1, 0.85, 0.6, 0.4, 0.25], ["larch-needles-lemon", "larch-needles-gold", "larch-needles-ochre", "larch-needles-rust"]), "needle-garlands": look([1, 0.8, 0.5, 0.2, 0], [1, 1, 0.8, 0.6, 0.5], ["larch-needles-ochre", "larch-needles-rust", "larch-needles-rust"]), litter: look([0, 0.6, 1, 1, 1], [0.5, 1, 1, 1, 1]) }, { en: "The crown thins quickly from the rim inwards to ochre and rust tufts on the branches; yellow litter gathers and the hanging shoots stand bare.", de: "Die Krone lichtet sich rasch vom Rand nach innen zu ockerfarbenen und rostbraunen Büscheln an den Ästen; gelbe Streu sammelt sich, die hängenden Triebe stehen kahl." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow ridges on the branches; the thin shoots stay free.", de: "Schneegrate auf den Ästen; die dünnen Triebe bleiben frei." } },
    drought: { tissues: { "sun-storeys": { share: 1, size: 0.9, material: "larch-needles-dry" }, "shade-storeys": { share: 1, size: 0.82, material: "larch-needles-dry" }, "sun-sprays": { share: 0.8, size: 0.9, material: "larch-needles-dry" }, "shade-sprays": { share: 0.6, size: 0.85, material: "larch-needles-dry" } }, parts: [], notes: { en: "Needles yellow and drop weeks early, from the inner and lower crown.", de: "Die Nadeln vergilben und fallen Wochen zu früh, von der inneren und unteren Krone her." } },
    frost: { tissues: { "sun-storeys": { share: 1, size: 0.92, material: "larch-needles-frost" }, "shade-storeys": { share: 1, size: 0.95, material: "larch-needles-frost" }, "sun-sprays": { share: 0.85, size: 0.9, material: "larch-needles-frost" }, "shade-sprays": { share: 0.9, size: 0.95, material: "larch-needles-frost" } }, parts: [], notes: { en: "A late frost browns the soft young needles; the larch flushes again.", de: "Spätfrost bräunt die weichen jungen Nadeln; die Lärche treibt erneut aus." } },
  },
  swatches: swatches({ "larch-shoot": "yellow", "larch-bark": "dark", "larch-bark-young": "brown", "larch-wood": "yellow", "larch-needles-sun": "green", "larch-needles-shade": "green", "larch-needles-flush": "fresh", "larch-needles-late": "green", "larch-needles-gold": "yellow", "larch-needles-turning": "green", "larch-needles-lemon": "yellow", "larch-needles-lime": "fresh", "larch-needles-ochre": "yellow", "larch-needles-rust": "brown", "larch-needles-dry": "yellow", "larch-needles-frost": "brown", "larch-pollen-cone": "yellow", "larch-conelet": "pink", "larch-cone-green": "fresh", "larch-cone-ripe": "brown", "larch-cone": "dark", "larch-litter": "yellow", "larch-litter-old": "brown", "larch-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));

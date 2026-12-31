/** 🏁️ Helpers of finisher f02 on top of the season kit: limb ends that run on to a point, and crown masses copied as a part (a cloud of blossom, a second coat of leaves).
 * @see ../kit/🟦️.ts — the kit */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Slug } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { spurs } from "../m08/lib.ts";
import { add, blob, cross, depthIn, dot, exposure, len, mul, outward, rnd, SCALES, sub, sway, unit, UP, type Dress, type Mass, type Plant, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";

/** 🌱️ The continuation of every blunt wood end of the asset (end radius from `minRadiusM`, no other wood starting there): one tapering shoot in the direction of the limb, bent to the sky by `light` and outwards by `out` a metre, `slender` end diameters long but never beyond the crown masses, ending at `tipRadiusM`. A limb then tapers to a point instead of stopping as a stump. */
export function leaders(plant: Plant, scale: Scale, spec: { readonly seed: string; readonly minRadiusM: number; readonly slender: number; readonly light: number; readonly out?: number; readonly tipRadiusM: number; readonly from?: (wood: Wood) => boolean; readonly wander?: number }): Twig[] {
  const level = plant.levels[scale];
  const twigs: Twig[] = [];
  for (const w of level.wood.filter(spec.from ?? (() => true))) {
    const r0 = w.radii.at(-1)!;
    const end = w.path.at(-1)!;
    if (r0 < spec.minRadiusM || level.wood.some((other) => other !== w && len(sub(other.path[0]!, end)) < Math.max(2 * r0, 0.08))) continue;
    let d = unit(sub(end, w.path.at(-2)!));
    const wanted = r0 * 2 * spec.slender;
    const steps = 6;
    const path: Vec[] = [add(end, mul(d, -Math.min(0.05, r0)))];
    let p = end;
    for (let i = 1; i <= steps; i++) {
      const key = `${spec.seed}/${w.id}/${i}`;
      d = unit(add(add(add(d, mul(UP, (spec.light * wanted) / steps)), mul(outward(plant, p), ((spec.out ?? 0) * wanted) / steps)), [sway(`${key}/x`) * (spec.wander ?? 0.06), sway(`${key}/y`) * (spec.wander ?? 0.06), sway(`${key}/z`) * (spec.wander ?? 0.06)]));
      const next = add(p, mul(d, wanted / steps));
      if (i > 2 && !level.masses.some((m) => depthIn(m, next) < 1)) break;
      path.push(next);
      p = next;
    }
    if (path.length < 3 || len(sub(path.at(-1)!, path[0]!)) < Math.max(8 * r0, 4 * level.featureM)) continue;
    const tip = Math.max(spec.tipRadiusM, level.featureM / 2);
    twigs.push({ key: `${spec.seed}/${scale}/lead/${w.id}`, bone: w.bone, order: 1, path, radii: path.map((_, i) => r0 * 0.96 + (tip - r0 * 0.96) * (i / (path.length - 1)) ** 0.8), lengthM: path.slice(1).reduce((sum, q, i) => sum + len(sub(q, path[i]!)), 0) });
  }
  return twigs;
}

type Skinned = Extract<VolumeSolid, { readonly kind: "polyhedron" }>;
/** 🔎️ The polyhedron a crown mass was measured from; undefined for an ellipsoid. */
function solidOf(plant: Plant, m: Mass): Skinned | undefined {
  const scale = SCALES.find((s) => plant.levels[s].masses.includes(m));
  const volume = scale === undefined ? undefined : plant.asset.volumes[`${scale}`];
  const solid = volume?.status === "authored" ? volume.body.find((s) => s.id === m.id) : undefined;
  return solid?.kind === "polyhedron" ? solid : undefined;
}
const skins = new WeakMap<Mass, readonly (readonly [Vec, Vec, Vec])[] | null>();
/** 📏️ How far the true skin of a crown mass lies from its centre in the direction `d`: where the ray leaves the faces of an irregular tuft that has no turn of its own, the ellipsoid otherwise. */
function reachOf(plant: Plant, m: Mass, d: Vec): number {
  if (!skins.has(m)) {
    const solid = solidOf(plant, m);
    const frame = plant.frames[m.bone]!;
    const t = solid?.transform?.translation ?? [0, 0, 0];
    const at = (v: readonly number[]): Vec => sub(add(frame.o, [0, 1, 2].reduce((sum, i) => add(sum, mul([frame.u, frame.v, frame.w][i]!, t[i]! + v[i]!)), [0, 0, 0] as Vec)), m.centre);
    const points = solid === undefined || solid.transform?.rotation !== undefined ? [] : solid.vertices.map(at);
    skins.set(m, points.length === 0 ? null : solid!.triangles.map(([a, b, c]) => [points[a]!, points[b]!, points[c]!] as const));
  }
  const round = 1 / Math.hypot(...[0, 1, 2].map((i) => dot(d, m.axes[i]!) / m.radii[i]!));
  let far = 0;
  for (const [a, b, c] of skins.get(m) ?? []) {
    const [e, f] = [sub(b, a), sub(c, a)];
    const h = cross(d, f);
    const det = dot(e, h);
    if (Math.abs(det) < 1e-12) continue;
    const s = mul(a, -1);
    const u = dot(s, h) / det;
    const q = cross(s, e);
    const v = dot(d, q) / det;
    if (u >= -1e-9 && v >= -1e-9 && u + v <= 1 + 1e-9) far = Math.max(far, dot(f, q) / det);
  }
  return far > 0 ? far : round;
}

/** ☁️ Crown masses as solids of a part: every mass once more, `swell` times its size (a blossom cloud over the leaf masses, a coat of young leaves), numbered in the order given: an irregular tuft keeps its own skin, any other mass becomes an ellipsoid. */
export const cloud = (plant: Plant, masses: readonly Mass[], dress: Dress, swell = 1.03): VolumeSolid[] => masses.map((m, i) => {
  const k = swell * (0.97 + 0.06 * rnd(`${dress.prefix}/${m.id}`));
  const solid = solidOf(plant, m);
  const made = blob(plant, m.bone, m.centre, m.axes[0], m.axes[1], mul(m.radii, k) as Vec, dress, i + 1);
  return solid === undefined ? made : { id: made.id, bone: made.bone, material: made.material, role: made.role, tone: made.tone, kind: "polyhedron", vertices: solid.vertices.map((v) => v.map((x) => Math.round(x * k * 1e3) / 1e3) as unknown as Vec), triangles: solid.triangles, transform: solid.transform } as VolumeSolid;
});

/** 🫧️ Places on the skin of the crown as a viewer sees it: on every mass `per` points in directions about `lift` (1 the sky, 0 the horizon away from the crown axis, -1 the ground: the lower rim), sunk `sinkM` under the ellipsoid and left out where another mass covers them (an irregular tuft is read from its own skin, so nothing floats before it or drowns in it); each points along the normal there (`hang` turns it to the ground). `most` keeps an even hashed choice, `least` and `highest` bound the exposure of the mass. `even` spreads the places over the whole skin instead, as many on a mass as its surface asks for (`per` on a mass of half a metre), so that a big mass is covered as densely as a small one. They ride on the bone of the mass and need it at full size. */
export function skinSites(plant: Plant, masses: readonly Mass[], spec: { readonly seed: string; readonly per: number; readonly sinkM: number; readonly lift: number; readonly spread?: number; readonly most?: number; readonly least?: number; readonly highest?: number; readonly hang?: number; readonly even?: true }): Site[] {
  const sites: Site[] = [];
  for (const m of masses) {
    const e = exposure(plant, m.centre);
    if (e < (spec.least ?? 0) || e > (spec.highest ?? 1)) continue;
    const lean = unit(add(mul(outward(plant, m.centre), 1 - Math.abs(spec.lift) * 0.6), mul(UP, spec.lift)));
    const share = spec.even ? (m.radii[0] * m.radii[1] + m.radii[1] * m.radii[2] + m.radii[0] * m.radii[2]) / 0.75 : 1;
    for (let k = 0; k < Math.ceil(spec.per * share); k++) {
      const key = `${spec.seed}/${m.id}/${k}`;
      const w = spec.spread ?? 0.8;
      const turn = 2 * Math.PI * rnd(`${key}/turn`);
      const rise = -0.7 + 1.7 * rnd(`${key}/rise`);
      const d = spec.even ? ([Math.sqrt(1 - rise * rise) * Math.cos(turn), rise, Math.sqrt(1 - rise * rise) * Math.sin(turn)] as Vec) : unit(add(lean, [sway(`${key}/x`) * w, sway(`${key}/y`) * w * 0.6, sway(`${key}/z`) * w]));
      const reach = reachOf(plant, m, d);
      const p = add(m.centre, mul(d, Math.max(reach - spec.sinkM, reach * 0.5)));
      const front = add(p, mul(d, spec.sinkM + 0.03));
      if (masses.some((other) => { if (other === m) return false; const away = sub(front, other.centre); const far = len(away); return depthIn(other, front) < 1.3 && far < reachOf(plant, other, unit(away)); })) continue;
      const normal = unit([0, 1, 2].reduce((sum, i) => add(sum, mul(m.axes[i]!, dot(d, m.axes[i]!) / m.radii[i]! ** 2)), [0, 0, 0] as Vec));
      const out = unit(add(mul(normal, 1 - (spec.hang ?? 0)), mul(UP, -(spec.hang ?? 0))));
      sites.push({ key, p, axis: out, out, r: 0, bone: m.bone, order: 0, exposure: exposure(plant, p) });
    }
  }
  return spec.most === undefined ? sites : [...sites].sort((a, b) => rnd(`${a.key}/take`) - rnd(`${b.key}/take`)).slice(0, spec.most).sort((a, b) => (a.key < b.key ? -1 : 1));
}

/** 🎨️ The crown masses of one material in `groups` groups by how early they turn: the most exposed (outside and on top, with a little chance) first. Returns for every group the whole ids of its masses over all scales, ready for the `ids` of a tissue: a crown then colours and thins unevenly. */
export function turning(plant: Plant, material: Slug, groups: number, seed: string, chance = 0.3): string[][] {
  const score = new Map<Slug, number>();
  for (const s of SCALES) for (const m of plant.levels[s].masses) if (m.material === material && !score.has(m.id)) score.set(m.id, exposure(plant, m.centre) + chance * sway(`${seed}/turn/${m.id}`));
  const ranked = [...score].sort((a, b) => b[1] - a[1]).map(([id]) => id);
  return Array.from({ length: groups }, (_, k) => ranked.filter((_, i) => Math.floor((i * groups) / ranked.length) === k).map((id) => `${id}$`));
}

/** 🥚️ The plant with the inside of its crown as one more mass at every scale, for growing wood: crown masses that only form a shell (a dome, a clipped ball) draw every branch along the surface, so the body they enclose is added as an ellipsoid about the crown centre, `share` of the crown radius wide and of its height high, lifted by `liftM`. Attraction points then fill the whole volume and the branches radiate through it. Use the result for `grow` only. */
export function filled(plant: Plant, share: number, liftM = 0): Plant {
  const { centre, radius, base, top } = plant.crown;
  const inside = (scale: Scale): Mass => ({ id: `inside-${scale}`, bone: plant.asset.rig.root, material: "inside", centre: [centre[0], (base + top) / 2 + liftM, centre[2]], axes: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], radii: [radius * share, ((top - base) / 2) * share, radius * share] });
  return { ...plant, levels: Object.fromEntries(SCALES.map((s) => [s, { ...plant.levels[s], masses: [inside(s), ...plant.levels[s].masses] }])) as unknown as Plant["levels"] };
}

/** 🕳️ The crown masses no wood reaches: those without a station of the asset's wood or of the given twigs inside them (within `depth` of the ellipsoid, 1 its surface). Such a mass hangs in the air once its neighbours have fallen; print them and grow the wood until none is left. */
export function unreached(plant: Plant, scale: Scale, twigs: readonly Twig[], depth = 1): Slug[] {
  const axes: readonly (readonly Vec[])[] = [...plant.levels[scale].wood.map((w) => w.path), ...twigs.map((t) => t.path)];
  const dense = axes.flatMap((path) => path.flatMap((p, i) => (i === 0 ? [p] : [0.25, 0.5, 0.75, 1].map((t) => add(mul(path[i - 1]!, 1 - t), mul(p, t))))));
  return plant.levels[scale].masses.filter((m) => !dense.some((p) => depthIn(m, p) < depth)).map((m) => m.id);
}

/** 🪡️ One shoot into every crown mass no wood reaches ({@link unreached}), from the nearest wood or twig behind it to the centre of the mass (`depth`: how deep a station must lie to count, default 0.8 of the ellipsoid; lower it when the masses are shown small), arriving outwards and a little to the sky; later shoots may fork from earlier ones. With them every mass of the crown is carried by wood, so a lobe never hangs in the air while the crown thins. Append the result to the grown wood. */
export function reaching(plant: Plant, scale: Scale, twigs: readonly Twig[], spec: { readonly seed: string; readonly tipRadiusM: number; readonly baseRadiusM?: number; readonly hostRadiusM?: number; readonly depth?: number; readonly sweep?: number }): Twig[] {
  const byId = new Map(plant.levels[scale].masses.map((m) => [m.id, m]));
  const targets = unreached(plant, scale, twigs, spec.depth ?? 0.8).map((id) => byId.get(id)!).map((m) => ({ key: `reach-${m.id}`, p: m.centre, axis: unit(add(mul(outward(plant, m.centre), 0.8), mul(UP, 0.4))) }));
  const tip = Math.max(spec.tipRadiusM, plant.levels[scale].featureM / 2);
  return spurs(plant, [...plant.levels[scale].wood, ...twigs], targets, { seed: spec.seed, back: 0.3, turn: 0.15, wander: 0.03, ...(spec.sweep === undefined ? {} : { sweep: spec.sweep }), chain: true, maxM: 3.5, hostRadiusM: spec.hostRadiusM ?? 0.12, baseRadiusM: spec.baseRadiusM ?? tip * 2, tipRadiusM: tip, slender: 24 }).twigs;
}

/** 🏁️ What the finisher of the maples, the sweetgum and the tulip tree adds to the kit: places on the outer face of the crown (so that fruit and blossom show in front of the leaf masses instead of hiding inside them) and crown sets in patches (so that autumn colour runs in limbs and flanks instead of level bands).
 *
 * @see ../kit/🟦️.ts — the kit
 */
import type { Vector2, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, cross, depthIn, dot, DOWN, exit, exposure, facing, featureOf, GOLDEN, local, mix, mul, outward, rad, rnd, square, stepped, sub, sway, turn, unit, UP, type Dress, type Mass, type Plant, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";

const spun = ([x, y, z, w]: readonly number[], [a, b, c]: Vec): Vec => {
  const [tx, ty, tz] = [2 * (y! * c - z! * b), 2 * (z! * a - x! * c), 2 * (x! * b - y! * a)];
  return [a + w! * tx + y! * tz - z! * ty, b + w! * ty + z! * tx - x! * tz, c + w! * tz + x! * ty - y! * tx];
};

/** 🔺️ The triangles of a polyhedral solid in the world at rest. */
function facets(plant: Plant, solid: VolumeSolid): (readonly [Vec, Vec, Vec])[] {
  if (solid.kind !== "polyhedron") return [];
  const frame = plant.frames[solid.bone]!;
  const { translation = [0, 0, 0], rotation, scale = [1, 1, 1] } = solid.transform ?? {};
  const points = solid.vertices.map((v): Vec => {
    const sized: Vec = [v[0] * scale[0], v[1] * scale[1], v[2] * scale[2]];
    const turned = rotation === undefined ? sized : spun(rotation, sized);
    const own: Vec = [turned[0] + translation[0], turned[1] + translation[1], turned[2] + translation[2]];
    return add(frame.o, add(mul(frame.u, own[0]), add(mul(frame.v, own[1]), mul(frame.w, own[2]))));
  });
  return solid.triangles.map(([i, j, k]) => [points[i]!, points[j]!, points[k]!] as const);
}

/** 🧊️ The polyhedral solids of a scale whose id `of` picks, each with its vertices and triangles in the world at rest. */
export function polyhedra(plant: Plant, scale: Scale, of: (id: string) => boolean): { readonly id: string; readonly bone: string; readonly points: Vec[]; readonly triangles: (readonly [Vec, Vec, Vec])[] }[] {
  const volume = plant.asset.volumes[`${scale}`];
  return (volume.status === "authored" ? volume.body : []).filter((solid) => solid.kind === "polyhedron" && of(solid.id)).map((solid) => {
    const triangles = facets(plant, solid);
    return { id: solid.id, bone: solid.bone, points: [...new Set(triangles.flat())], triangles };
  });
}

/** 🎯️ Where the ray from `from` along the unit `d` leaves a closed set of triangles: the farthest hit and the outward normal of its triangle, `undefined` when it misses. */
function pierce(triangles: readonly (readonly [Vec, Vec, Vec])[], from: Vec, d: Vec): { readonly p: Vec; readonly n: Vec } | undefined {
  let best: { t: number; n: Vec } | undefined;
  for (const [a, b, c] of triangles) {
    const [e1, e2] = [sub(b, a), sub(c, a)];
    const h = cross(d, e2);
    const det = dot(e1, h);
    if (Math.abs(det) < 1e-12) continue;
    const s = sub(from, a);
    const u = dot(s, h) / det;
    if (u < 0 || u > 1) continue;
    const q = cross(s, e1);
    const v = dot(d, q) / det;
    if (v < 0 || u + v > 1) continue;
    const t = dot(e2, q) / det;
    if (t > 1e-6 && (best === undefined || t > best.t)) { const n = unit(cross(e1, e2)); best = { t, n: dot(n, d) < 0 ? mul(n, -1) : n }; }
  }
  return best === undefined ? undefined : { p: add(from, mul(d, best.t)), n: best.n };
}

/** 🌐️ Places on the outer face of the crown: `count` points on the true surface of the crown masses (those `of` picks; a polyhedral mass is pierced by a ray from its centre, any other is taken as the ellipsoid of its box) that lie outside every other mass, turned away from the crown axis within `spreadDeg` (`down` leans them to the underside, negative to the top), sunk `sinkM` into their mass so that an organ set there touches it. A place points along the face normal; `from` and `to` bound the height share of the crown (0 base, 1 top). */
export function faceSites(plant: Plant, scale: Scale, count: number, spec: { readonly seed: string; readonly sinkM: number; readonly of?: (mass: Mass) => boolean; readonly spreadDeg?: number; readonly from?: number; readonly to?: number; readonly down?: number }): Site[] {
  const masses = plant.levels[scale].masses;
  const own = masses.filter(spec.of ?? (() => true));
  const volume = plant.asset.volumes[`${scale}`];
  const solids = new Map((volume.status === "authored" ? volume.body : []).map((solid) => [solid.id, solid]));
  const shells = new Map<string, (readonly [Vec, Vec, Vec])[]>();
  const spread = Math.tan(((spec.spreadDeg ?? 55) * Math.PI) / 180);
  const found: Site[] = [];
  for (let round = 0; found.length < count && round < 60; round++)
    for (const m of own) {
      if (found.length >= count) break;
      const key = `${spec.seed}/${m.id}/${round}`;
      if (rnd(`${key}/try`) > count / own.length / 3 + 0.08) continue;
      const lean = unit(add(outward(plant, m.centre), mul(UP, (m.centre[1] - plant.crown.centre[1]) / Math.max(plant.crown.top - plant.crown.centre[1], 1e-6))));
      const d = unit(add(add(lean, [sway(`${key}/x`) * spread, sway(`${key}/y`) * spread, sway(`${key}/z`) * spread]), mul(UP, -(spec.down ?? 0))));
      let shell = shells.get(m.id);
      if (shell === undefined) shells.set(m.id, (shell = facets(plant, solids.get(m.id)!)));
      const hit = shell.length > 0 ? pierce(shell, m.centre, d) : { p: add(m.centre, mul(d, exit(m, m.centre, d))), n: d };
      if (hit === undefined) continue;
      const { p, n } = hit;
      const share = (p[1] - plant.crown.base) / Math.max(plant.crown.top - plant.crown.base, 1e-6);
      if (share < (spec.from ?? 0) || share > (spec.to ?? 1)) continue;
      const probe = add(p, mul(n, 0.06));
      if (masses.some((o) => o !== m && depthIn(o, probe) < 1)) continue;
      if (found.some((s) => Math.hypot(...sub(s.p, p)) < 0.25)) continue;
      found.push({ key, p: sub(p, mul(n, spec.sinkM)), axis: n, out: n, r: 0, bone: m.bone, order: 0, exposure: exposure(plant, p) });
    }
  return found;
}

/** 🧩️ The crown masses `of` a plant as `shares.length` disjoint sets of whole ids (`id$`), in patches: every mass gets a score from its height in the crown and from two waves that wind about the crown axis (so that a patch is a limb or a flank, never a level band), and the masses are dealt to the sets by score, the highest first, in the given shares. `height` weighs the height (0 none, 1 mostly height); the same masses fall into the same sets at every scale. */
export function patchSets(plant: Plant, of: (mass: Mass) => boolean, shares: readonly number[], spec: { readonly seed: string; readonly height: number; readonly lobes?: number }): string[][] {
  const phase = rnd(`${spec.seed}/phase`) * 6.283;
  const lobes = spec.lobes ?? 3;
  const score = (c: Vec): number => {
    const h = (c[1] - plant.crown.base) / Math.max(plant.crown.top - plant.crown.base, 1e-6);
    const az = Math.atan2(c[2] - plant.crown.centre[2], c[0] - plant.crown.centre[0]);
    return spec.height * h + (1 - spec.height) * (0.5 + 0.3 * Math.sin(lobes * az + phase + 5 * h) + 0.2 * Math.sin((lobes + 2) * az - 2 * phase - 9 * h));
  };
  const sets: string[][] = shares.map(() => []);
  const seen = new Map<string, number>();
  for (const s of [50, 100, 200, 500] as const) for (const m of plant.levels[s].masses) if (of(m) && !seen.has(m.id)) seen.set(m.id, score(m.centre));
  const ranked = [...seen].sort((a, b) => b[1] - a[1]);
  const total = shares.reduce((a, b) => a + b, 0);
  let [k, upTo] = [0, (shares[0]! / total) * ranked.length];
  ranked.forEach(([id], i) => {
    while (i >= upTo && k < shares.length - 1) upTo += (shares[++k]! / total) * ranked.length;
    sets[k]!.push(`${id}$`);
  });
  return sets;
}

/** 📏️ The share of a point's height in the crown, 0 at the base and 1 at the top. */
export const heightShare = (plant: Plant, p: Vec): number => (p[1] - plant.crown.base) / Math.max(plant.crown.top - plant.crown.base, 1e-6);

/** 🧭️ Whether a place faces away from the crown axis rather than into the crown. */
export const outwardFacing = (plant: Plant, site: Site): boolean => dot(site.out, outward(plant, site.p)) > -0.2;

const nearestOn = (path: readonly Vec[], radii: readonly number[], p: Vec): { readonly q: Vec; readonly gap: number; readonly r: number } => {
  let best = { q: path[0]!, gap: Infinity, r: radii[0]! };
  for (let i = 0; i + 1 < path.length; i++) {
    const [a, b] = [path[i]!, path[i + 1]!];
    const ab = sub(b, a);
    const t = Math.max(0, Math.min(1, dot(sub(p, a), ab) / Math.max(dot(ab, ab), 1e-12)));
    const q = add(a, mul(ab, t));
    const r = radii[i]! + (radii[i + 1]! - radii[i]!) * t;
    const gap = Math.hypot(...sub(p, q)) - r;
    if (gap < best.gap) best = { q, gap, r };
  }
  return best;
};

/** 🌱️ Grown branches made to start in wood: a branch whose first point lies outside every limb of the plant and every other rooted branch (the kit bends the outer share of a parent after its forks are set, which leaves the forks of that share in the air) gets the nearest point on the centre line of the nearest of them as its new first point; the limbs of the plant are tried first, so a branch within 0.6 m of a limb roots in the limb rather than in a bent parent. With `deep` (the ids of the limbs authored as polyhedra, whose true run the kit knows only as a coarse centre line) a branch that leaves such a limb starts at the middle of the true limb next to it (the mean of the vertices about the nearest vertex), and every other branch waits for its parent. Order and keys stay. */
export function rooted(plant: Plant, scale: Scale, twigs: readonly Twig[], deep?: (id: string) => boolean): Twig[] {
  const wood = plant.levels[scale].wood.map((w) => ({ path: w.path, radii: w.radii }));
  const vertices = deep === undefined ? [] : polyhedra(plant, scale, deep).flatMap((shell) => shell.points);
  const far = (a: Vec, b: Vec): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  const core = (p: Vec, r: number): Vec | undefined => {
    let near: Vec | undefined;
    let least = Infinity;
    for (const v of vertices) { const d = far(v, p); if (d < least) { least = d; near = v; } }
    if (near === undefined) return undefined;
    const ring = vertices.filter((v) => far(v, near!) <= 2.5 * r + 0.01);
    return mul(ring.reduce((sum, v) => add(sum, v), [0, 0, 0] as Vec), 1 / ring.length);
  };
  const done = new Map<number, Twig>();
  let moved = 0;
  for (let pass = 0; done.size < twigs.length && pass < 12; pass++) {
    const hosts = [...wood, ...[...done.values()]];
    const last = pass === 11;
    twigs.forEach((t, i) => {
      if (done.has(i) || (deep !== undefined && t.order > pass + 1 && !last)) return;
      const start = t.path[0]!;
      const held = hosts.map((h, k) => ({ ...nearestOn(h.path, h.radii, start), own: k < wood.length })).sort((a, b) => a.gap - b.gap)[0]!;
      const middle = t.order === 1 && held.own && held.gap < 0.3 ? core(start, held.r) : undefined;
      if (middle !== undefined) {
        if (far(middle, start) > 0.004) { done.set(i, { ...t, path: [middle, ...t.path], radii: [t.radii[0]!, ...t.radii], lengthM: t.lengthM + far(start, middle) }); moved++; } else done.set(i, t);
      } else if (held.gap <= -0.002) done.set(i, t);
      else if (held.gap < 0.6 || last) {
        const path = [held.q, ...t.path];
        done.set(i, { ...t, path, radii: [Math.min(t.radii[0]!, held.r), ...t.radii], lengthM: t.lengthM + far(start, held.q) });
        moved++;
      }
    });
  }
  if (process.env["F03_VERBOSE"] !== undefined) console.log(`rooted 1:${scale}: ${moved} of ${twigs.length} branches re-rooted`);
  return twigs.map((t, i) => done.get(i) ?? t);
}

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;

/** 🌼️ Flower clusters down the end of a shoot, one solid a place: a dome of `widthM` by `heightM` beside the shoot end, standing up by `rise` (0 as the place points, 1 plumb), repeated `count` times on a spiral back along the shoot every `pitchM` (the end bud and the side buds below it). The dome is sunk in the bark, so every copy touches the shoot as long as the shoot runs straight over `count` × `pitchM`. */
export function domes(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly widthM: number; readonly heightM: number; readonly count: number; readonly pitchM: number; readonly rise: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const size = 0.85 + 0.3 * rnd(`${site.key}/dome`);
    const [w, h] = [Math.max(spec.widthM * size, feature) / 2, Math.max(spec.heightM * size, feature) / 2];
    const side = turn(square(site.axis, UP), site.axis, rnd(`${site.key}/dome-side`) * 6.283);
    const up = unit(mix(side, UP, spec.rise));
    return { ...blob(plant, site.bone, add(site.p, mul(side, Math.max(w * 0.45, site.r))), up, site.axis, [h, w, w], spec, i + 1), repeat: stepped(frame, spec.count, site.p, mul(site.axis, -1), GOLDEN, spec.pitchM) };
  });
}

/** 🍃️ A tuft of leaves at the end of a shoot, one solid a place: `count` blades of an outline on a spiral back along the shoot every `pitchM`, standing `spreadDeg` off it and hanging by `droop`. */
export function tufts(plant: Plant, _scale: Scale, sites: readonly Site[], spec: Dress & { readonly blade: readonly Vector2[]; readonly count: number; readonly pitchM: number; readonly spreadDeg: number; readonly droop?: number; readonly stepDeg?: number }): VolumeSolid[] {
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const axis = site.axis;
    const side = turn(square(axis, UP), axis, rnd(`${site.key}/leaf`) * 6.283);
    const lay = unit(mix(turn(axis, cross(axis, side), -rad(spec.spreadDeg + 10 * sway(`${site.key}/spread`))), DOWN, spec.droop ?? 0));
    const size = q4(0.85 + 0.3 * rnd(`${site.key}/size`));
    const p = local(frame, site.p);
    return { id: `${spec.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: spec.material, role: spec.role ?? ("body" as const), tone: spec.tone, sheet: true, kind: "extrude" as const, profile: spec.blade as Vector2[], plane: "xy" as const, from: -0.0003, to: 0.0003, transform: { translation: [q4(p[0]), q4(p[1]), q4(p[2])] as [number, number, number], rotation: facing(frame, lay, cross(axis, side)), scale: [size, size, 1] as [number, number, number] }, repeat: stepped(frame, spec.count, site.p, mul(axis, -1), spec.stepDeg === undefined ? GOLDEN : rad(spec.stepDeg), spec.pitchM) };
  });
}

/** 🚁️ A bunch of winged fruits spread on the face of the crown, one organ of two solids a place: a low dome of `bodyM` across that lies on the face (the bunch as it reads from afar: single wings of a few centimetres vanish on a tree of twenty metres), and on it `count` wings of `wingM` by `widthM` as sheets about the direction the place points, tilted out of the face by `tiltDeg` (`<prefix>body-NNN`, `<prefix>-NNN`). */
export function bunches(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly wingM: number; readonly widthM: number; readonly count: number; readonly tiltDeg: number; readonly bodyM: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const [wing, width] = [Math.max(spec.wingM, feature), Math.max(spec.widthM, feature)];
  return sites.flatMap((site, i) => {
    const frame = plant.frames[site.bone]!;
    const d = site.out;
    const flat = turn(square(d, UP), d, rnd(`${site.key}/bunch`) * 6.283);
    const lean = unit(add(mul(flat, Math.cos(rad(spec.tiltDeg))), mul(d, Math.sin(rad(spec.tiltDeg)))));
    const size = 0.85 + 0.3 * rnd(`${site.key}/bunch-size`);
    const r = (spec.bodyM * size) / 2;
    return [
      blob(plant, site.bone, add(site.p, mul(d, r * 0.15)), d, flat, [Math.max(r * 0.4, feature), r, r], { ...spec, prefix: `${spec.prefix}body` }, i + 1),
      { ...blob(plant, site.bone, add(add(site.p, mul(d, r * 0.3)), mul(lean, wing * size * 0.46)), lean, cross(d, lean), [(wing * size) / 2, (width * size) / 2, Math.max(width / 30, 0.0004)], spec, i + 1), repeat: stepped(frame, spec.count, add(site.p, mul(d, r * 0.3)), d, (2 * Math.PI) / spec.count + 0.3 * sway(`${site.key}/bunch-step`)) },
    ];
  });
}

/** 🟤️ A round fruit at each place, one organ of two solids: a short stalk from 4 cm inside what carries the place, and a ball of `radiusM` whose centre lies `outM` beyond the place along the direction it points and `dropM` below it (`<prefix>stalk-NNN`, `<prefix>-NNN`). */
export function knobs(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly radiusM: number; readonly outM: number; readonly dropM: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const r = Math.max(spec.radiusM, feature / 2);
  return sites.flatMap((site, i) => {
    const centre = add(add(site.p, mul(site.out, spec.outM)), mul(DOWN, spec.dropM));
    const frame = plant.frames[site.bone]!;
    const [p0, p1] = [local(frame, sub(site.p, mul(site.out, 0.04))), local(frame, centre)];
    return [
      { id: `${spec.prefix}stalk-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: spec.material, role: spec.role ?? ("body" as const), tone: spec.tone, kind: "capsule" as const, p0: [q4(p0[0]), q4(p0[1]), q4(p0[2])] as [number, number, number], p1: [q4(p1[0]), q4(p1[1]), q4(p1[2])] as [number, number, number], r0: q4(feature / 2), r1: q4(feature / 2) },
      blob(plant, site.bone, centre, UP, site.out, [r, r, r], spec, i + 1),
    ];
  });
}

/** 🌷️ An upright cup flower at each place, one organ of two solids: the cup of `heightM` by `widthM` standing plumb on the place and a flat band of the second dress around its base (`<cup prefix>-NNN`, `<band prefix>-NNN`). */
export function cups(plant: Plant, scale: Scale, sites: readonly Site[], spec: { readonly cup: Dress; readonly band: Dress; readonly heightM: number; readonly widthM: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const [h, w] = [Math.max(spec.heightM, feature) / 2, Math.max(spec.widthM, feature) / 2];
  return sites.flatMap((site, i) => {
    const size = 0.85 + 0.3 * rnd(`${site.key}/cup`);
    const lean = unit(mix(UP, site.out, 0.25));
    const side = square(lean, site.out);
    return [
      blob(plant, site.bone, add(site.p, mul(lean, h * size * 0.9)), lean, side, [h * size, w * size, w * size], spec.cup, i + 1),
      blob(plant, site.bone, add(site.p, mul(lean, h * size * 0.1)), lean, side, [Math.max(h * size * 0.45, feature), w * size * 1.04, w * size * 1.04], spec.band, i + 1),
    ];
  });
}

/** 🌽️ An upright spindle at each place, one solid: `heightM` by `widthM`, standing plumb with its foot in what carries the place. */
export function spindles(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly heightM: number; readonly widthM: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const [h, w] = [Math.max(spec.heightM, feature) / 2, Math.max(spec.widthM, feature) / 2];
  return sites.map((site, i) => {
    const size = 0.85 + 0.3 * rnd(`${site.key}/spindle`);
    const lean = unit(mix(UP, site.out, 0.2));
    return blob(plant, site.bone, add(site.p, mul(lean, h * size * 0.7)), lean, square(lean, site.out), [h * size, w * size, w * size], spec, i + 1);
  });
}

/** 🍂️ Fallen leaves scattered under the crown, out to `radiusM` about the foot of the crown axis: `rings` loose rings of flat leaves of `leafM` by `widthM`, each ring one repeated sheet of the role `ground` about its own centre (anywhere within the inner 45 % of the radius, so that the rings cross and no concentric order shows), closed all the way round with an even step. Denser towards the stem like a real leaf fall. The bone is the root of the rig. */
export function fallen(plant: Plant, scale: Scale, spec: Dress & { readonly radiusM: number; readonly rings: number; readonly leafM: number; readonly widthM: number; readonly density?: number; readonly thicknessM?: number }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  const frame = plant.frames[bone]!;
  const centre: Vec = [plant.crown.centre[0], 0, plant.crown.centre[2]];
  const thick = spec.thicknessM ?? 0.002;
  const leaf = Math.max(spec.leafM, featureOf(scale) * 1.2);
  const width = Math.max(spec.widthM, featureOf(scale));
  return Array.from({ length: spec.rings }, (_, i) => {
    const key = `${spec.prefix}/fallen/${i}`;
    const off = spec.radiusM * 0.45 * Math.sqrt(rnd(`${key}/off`));
    const turnTo = rnd(`${key}/to`) * 6.283;
    const origin = add(centre, [Math.cos(turnTo) * off, 0, Math.sin(turnTo) * off]);
    const r = Math.max(leaf, (spec.radiusM - off) * (0.12 + 0.88 * Math.sqrt((i + rnd(`${key}/r`)) / spec.rings)));
    const count = Math.max(3, Math.min(200, Math.round(((2 * Math.PI * r) / (leaf * 2.6)) * (spec.density ?? 1) * (0.7 + 0.6 * rnd(`${key}/n`)))));
    const yaw = rnd(`${key}/yaw`) * 6.283;
    const lay: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    const start = rnd(`${key}/start`) * 6.283;
    return { ...blob(plant, bone, add(origin, [r * Math.cos(start), thick / 2, r * Math.sin(start)]), lay, cross(lay, UP), [leaf / 2, width / 2, thick / 2], { ...spec, role: spec.role ?? ("ground" as const) }, i + 1), repeat: stepped(frame, count, origin, UP, (2 * Math.PI) / count) };
  });
}

/** 🪝️ A branch into every crown mass that no wood enters: for each mass (those `of` picks) whose inner `share` of the ellipsoid holds no point of a limb or branch, one gently bowed branch from the nearest wood to the centre of the mass, as thick as its length over `slender` allows and never thicker than 0.7 of its host, tapering to `tipRadiusM`. A mass that grows from small or shrinks then always has wood inside it, and the bare crown gets the branch that carried those leaves. The new branches host the later ones. */
export function carriers(plant: Plant, scale: Scale, twigs: readonly Twig[], spec: { readonly seed: string; readonly share: number; readonly tipRadiusM: number; readonly slender?: number; readonly of?: (mass: Mass) => boolean; readonly from?: (id: string) => boolean }): Twig[] {
  const tip = Math.max(spec.tipRadiusM, featureOf(scale) / 2);
  type Host = { readonly bone: string; readonly path: readonly Vec[]; readonly radii: readonly number[] };
  const dense = (h: Host): Host => {
    const [path, radii]: [Vec[], number[]] = [[], []];
    for (let i = 0; i + 1 < h.path.length; i++) {
      const n = Math.max(1, Math.ceil(Math.hypot(...sub(h.path[i + 1]!, h.path[i]!)) / 0.1));
      for (let k = 0; k < n; k++) { path.push(mix(h.path[i]!, h.path[i + 1]!, k / n)); radii.push(h.radii[i]! + ((h.radii[i + 1]! - h.radii[i]!) * k) / n); }
    }
    path.push(h.path.at(-1)!); radii.push(h.radii.at(-1)!);
    return { bone: h.bone, path, radii };
  };
  const hosts: Host[] = [...plant.levels[scale].wood.filter((w) => spec.from?.(w.id) ?? !w.id.startsWith("root")), ...twigs].map(dense);
  const made: Twig[] = [];
  const masses = plant.levels[scale].masses.filter((m) => Math.min(...m.radii) > 0.02 && (spec.of?.(m) ?? true));
  for (const m of masses) {
    let best: { readonly q: Vec; readonly r: number; readonly bone: string; readonly d: number } | undefined;
    let inside = false;
    for (const h of hosts) {
      for (let i = 0; i < h.path.length && !inside; i++) {
        const p = h.path[i]!;
        if (depthIn(m, p) <= spec.share) inside = true;
        const d = Math.hypot(...sub(p, m.centre));
        if (h.radii[i]! >= tip && (best === undefined || d < best.d)) best = { q: p, r: h.radii[i]!, bone: h.bone, d };
      }
      if (inside) break;
    }
    if (inside || best === undefined) continue;
    const length = best.d;
    const r0 = Math.max(tip, Math.min(best.r * 0.7, length / (spec.slender ?? 24) / 2));
    const bow = mul(UP, 0.06 * length * (0.5 + rnd(`${spec.seed}/carrier/${m.id}`)));
    const path = [0, 1, 2, 3, 4].map((k) => add(mix(best!.q, m.centre, k / 4), mul(bow, Math.sin((Math.PI * k) / 4))));
    const twig: Twig = { key: `${spec.seed}/${scale}/carrier/${m.id}`, bone: best.bone, order: 2, path, radii: [0, 1, 2, 3, 4].map((k) => r0 + ((tip - r0) * k) / 4), lengthM: length };
    made.push(twig);
    hosts.push(dense(twig));
  }
  if (process.env["F03_VERBOSE"] !== undefined) console.log(`carriers 1:${scale}: ${made.length} of ${masses.length} masses got a branch`);
  return made;
}

/** 🫧️ The clipped or grown skin of a foliage mass as places: evergreen shrubs carry their seasons on the surface of an opaque mass, so shoots, racemes and fruit are set on the true surface of the solid of the asset, not on grown twigs.
 *
 * @see ../kit/🟦️.ts — the season kit whose organs take these places
 */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, cross, dot, exposure, len, mul, rnd, sub, unit, world, UP, type Dress, type Plant, type Scale, type Site, type Vec } from "../kit/🟦️.ts";

/** 🔺️ A triangle of a skin in the world: corners, outward unit normal and area. */
export type Facet = { readonly a: Vec; readonly b: Vec; readonly c: Vec; readonly n: Vec; readonly area: number };
/** 🫧️ The skin of one solid: its facets, bone, centre and total area. */
export type Skin = { readonly id: Slug; readonly bone: Slug; readonly centre: Vec; readonly facets: readonly Facet[]; readonly area: number };

const spin = (q: readonly number[], v: Vec): Vec => {
  const u: Vec = [q[0]!, q[1]!, q[2]!];
  const t = mul(cross(u, v), 2);
  return add(add(v, mul(t, q[3]!)), cross(u, t));
};

/** 🌍️ A point of the own frame of a solid in the world, at rest. */
export function placed(plant: Plant, solid: VolumeSolid, p: Vec): Vec {
  const t = solid.transform;
  const s = t?.scale ?? [1, 1, 1];
  const scaled: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]];
  return world(plant.frames[solid.bone]!, add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]));
}

const facet = (a: Vec, b: Vec, c: Vec, centre: Vec): Facet | undefined => {
  const normal = cross(sub(b, a), sub(c, a));
  const area = len(normal) / 2;
  if (area < 1e-9) return undefined;
  const n = unit(normal);
  const mid = mul(add(add(a, b), c), 1 / 3);
  return { a, b, c, n: dot(n, sub(mid, centre)) < 0 ? mul(n, -1) : n, area };
};

const superEllipse = (rx: number, ry: number, exponent: number, angle: number): [number, number] => {
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  const k = 2 / exponent;
  return [rx * Math.sign(c) * Math.abs(c) ** k, ry * Math.sign(s) * Math.abs(s) ** k];
};

/** 🫧️ The skin of the solid `id` of a scale: the triangles of a polyhedron, an ellipsoid as `rings` by `2·rings` quads, a revolve by its profile, a loft by its sections (super-ellipses of their `exponent`), an extrusion by its faces and sides. */
export function skinOf(plant: Plant, scale: Scale, id: Slug, rings = 14): Skin {
  const volume = plant.asset.volumes[`${scale}`];
  const solid = volume.status === "authored" ? volume.body.find((s) => s.id === id) : undefined;
  if (solid === undefined) throw new Error(`${plant.id} 1:${scale}: no solid "${id}"`);
  const grid = (rows: number, columns: number, at: (i: number, j: number) => Vec, closed: boolean): Vec[][] => Array.from({ length: rows + 1 }, (_, i) => Array.from({ length: columns + (closed ? 0 : 1) }, (_, j) => placed(plant, solid, at(i, j))));
  const quads = (points: Vec[][], closed: boolean): [Vec, Vec, Vec][] => points.slice(1).flatMap((row, i) => row.flatMap((p, j) => {
    const k = (j + 1) % row.length;
    if (!closed && j === row.length - 1) return [];
    return [[points[i]![j]!, points[i]![k]!, p], [points[i]![k]!, row[k]!, p]] as [Vec, Vec, Vec][];
  }));
  let triangles: [Vec, Vec, Vec][];
  if (solid.kind === "polyhedron") {
    const vertices = solid.vertices.map((v) => placed(plant, solid, v));
    triangles = solid.triangles.map(([i, j, k]) => [vertices[i]!, vertices[j]!, vertices[k]!]);
  } else if (solid.kind === "ellipsoid") {
    triangles = quads(grid(rings, rings * 2, (i, j) => {
      const [polar, turn] = [(Math.PI * i) / rings, (Math.PI * j) / rings];
      return [solid.radii[0] * Math.sin(polar) * Math.cos(turn), solid.radii[1] * Math.cos(polar), solid.radii[2] * Math.sin(polar) * Math.sin(turn)];
    }, true), true);
  } else if (solid.kind === "revolve") {
    const axis = unit(solid.axis);
    const side = unit(cross(axis, Math.abs(axis[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]));
    const other = cross(axis, side);
    triangles = quads(grid(solid.profile.length - 1, rings * 2, (i, j) => {
      const [along, r] = solid.profile[i]!;
      const turn = (Math.PI * j) / rings;
      return add(add(solid.origin, mul(axis, along)), add(mul(side, r * Math.cos(turn)), mul(other, r * Math.sin(turn) * (solid.lateralScale ?? 1))));
    }, true), true);
  } else if (solid.kind === "loft") {
    const steps = rings * 4;
    const points = grid(solid.sections.length - 1, steps, (i, j) => {
      const section = solid.sections[i]!;
      const [x, y] = superEllipse(section.rx, section.ry, (section as { exponent?: number }).exponent ?? 2, (2 * Math.PI * j) / steps);
      const own: Vec = [x, y, 0];
      return add(section.at, section.rotation ? spin(section.rotation, own) : own);
    }, true);
    const cap = (row: Vec[]): [Vec, Vec, Vec][] => {
      const mid = mul(row.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / row.length);
      return row.map((p, j) => [mid, p, row[(j + 1) % row.length]!] as [Vec, Vec, Vec]);
    };
    triangles = [...quads(points, true), ...cap(points[0]!), ...cap(points[points.length - 1]!)];
  } else if (solid.kind === "extrude") {
    const lift = (q: readonly [number, number], d: number): Vec => (solid.plane === "xy" ? [q[0], q[1], d] : solid.plane === "yz" ? [d, q[0], q[1]] : [q[1], d, q[0]]);
    const mid: [number, number] = [solid.profile.reduce((sum, q) => sum + q[0], 0) / solid.profile.length, solid.profile.reduce((sum, q) => sum + q[1], 0) / solid.profile.length];
    const corners = (d: number): Vec[] => solid.profile.map((q) => placed(plant, solid, lift(q, d)));
    const [near, far] = [corners(solid.from), corners(solid.to)];
    triangles = [...[solid.from, solid.to].flatMap((d) => corners(d).map((q, j, all) => [placed(plant, solid, lift(mid, d)), q, all[(j + 1) % all.length]!] as [Vec, Vec, Vec])), ...near.flatMap((q, j) => { const k = (j + 1) % near.length; return [[q, near[k]!, far[j]!], [near[k]!, far[k]!, far[j]!]] as [Vec, Vec, Vec][]; })];
  } else throw new Error(`${plant.id} 1:${scale}: the skin of a ${solid.kind} ("${id}") is not read`);
  const all = triangles.flat();
  const centre = mul(all.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / all.length);
  const facets = triangles.flatMap(([a, b, c]) => facet(a, b, c, centre) ?? []);
  return { id, bone: solid.bone, centre, facets, area: facets.reduce((sum, f) => sum + f.area, 0) };
}

/** 📍️ A place on a skin: the kit's {@link Site} whose `axis` is the outward normal. */
export type Spot = Site & { readonly n: Vec; readonly skin: Slug };

/** 🎯️ Up to `count` places scattered over skins: uniform by area, weighted by `weight` (0 never to 1 always) of point and normal, no two nearer than `apartM`; `out` leans the direction the organ points from the normal towards the sky by `lift` (0 normal, 1 plumb up). The same seed gives the same places, and a larger count keeps the places of a smaller one. */
export function scatter(plant: Plant, skins: readonly Skin[], spec: { readonly seed: string; readonly count: number; readonly apartM: number; readonly lift?: number; readonly weight?: (p: Vec, n: Vec, skin: Skin) => number; readonly inside?: readonly Skin[] }): Spot[] {
  const total = skins.reduce((sum, s) => sum + s.area, 0);
  const spots: Spot[] = [];
  const cell = Math.max(spec.apartM, 1e-3);
  const taken = new Map<string, Vec[]>();
  const keyOf = (p: Vec): [number, number, number] => [Math.floor(p[0] / cell), Math.floor(p[1] / cell), Math.floor(p[2] / cell)];
  const free = (p: Vec): boolean => {
    const [x, y, z] = keyOf(p);
    for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) for (let k = -1; k <= 1; k++) for (const q of taken.get(`${x + i},${y + j},${z + k}`) ?? []) if (len(sub(p, q)) < spec.apartM) return false;
    return true;
  };
  const cumulative: { skin: Skin; facet: Facet; upTo: number }[] = [];
  let run = 0;
  for (const skin of skins) for (const f of skin.facets) cumulative.push({ skin, facet: f, upTo: (run += f.area / total) });
  const pick = (u: number) => {
    let [lo, hi] = [0, cumulative.length - 1];
    while (lo < hi) { const mid = (lo + hi) >> 1; if (cumulative[mid]!.upTo < u) lo = mid + 1; else hi = mid; }
    return cumulative[lo]!;
  };
  const others = spec.inside ?? skins;
  for (let i = 0; spots.length < spec.count && i < spec.count * 30; i++) {
    const key = `${spec.seed}/${i}`;
    const { skin, facet: f } = pick(rnd(`${key}/f`));
    let [u, v] = [rnd(`${key}/u`), rnd(`${key}/v`)];
    if (u + v > 1) [u, v] = [1 - u, 1 - v];
    const p = add(f.a, add(mul(sub(f.b, f.a), u), mul(sub(f.c, f.a), v)));
    if (rnd(`${key}/w`) >= (spec.weight?.(p, f.n, skin) ?? 1)) continue;
    if (others.some((other) => other.id !== skin.id && buried(other, p))) continue;
    if (!free(p)) continue;
    const cellKey = keyOf(p).join(",");
    taken.set(cellKey, [...(taken.get(cellKey) ?? []), p]);
    const out = unit(add(mul(f.n, 1 - (spec.lift ?? 0)), mul(UP, spec.lift ?? 0)));
    spots.push({ key, p, axis: out, out, r: 0, bone: skin.bone, order: 1, exposure: exposure(plant, p), n: f.n, skin: skin.id });
  }
  return spots;
}

const boxes = new WeakMap<Skin, { lo: Vec; hi: Vec }>();
/** 🕳️ Whether a point lies inside the box of another skin drawn in by a tenth: such a place is covered by the neighbouring mass. */
export function buried(skin: Skin, p: Vec): boolean {
  let box = boxes.get(skin);
  if (box === undefined) {
    const points = skin.facets.flatMap((f) => [f.a, f.b, f.c]);
    const lo = [0, 1, 2].map((k) => Math.min(...points.map((q) => q[k]!))) as unknown as Vec;
    const hi = [0, 1, 2].map((k) => Math.max(...points.map((q) => q[k]!))) as unknown as Vec;
    boxes.set(skin, (box = { lo, hi }));
  }
  const { lo, hi } = box;
  const d = [0, 1, 2].map((k) => (p[k]! - (lo[k]! + hi[k]!) / 2) / ((hi[k]! - lo[k]!) / 2));
  return Math.hypot(d[0]!, d[1]!, d[2]!) < 0.9;
}

/** 🌫️ Smooth patchiness 0..1 at a point, from three hashed waves of the wavelength `sizeM`: makes colour and density mottled instead of even. */
export function mottle(p: Vec, sizeM: number, seed: string): number {
  let sum = 0;
  for (let k = 0; k < 3; k++) {
    const d = unit([rnd(`${seed}/${k}/x`) - 0.5, rnd(`${seed}/${k}/y`) - 0.5, rnd(`${seed}/${k}/z`) - 0.5]);
    sum += Math.sin((dot(p, d) / sizeM) * 6.283 + rnd(`${seed}/${k}/p`) * 6.283);
  }
  return Math.min(1, Math.max(0, 0.5 + sum / 4));
}

/** 🍂️ Shed leaves lying flat on the upper side of a ground solid of the asset (the mulch of the bed): `count` single leaves of `leafM` by `widthM`, each turned its own way, in mottled drifts; they touch the bed by construction. */
export function strew(plant: Plant, ground: Skin, spec: Dress & { readonly seed: string; readonly count: number; readonly apartM: number; readonly leafM: number; readonly widthM: number }): VolumeSolid[] {
  return scatter(plant, [ground], { seed: spec.seed, count: spec.count, apartM: spec.apartM, weight: (p, n) => (n[1] < 0.5 ? 0 : 0.25 + 0.75 * mottle(p, 0.5, spec.seed)) }).map((spot, i) => {
    const yaw = rnd(`${spot.key}/yaw`) * 6.283;
    const lay: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    const size = 0.85 + 0.3 * rnd(`${spot.key}/size`);
    return blob(plant, spot.bone, add(spot.p, [0, 0.0015, 0]), lay, cross(UP, lay), [(spec.leafM * size) / 2, (spec.widthM * size) / 2, 0.001], { ...spec, role: spec.role ?? "ground" }, i + 1);
  });
}

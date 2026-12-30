/** 🌴️ Craft helpers of modeller m13 on top of the season kit: irregular lumps, quad-strip blades, prisms, snow on flat blades and ids whose hash order is the order of growth.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧫️tissue/🟦️.ts — `ranksOf`, the order a share thins by
 */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { hashOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧫️tissue/🟦️.ts";
import { UP, add, cross, dot, len, local, mul, sub, sway, square, unit, world, type Dress, type Plant, type Scale, type Vec } from "../kit/🟦️.ts";

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: Vec): [number, number, number] => [q4(p[0]), q4(p[1]), q4(p[2])];
type Extra = { readonly sheet?: boolean; readonly slender?: boolean; readonly texture?: boolean };
const head = (dress: Dress, bone: Slug, n: number | string) => ({ id: `${dress.prefix}-${typeof n === "number" ? String(n).padStart(3, "0") : n}`, bone, material: dress.material, role: dress.role ?? ("body" as const), tone: dress.tone });

const PHI = (1 + Math.sqrt(5)) / 2;
const ICO: readonly Vec[] = ([[-1, PHI, 0], [1, PHI, 0], [-1, -PHI, 0], [1, -PHI, 0], [0, -1, PHI], [0, 1, PHI], [0, -1, -PHI], [0, 1, -PHI], [PHI, 0, -1], [PHI, 0, 1], [-PHI, 0, -1], [-PHI, 0, 1]] as Vec[]).map(unit);
const ICO_FACES: readonly (readonly [number, number, number])[] = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];

/** 🥔️ An irregular lump: an icosahedron with the semi-axes `radii` along `x`, the side `y` leans to and their cross product, every corner pushed in or out by up to `jitter` from the text key. */
export function lump(plant: Plant, bone: Slug, centre: Vec, x: Vec, radii: Vec, dress: Dress, n: number | string, key: string, jitter = 0.18, y: Vec = UP): VolumeSolid {
  const frame = plant.frames[bone]!;
  const a = unit(x);
  const b = square(a, y);
  const c = cross(a, b);
  const vertices = ICO.map((p, i) => {
    const k = 1 + jitter * sway(`${key}/${i}`);
    return v4(local(frame, add(centre, add(mul(a, p[0] * radii[0] * k), add(mul(b, p[1] * radii[1] * k), mul(c, p[2] * radii[2] * k))))));
  });
  return { ...head(dress, bone, n), kind: "polyhedron", vertices, triangles: ICO_FACES.map((f) => [f[0], f[1], f[2]] as [number, number, number]) };
}

/** 🧇️ A prism between two world rings of the same count (the first below, the second above along `normal`), closed by fans about their centroids. */
export function prism(plant: Plant, bone: Slug, lower: readonly Vec[], upper: readonly Vec[], normal: Vec, dress: Dress, n: number | string, extra: Extra = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  const count = lower.length;
  const mean = (ring: readonly Vec[]): Vec => mul(ring.reduce((s, p) => add(s, p), [0, 0, 0] as Vec), 1 / ring.length);
  const newell = lower.reduce((s, p, i) => add(s, cross(p, lower[(i + 1) % count]!)), [0, 0, 0] as Vec);
  const flip = dot(newell, normal) < 0;
  const order = (ring: readonly Vec[]): Vec[] => (flip ? [...ring].reverse() : [...ring]);
  const [lo, hi] = [order(lower), order(upper)];
  const vertices = [...lo, ...hi, mean(lo), mean(hi)].map((p) => v4(local(frame, p)));
  const triangles: [number, number, number][] = [];
  for (let i = 0; i < count; i++) {
    const j = (i + 1) % count;
    triangles.push([2 * count, j, i], [2 * count + 1, count + i, count + j], [i, j, count + j], [i, count + j, count + i]);
  }
  return { ...head(dress, bone, n), ...extra, kind: "polyhedron", vertices, triangles };
}

/** 🍃️ A blade as a quad strip: along the world `spine`, at every point the half width to either side along `side(i)`, `thicknessM` thick about the spine surface. `cup` lifts the edges by that share of the half width along the blade normal (a channelled or folded blade). */
export function blade(plant: Plant, bone: Slug, spine: readonly Vec[], halfWidths: readonly number[], side: (i: number) => Vec, thicknessM: number, dress: Dress, n: number | string, extra: Extra & { readonly cup?: number; readonly offset?: readonly number[] } = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  const { cup = 0, offset, ...flags } = extra;
  const vertices: [number, number, number][] = [];
  const m = spine.length;
  for (let i = 0; i < m; i++) {
    const d = unit(sub(spine[Math.min(i + 1, m - 1)]!, spine[Math.max(i - 1, 0)]!));
    const s = unit(sub(side(i), mul(d, dot(side(i), d))));
    const up = cross(s, d);
    const h = Math.max(halfWidths[i]!, 1e-4);
    const mid = add(spine[i]!, mul(s, (offset?.[i] ?? 0)));
    for (const t of [-0.5, 0.5]) for (const e of [-1, 0, 1]) vertices.push(v4(local(frame, add(mid, add(mul(s, e * h), mul(up, t * thicknessM + Math.abs(e) * cup * h))))));
  }
  const triangles: [number, number, number][] = [];
  const at = (i: number, top: number, e: number): number => i * 6 + top * 3 + e;
  for (let i = 0; i + 1 < m; i++) {
    for (const e of [0, 1]) {
      triangles.push([at(i, 1, e), at(i, 1, e + 1), at(i + 1, 1, e + 1)], [at(i, 1, e), at(i + 1, 1, e + 1), at(i + 1, 1, e)]);
      triangles.push([at(i, 0, e), at(i + 1, 0, e + 1), at(i, 0, e + 1)], [at(i, 0, e), at(i + 1, 0, e), at(i + 1, 0, e + 1)]);
    }
    triangles.push([at(i, 0, 2), at(i + 1, 0, 2), at(i + 1, 1, 2)], [at(i, 0, 2), at(i + 1, 1, 2), at(i, 1, 2)]);
    triangles.push([at(i, 0, 0), at(i + 1, 1, 0), at(i + 1, 0, 0)], [at(i, 0, 0), at(i, 1, 0), at(i + 1, 1, 0)]);
  }
  for (const e of [0, 1]) {
    triangles.push([at(0, 0, e), at(0, 0, e + 1), at(0, 1, e + 1)], [at(0, 0, e), at(0, 1, e + 1), at(0, 1, e)]);
    triangles.push([at(m - 1, 0, e), at(m - 1, 1, e + 1), at(m - 1, 0, e + 1)], [at(m - 1, 0, e), at(m - 1, 1, e), at(m - 1, 1, e + 1)]);
  }
  return { ...head(dress, bone, n), ...flags, kind: "polyhedron", vertices, triangles };
}

/** ❄️ Snow on the flat blades of the asset: every two-ring polyhedron chosen by `pick` whose face lies within `maxSlopeDeg` of level gets a slab of `depthM` on its upper ring, drawn in by `inset`. */
export function snowOnBlades(plant: Plant, scale: Scale, pick: (solid: VolumeSolid) => boolean, spec: Dress & { readonly depthM: number; readonly maxSlopeDeg: number; readonly inset: number; readonly every?: number }): VolumeSolid[] {
  const volume = plant.asset.volumes[`${scale}`];
  if (volume.status !== "authored") return [];
  const out: VolumeSolid[] = [];
  let seen = 0;
  for (const solid of volume.body) {
    if (solid.kind !== "polyhedron" || !pick(solid) || solid.vertices.length % 2 !== 0 || solid.transform !== undefined) continue;
    const frame = plant.frames[solid.bone]!;
    const count = solid.vertices.length / 2;
    const rings = [solid.vertices.slice(0, count), solid.vertices.slice(count)].map((ring) => ring.map((p) => world(frame, p)));
    const normal = unit(rings[0]!.reduce((s, p, i) => add(s, cross(p, rings[0]![(i + 1) % count]!)), [0, 0, 0] as Vec));
    if (Math.abs(normal[1]) < Math.cos((spec.maxSlopeDeg * Math.PI) / 180)) continue;
    if (seen++ % (spec.every ?? 1) !== 0) continue;
    const top = rings[0]!.reduce((s, p) => s + p[1], 0) > rings[1]!.reduce((s, p) => s + p[1], 0) ? rings[0]! : rings[1]!;
    const mid = mul(top.reduce((s, p) => add(s, p), [0, 0, 0] as Vec), 1 / count);
    const drawn = (k: number, lift: number): Vec[] => top.map((p) => add(add(mid, mul(sub(p, mid), k)), mul(UP, lift)));
    out.push(prism(plant, solid.bone, drawn(1 - spec.inset, 0.001), drawn(1 - 1.6 * spec.inset, spec.depthM), UP, spec, `${solid.id}`));
  }
  return out;
}

/** 🔢️ The same solids with ids `<prefix>-<n>` chosen so that the hash order a share thins by is the order given: a share rising from 0 shows them first to last, a falling one takes the last first. */
export function ordered<S extends VolumeSolid>(solids: readonly S[], prefix: string): S[] {
  const span = 2 ** 32 / solids.length;
  let n = 0;
  return solids.map((solid, i) => {
    for (;;) {
      const id = `${prefix}-${n++}`;
      const h = hashOf(id);
      if (h >= i * span && h < (i + 1) * span) return { ...solid, id };
    }
  });
}

/** 📏️ The length of a world path. */
export const lengthOf = (path: readonly Vec[]): number => path.slice(1).reduce((s, p, i) => s + len(sub(p, path[i]!)), 0);

/** 🫀️ Solids grouped into organs in the order given: a lone solid gets an id, a group one `organ-` tag, chosen so that the hash order a share thins by is the order of the groups (see {@link ordered}). The ids of a group are `<prefix>-<tag>-<k>`. */
export function orderedOrgans<S extends VolumeSolid>(groups: readonly (readonly S[])[], prefix: string): S[] {
  const span = 2 ** 32 / groups.length;
  let n = 0;
  return groups.flatMap((group, i) => {
    for (;;) {
      const name = `${prefix}${n++}`;
      const h = hashOf(group.length === 1 ? `${prefix}-${name}` : `${group[0]!.bone}\n#${name}`);
      if (h < i * span || h >= (i + 1) * span) continue;
      if (group.length === 1) return [{ ...group[0]!, id: `${prefix}-${name}` }];
      if (group.some((solid) => solid.bone !== group[0]!.bone)) throw new Error(`organ ${name}: its solids are on several bones`);
      return group.map((solid, k) => ({ ...solid, id: `${prefix}-${name}-${k + 1}`, tags: [...(solid.tags ?? []), `organ-${name}`] }));
    }
  });
}

/** 🚚️ A polyhedron of the asset carried to another bone at rest under a new id: the same shape in the world, framed by `bone`. */
export function carried(plant: Plant, solid: VolumeSolid, bone: Slug, id: Slug, material: Slug = solid.material): VolumeSolid {
  if (solid.kind !== "polyhedron" || solid.transform !== undefined) throw new Error(`${solid.id}: only a plain polyhedron is carried`);
  const [from, to] = [plant.frames[solid.bone]!, plant.frames[bone]!];
  return { id, bone, material, role: solid.role, tone: solid.tone, ...(solid.sheet ? { sheet: true } : {}), ...(solid.slender ? { slender: true } : {}), kind: "polyhedron", vertices: solid.vertices.map((p) => v4(local(to, world(from, p)))), triangles: solid.triangles.map((t) => [t[0], t[1], t[2]] as [number, number, number]) };
}

/** 🔬️ The smallest printable feature of a scale in metres as the season check measures it (0.2 mm on paper). */
export const printable = (scale: Scale): number => (0.2 * scale) / 1000;

/** 📦️ Whether a polyhedron is printable at a scale: its largest and its second largest extent reach the feature, or it is a declared sheet or slender solid. */
export function prints(solid: VolumeSolid, scale: Scale): boolean {
  if (solid.kind !== "polyhedron") return true;
  const extents = [0, 1, 2].map((d) => Math.max(...solid.vertices.map((p) => p[d]!)) - Math.min(...solid.vertices.map((p) => p[d]!))).sort((a, b) => b - a);
  return extents[0]! >= printable(scale) && (extents[1]! >= printable(scale) || solid.sheet === true || solid.slender === true);
}

/** 📌️ A pointed collar at the origin of a bone, `lengthM` along it and `radiusM` thick: its first corner lies exactly on the bone axis at the joint, so an organ that holds it is resized about the joint. */
export function collar(bone: Slug, lengthM: number, radiusM: number, dress: Dress, n: number | string): VolumeSolid {
  const ring: Vec[] = [0, 1, 2, 3].map((k) => [lengthM * 0.4, radiusM * Math.cos((k * Math.PI) / 2), radiusM * Math.sin((k * Math.PI) / 2)]);
  const triangles: [number, number, number][] = [0, 1, 2, 3].flatMap((k) => [[0, 1 + ((k + 1) % 4), 1 + k], [5, 1 + k, 1 + ((k + 1) % 4)]] as [number, number, number][]);
  return { ...head(dress, bone, n), kind: "polyhedron", vertices: [[0, 0, 0], ...ring.map(v4), [q4(lengthM), 0, 0]], triangles };
}

/** 🧵️ A carried solid made fit for a scale: as it is when it prints, declared slender when it is a rib at least five times as long as thick, else left out. */
export function fitted(solid: VolumeSolid, scale: Scale): VolumeSolid[] {
  if (prints(solid, scale) || solid.kind !== "polyhedron") return [solid];
  const extents = [0, 1, 2].map((d) => Math.max(...solid.vertices.map((p) => p[d]!)) - Math.min(...solid.vertices.map((p) => p[d]!))).sort((a, b) => b - a);
  return extents[0]! >= printable(scale) && extents[0]! >= 5 * extents[1]! ? [{ ...solid, slender: true }] : [];
}

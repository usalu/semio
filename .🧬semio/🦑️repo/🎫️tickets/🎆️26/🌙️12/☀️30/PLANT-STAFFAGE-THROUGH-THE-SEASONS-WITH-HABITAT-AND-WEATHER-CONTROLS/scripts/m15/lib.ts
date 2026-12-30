/** 🌾️ Crop meshes of modeller m15: closed triangle shells (tubes, blades, eggs) built in the world rest frame and written as `polyhedron` solids on a bone, so that a whole young plant is one solid that a stage resizes about its foot.
 *
 * @see ../kit/🟦️.ts — vectors, frames, chance and the file helpers this builds on
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { copyMesh, repeatMaps } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { add, cross, dot, local, mul, square, sub, turn, unit, world, UP, type Plant, type Vec } from "../kit/🟦️.ts";

/** 🐚️ Closed triangle shells in the world: vertices and triangles with the skin outward. */
export type Shell = { readonly v: Vec[]; readonly t: [number, number, number][] };

const volume = (s: Shell): number => s.t.reduce((sum, [a, b, c]) => sum + dot(s.v[a]!, cross(s.v[b]!, s.v[c]!)), 0) / 6;
const outwardly = (s: Shell): Shell => (volume(s) >= 0 ? s : { v: s.v, t: s.t.map(([a, b, c]) => [a, c, b]) });

/** 🧩️ Several shells as one. */
export function join(...shells: readonly Shell[]): Shell {
  const v: Vec[] = [];
  const t: [number, number, number][] = [];
  for (const s of shells) {
    const n = v.length;
    v.push(...s.v);
    t.push(...s.t.map(([a, b, c]) => [a + n, b + n, c + n] as [number, number, number]));
  }
  return { v, t };
}

function rings(sections: readonly (readonly Vec[])[]): Shell {
  const n = sections[0]!.length;
  const v = sections.flat();
  const t: [number, number, number][] = [];
  for (let i = 0; i + 1 < sections.length; i++) for (let k = 0; k < n; k++) {
    const [a, b, c, d] = [i * n + k, i * n + ((k + 1) % n), (i + 1) * n + ((k + 1) % n), (i + 1) * n + k];
    t.push([a, b, c], [a, c, d]);
  }
  const last = (sections.length - 1) * n;
  for (let k = 1; k + 1 < n; k++) t.push([0, k + 1, k], [last, last + k, last + k + 1]);
  return outwardly({ v, t });
}

/** 🧵️ A round tube through `path` with a radius at every point and `sides` sides. */
export function tube(path: readonly Vec[], radii: readonly number[], sides = 6): Shell {
  let side = square(unit(sub(path[1]!, path[0]!)), [0, 0, 1]);
  return rings(path.map((p, i) => {
    const d = unit(sub(path[Math.min(i + 1, path.length - 1)]!, path[Math.max(i - 1, 0)]!));
    side = unit(sub(side, mul(d, dot(side, d))));
    return Array.from({ length: sides }, (_, k) => add(p, mul(turn(side, d, (2 * Math.PI * k) / sides), radii[i]!)));
  }));
}

/** 🍃️ A blade along `spine` with a half width at every point, lying square to `face` (the side its upper face looks to), `thick` thick: rhombic sections as the leaves of the assets. `fold` lifts the edges (V of a grass blade), metres per metre of half width. */
export function blade(spine: readonly Vec[], halves: readonly number[], face: Vec, thick: number, fold = 0): Shell {
  return rings(spine.map((p, i) => {
    const d = unit(sub(spine[Math.min(i + 1, spine.length - 1)]!, spine[Math.max(i - 1, 0)]!));
    const n = square(d, face);
    const side = cross(d, n);
    const h = Math.max(halves[i]!, 0.0008);
    const lift = mul(n, fold * h);
    return [add(add(p, mul(side, -h)), lift), add(p, mul(n, thick / 2)), add(add(p, mul(side, h)), lift), add(p, mul(n, -thick / 2))];
  }));
}

/** 🥚️ An egg about `centre` with the semi-axes `radii` along `x`, the side `y` and their cross product; `rows` by `sides` facets. `pinch` narrows the +x end (0 none, 1 to a point). */
export function egg(centre: Vec, x: Vec, y: Vec, radii: Vec, sides = 8, rows = 5, pinch = 0): Shell {
  const ax = unit(x);
  const ay = square(ax, y);
  const az = cross(ax, ay);
  const sections: Vec[][] = [];
  for (let i = 0; i <= rows; i++) {
    const a = -Math.PI / 2 + (Math.PI * (i + 0.35)) / (rows + 0.7);
    const narrow = 1 - pinch * Math.max(0, Math.sin(a));
    sections.push(Array.from({ length: sides }, (_, k) => add(centre, add(mul(ax, radii[0] * Math.sin(a)), add(mul(ay, radii[1] * Math.cos(a) * narrow * Math.cos((2 * Math.PI * k) / sides)), mul(az, radii[2] * Math.cos(a) * narrow * Math.sin((2 * Math.PI * k) / sides)))))));
  }
  return rings(sections);
}

/** 🍁️ A flat plate of the closed `outline` (its own plane, metres) `thick` thick: the origin of the outline at `at`, its x along `x`, its upper face towards `face`; triangulated as a fan about the outline point `hub`, which must see the whole outline (the stalk end of a palmate leaf does). */
export function plate(outline: readonly (readonly [number, number])[], at: Vec, x: Vec, face: Vec, thick: number, hub: readonly [number, number]): Shell {
  const ax = unit(x);
  const n = square(ax, face);
  const ay = cross(n, ax);
  const put = (p: readonly [number, number], lift: number): Vec => add(at, add(mul(ax, p[0]), add(mul(ay, p[1]), mul(n, lift))));
  const count = outline.length;
  const v: Vec[] = [...outline.map((p) => put(p, thick / 2)), ...outline.map((p) => put(p, -thick / 2)), put(hub, thick / 2), put(hub, -thick / 2)];
  const t: [number, number, number][] = [];
  for (let i = 0; i < count; i++) {
    const j = (i + 1) % count;
    t.push([2 * count, i, j], [2 * count + 1, count + j, count + i], [i, count + i, count + j], [i, count + j, j]);
  }
  return outwardly({ v, t });
}

/** 📈️ A curve from `foot`: `steps` stretches of `length` in all that start along `d0` and bend towards `pull` by `bend` (0 straight; 1 turns fully to `pull` by the end). */
export function arc(foot: Vec, d0: Vec, pull: Vec, length: number, bend: number, steps = 5): Vec[] {
  const path = [foot];
  let d = unit(d0);
  for (let i = 0; i < steps; i++) {
    path.push(add(path[i]!, mul(d, length / steps)));
    d = unit(add(d, mul(unit(pull), (bend * 2.2) / steps)));
  }
  return path;
}

/** 〰️ A cubic Bézier curve through four control points as `steps` stretches. */
export const bezier = (a: Vec, b: Vec, c: Vec, d: Vec, steps = 6): Vec[] => Array.from({ length: steps + 1 }, (_, i) => {
  const t = i / steps;
  return add(add(mul(a, (1 - t) ** 3), mul(b, 3 * (1 - t) ** 2 * t)), add(mul(c, 3 * (1 - t) * t * t), mul(d, t ** 3)));
});

/** 🌍️ The shells of body solids of the plant at a scale, in the world at rest. */
export function shellOf(plant: Plant, solids: readonly VolumeSolid[]): Shell {
  const quality = qualityOf(plant.asset);
  return join(...solids.flatMap((solid) => {
    const frame = plant.frames[solid.bone]!;
    const { positions, indices } = copyMesh(solid, quality);
    const copies = solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat);
    return copies.map(({ a, b }) => {
      const v: Vec[] = [];
      for (let i = 0; i < positions.length; i += 3) v.push(world(frame, [0, 1, 2].map((d) => a[3 * d]! * positions[i]! + a[3 * d + 1]! * positions[i + 1]! + a[3 * d + 2]! * positions[i + 2]! + b[d]!) as unknown as Vec));
      const t: [number, number, number][] = [];
      for (let i = 0; i < indices.length; i += 3) t.push([indices[i]!, indices[i + 1]!, indices[i + 2]!]);
      return { v, t };
    });
  }));
}

const q5 = (x: number): number => Math.round(x * 1e4) / 1e4;

/** 🧱️ Shells as one `polyhedron` on a bone. */
export function solid(plant: Plant, bone: string, id: string, shell: Shell, dress: { readonly material: string; readonly tone: number; readonly role?: VolumeSolid["role"] }, flags: { readonly slender?: boolean; readonly sheet?: boolean } = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  return { id, bone, material: dress.material, role: dress.role ?? "body", tone: dress.tone, ...flags, kind: "polyhedron", vertices: shell.v.map((p) => local(frame, p).map(q5) as unknown as Vec), triangles: shell.t };
}

/** ⬆️ A point `u` up the axis of a bone and `r` off it towards the world direction `out`. */
export const onAxis = (plant: Plant, bone: string, u: number, out: Vec = UP, r = 0): Vec => add(world(plant.frames[bone]!, [u, 0, 0]), mul(out, r));

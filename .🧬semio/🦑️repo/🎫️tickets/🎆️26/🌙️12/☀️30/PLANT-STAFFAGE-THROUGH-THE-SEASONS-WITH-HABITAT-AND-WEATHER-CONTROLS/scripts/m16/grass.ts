/** 🌾️ Grass kit of modeller m16: swept polyhedra (culms, blades, spindles, plumes) for tussock grasses, reeds and bamboo, written in the bone frames of a plant read by the season kit.
 *
 * Everything is authored in the world rest frame (x ahead, y up, z left, metres) and every varying number comes from the kit's hashed {@link rnd}.
 *
 * @see ../kit/🟦️.ts — the season kit this builds on
 */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { readFileSync } from "node:fs";
import { DOWN, UP, add, cross, dot, len, local, mul, rnd, square, sub, turn, unit, world, type Plant, type Scale, type Vec } from "../kit/🟦️.ts";

/** 🕸️ A closed triangle mesh in the world. */
export type Mesh = { readonly vertices: Vec[]; readonly triangles: [number, number, number][] };

/** 👗️ What a solid needs besides its mesh. */
export type Wear = { readonly material: Slug; readonly tone: number; readonly role?: "body" | "detail" | "ground"; readonly sheet?: boolean; readonly slender?: boolean };

const r5 = (x: number): number => Math.round(x * 1e5) / 1e5;

/** 📏️ The length of a path. */
export const lengthOf = (path: readonly Vec[]): number => path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);

/** 🧵️ A path swept by a cross-section: `ring(i, t)` gives the 2D offsets (along the side `n`, along the normal `b`) of the section at point i, t = i / (count - 1); the first side leans to `hint` and is carried along without twist. Both ends are capped. */
export function sweep(path: readonly Vec[], ring: (i: number, t: number) => readonly (readonly [number, number])[], hint: Vec = UP): Mesh {
  const vertices: Vec[] = [];
  const triangles: [number, number, number][] = [];
  let n: Vec = [0, 0, 0];
  let m = 0;
  for (let i = 0; i < path.length; i++) {
    const t = unit(sub(path[Math.min(i + 1, path.length - 1)]!, path[Math.max(i - 1, 0)]!));
    n = i === 0 ? square(t, hint) : unit(sub(n, mul(t, dot(n, t))));
    const b = cross(t, n);
    const offsets = ring(i, path.length === 1 ? 0 : i / (path.length - 1));
    m = offsets.length;
    for (const [x, y] of offsets) vertices.push(add(path[i]!, add(mul(n, x), mul(b, y))));
  }
  for (let i = 0; i + 1 < path.length; i++)
    for (let k = 0; k < m; k++) {
      const [a, b, c, d] = [i * m + k, i * m + ((k + 1) % m), (i + 1) * m + k, (i + 1) * m + ((k + 1) % m)];
      triangles.push([a, b, d], [a, d, c]);
    }
  const last = (path.length - 1) * m;
  for (let k = 1; k + 1 < m; k++) triangles.push([0, k + 1, k], [last, last + k, last + k + 1]);
  let volume = 0;
  for (const [a, b, c] of triangles) volume += dot(vertices[a]!, cross(vertices[b]!, vertices[c]!));
  return volume >= 0 ? { vertices, triangles } : { vertices, triangles: triangles.map(([a, b, c]) => [a, c, b]) };
}

/** ⭕️ The offsets of a round section of `sides` corners. */
export const round = (radius: number, sides: number, flat = 1): [number, number][] => Array.from({ length: sides }, (_, k) => [radius * Math.cos((k * 2 * Math.PI) / sides), radius * flat * Math.sin((k * 2 * Math.PI) / sides)]);

/** 🔷️ The offsets of a blade section: a flat diamond `width` broad and `thickness` thick, folded by `keel` (the midrib sunk by that share of the width). */
export const diamond = (width: number, thickness: number, keel = 0): [number, number][] => [[width / 2, keel * width], [0, thickness / 2], [-width / 2, keel * width], [0, -thickness / 2]];

/** 🌈️ An arching axis: from `foot` along `dir`, `length` long in `steps` steps, turned towards the ground by `bend(t)` radians per metre and sideways about the plumb line by `swing(t)` radians per metre; it never sinks below `floor` and ends after lying `rest` metres on the ground. */
export function arch(foot: Vec, dir: Vec, length: number, steps: number, bend: (t: number) => number, swing: (t: number) => number = () => 0, floor = 0.006, rest = Infinity): Vec[] {
  const path: Vec[] = [foot];
  let d = unit(dir);
  let p = foot;
  const ds = length / steps;
  let lying = 0;
  for (let i = 0; i < steps; i++) {
    const t = (i + 0.5) / steps;
    const axis = cross(d, DOWN);
    if (len(axis) > 1e-6) d = turn(d, unit(axis), Math.min(bend(t) * ds, Math.acos(Math.max(-1, Math.min(1, dot(d, DOWN))))));
    d = turn(d, UP, swing(t) * ds);
    p = add(p, mul(d, ds));
    if (p[1] < floor) {
      p = [p[0], floor, p[2]];
      d = unit([d[0], 0, d[2]]);
      lying += ds;
    }
    path.push(p);
    if (lying >= rest) break;
  }
  return path;
}

/** 🧊️ A world mesh as a polyhedron on a bone. */
export function solidOf(plant: Plant, bone: Slug, id: Slug, mesh: Mesh, wear: Wear): VolumeSolid {
  const frame = plant.frames[bone]!;
  return {
    id,
    kind: "polyhedron",
    bone,
    material: wear.material,
    role: wear.role ?? "body",
    tone: wear.tone,
    ...(wear.sheet ? { sheet: true } : {}),
    ...(wear.slender ? { slender: true } : {}),
    vertices: mesh.vertices.map((p) => local(frame, p).map(r5) as unknown as Vec),
    triangles: mesh.triangles,
  } as VolumeSolid;
}

/** 🌿️ A grass blade on a bone: a diamond section along `path`, `width(t)` broad. */
export function blade(plant: Plant, bone: Slug, id: Slug, path: readonly Vec[], width: (t: number) => number, thickness: number, wear: Wear, keel = 0): VolumeSolid {
  const side = square(unit(sub(path[1]!, path[0]!)), cross(unit(sub(path[1]!, path[0]!)), UP));
  const widest = Math.max(...path.map((_, i) => width(i / (path.length - 1))));
  return solidOf(plant, bone, id, sweep(path, (_, t) => diamond(Math.max(width(t), 0.0012), thickness, keel), side), { ...wear, ...(widest >= 20 * thickness ? { sheet: true } : { slender: true }) });
}

/** 🎋️ A round stalk on a bone: `radius(t)` along `path`, `sides` corners. */
export function stalk(plant: Plant, bone: Slug, id: Slug, path: readonly Vec[], radius: (t: number) => number, sides: number, wear: Wear): VolumeSolid {
  const widest = Math.max(...path.map((_, i) => radius(i / (path.length - 1))));
  return solidOf(plant, bone, id, sweep(path, (_, t) => round(Math.max(radius(t), 0.0004), sides)), { ...wear, ...(lengthOf(path) >= 40 * widest ? { slender: true } : {}) });
}

/** 🧭️ The world points of a polyhedron solid of the asset. */
export const pointsOf = (plant: Plant, solid: VolumeSolid): Vec[] => (solid.kind === "polyhedron" ? solid.vertices.map((p) => world(plant.frames[solid.bone]!, p as Vec)) : []);

/** 🦴️ The centre line of a swept polyhedron of the asset whose rings have `sides` vertices. */
export function spineOf(plant: Plant, solid: VolumeSolid, sides: number): Vec[] {
  const points = pointsOf(plant, solid);
  const spine: Vec[] = [];
  for (let i = 0; i + sides <= points.length; i += sides) spine.push(mul(points.slice(i, i + sides).reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / sides));
  return spine;
}

/** 🔎️ The body solids of a scale. */
export const bodyOf = (plant: Plant, scale: Scale): readonly VolumeSolid[] => {
  const volume = plant.asset.volumes[`${scale}`];
  return volume.status === "authored" ? volume.body : [];
};

/** 🎯️ A horizontal unit vector at the angle `a` about the plumb line. */
export const compass = (a: number): Vec => [Math.cos(a), 0, Math.sin(a)];

/** 🎲️ A number between `lo` and `hi` from a text key. */
export const between = (key: string, lo: number, hi: number): number => lo + (hi - lo) * rnd(key);

/** 🔤️ A text in both languages. */
export const t = (en: string, de: string): { en: string; de: string } => ({ en, de });

/** 🧷️ Solids of the asset on one bone joined into one solid with further world meshes, so that a stage resizes them together about the origin of the bone: a sliver at the origin is its nearest point to the bone axis and therefore the pivot. */
export function merged(plant: Plant, bone: Slug, id: Slug, solids: readonly VolumeSolid[], extra: readonly Mesh[], wear: Wear): VolumeSolid {
  const frame = plant.frames[bone]!;
  const vertices: Vec[] = [[0, 0, 0], [0.0004, 0.0002, 0], [0.0004, -0.0001, 0.0002], [0.0004, -0.0001, -0.0002]];
  const triangles: [number, number, number][] = [[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]];
  for (const solid of solids) {
    if (solid.kind !== "polyhedron" || solid.bone !== bone || solid.transform !== undefined || solid.repeat !== undefined) throw new Error(`${solid.id} cannot be merged on ${bone}`);
    const base = vertices.length;
    for (const p of solid.vertices) vertices.push(p as Vec);
    for (const [a, b, c] of solid.triangles) triangles.push([a + base, b + base, c + base]);
  }
  for (const mesh of extra) {
    const base = vertices.length;
    for (const p of mesh.vertices) vertices.push(local(frame, p).map(r5) as unknown as Vec);
    for (const [a, b, c] of mesh.triangles) triangles.push([a + base, b + base, c + base]);
  }
  return { id, kind: "polyhedron", bone, material: wear.material, role: wear.role ?? "body", tone: wear.tone, vertices, triangles } as VolumeSolid;
}

/** 🎭️ The swatches of a season file: for every style those the modeller chose for the seasonal materials, and for every material of the asset the swatch most of its solids wear in the rendition of that style. */
export function swatchesOf(plant: Plant, chosen: Readonly<Record<string, Readonly<Record<string, string>>>>): Record<string, Record<string, string>> {
  return Object.fromEntries(Object.entries(chosen).map(([style, own]) => {
    const body = (JSON.parse(readFileSync(`${plant.folder}/🎭️styles/${style}/🔣️.json`, "utf8")).rendition.volumes["50"].body) as { material: string; swatch: string }[];
    const worn = Object.fromEntries(plant.asset.materials.flatMap((material) => {
      const counts = new Map<string, number>();
      for (const solid of body) if (solid.material === material.id) counts.set(solid.swatch, (counts.get(solid.swatch) ?? 0) + 1);
      const most = [...counts].sort((a, b) => b[1] - a[1])[0];
      return most === undefined ? [] : [[material.id, most[0]]];
    }));
    return [style, { ...worn, ...own }];
  }));
}

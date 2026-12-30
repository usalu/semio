/** 🧊️ What the season transform reads of a volume solid (its centroid, the point at its bone axis, its surface and extent) and how it resizes it: about a pivot through its `transform` alone, which is exact for every solid kind and for every copy of a `repeat`.
 *
 * @see ../../🧊️volume/🥽️posed/🟦️.ts — `copyMesh`, the meshes the drawings are made from
 */
import type { Vector3, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import { copyMesh, geometryOf, repeatMaps, replacedFrom } from "../../🧊️volume/🥽️posed/🟦️.ts";
import type { qualityOf } from "../../🧊️volume/⏱️job/🟦️.ts";

/** 📐️ The measures of a solid in its bone frame: the centroid of the surface of one copy, its point nearest the bone axis, the surface of all copies and the box around them. */
export type Measure = { readonly centre: Vector3; readonly base: Vector3; readonly area: number; readonly lo: Vector3; readonly hi: Vector3 };

const MEASURES = new WeakMap<VolumeSolid, Measure>();

const turned = ([x, y, z, w]: readonly number[], [a, b, c]: Vector3): Vector3 => {
  const [tx, ty, tz] = [2 * (y! * c - z! * b), 2 * (z! * a - x! * c), 2 * (x! * b - y! * a)];
  return [a + w! * tx + y! * tz - z! * ty, b + w! * ty + z! * tx - x! * tz, c + w! * tz + x! * ty - y! * tx];
};

function meshOf(solid: VolumeSolid, quality: ReturnType<typeof qualityOf>): { readonly positions: ArrayLike<number>; readonly indices: ArrayLike<number> } {
  if (solid.kind !== "polyhedron") return copyMesh(solid, quality);
  const { translation = [0, 0, 0], rotation = [0, 0, 0, 1], scale = [1, 1, 1] } = solid.transform ?? {};
  const positions = solid.vertices.flatMap((v) => {
    const p = turned(rotation, [v[0] * scale[0]!, v[1] * scale[1]!, v[2] * scale[2]!]);
    return [p[0] + translation[0]!, p[1] + translation[1]!, p[2] + translation[2]!];
  });
  return { positions, indices: solid.triangles.flat() };
}

/** 🧾️ The {@link Measure} of a solid, computed once per solid object. */
export function measureOf(solid: VolumeSolid, quality: ReturnType<typeof qualityOf>): Measure {
  const twin = geometryOf(solid);
  const cached = MEASURES.get(twin);
  if (cached !== undefined) return cached;
  const { positions: p, indices } = meshOf(solid, quality);
  let area = 0;
  const sum = [0, 0, 0];
  for (let t = 0; t < indices.length; t += 3) {
    const [i, j, k] = [3 * indices[t]!, 3 * indices[t + 1]!, 3 * indices[t + 2]!];
    const [ux, uy, uz] = [p[j]! - p[i]!, p[j + 1]! - p[i + 1]!, p[j + 2]! - p[i + 2]!];
    const [vx, vy, vz] = [p[k]! - p[i]!, p[k + 1]! - p[i + 1]!, p[k + 2]! - p[i + 2]!];
    const a = Math.hypot(uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx) / 2;
    area += a;
    for (let d = 0; d < 3; d++) sum[d]! += (a * (p[i + d]! + p[j + d]! + p[k + d]!)) / 3;
  }
  const copies = solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat);
  const lo: [number, number, number] = [Infinity, Infinity, Infinity];
  const hi: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  let base: Vector3 = [0, 0, 0];
  let nearest = Infinity;
  for (let i = 0; i < p.length; i += 3) {
    const [u, v, w] = [p[i]!, p[i + 1]!, p[i + 2]!];
    const off = v * v + w * w;
    if (off < nearest - 1e-12 || (off <= nearest + 1e-12 && u < base[0])) [nearest, base] = [off, [u, v, w]];
    for (const { a, b } of copies)
      for (let d = 0; d < 3; d++) {
        const x = a[3 * d]! * u + a[3 * d + 1]! * v + a[3 * d + 2]! * w + b[d]!;
        if (x < lo[d]!) lo[d] = x;
        if (x > hi[d]!) hi[d] = x;
      }
  }
  const centre: Vector3 = area > 0 ? [sum[0]! / area, sum[1]! / area, sum[2]! / area] : base;
  const measure: Measure = { centre, base, area: area * copies.length, lo, hi };
  MEASURES.set(twin, measure);
  return measure;
}

/** 🪞️ Gives a solid made from a measured one by scaling it by `size` about `pivot` the measures of that change, so it is not tessellated to be measured. */
export function inherit(from: VolumeSolid, to: VolumeSolid, size: number, pivot: Vector3): void {
  const measure = MEASURES.get(geometryOf(from));
  if (measure === undefined) return;
  const moved = (point: Vector3): Vector3 => [pivot[0] + size * (point[0] - pivot[0]), pivot[1] + size * (point[1] - pivot[1]), pivot[2] + size * (point[2] - pivot[2])];
  MEASURES.set(geometryOf(to), size === 1 ? measure : { centre: moved(measure.centre), base: moved(measure.base), area: measure.area * size * size, lo: moved(measure.lo), hi: moved(measure.hi) });
}

type Mat3 = readonly number[];

const matrixOf = ([x, y, z, w]: readonly number[]): Mat3 => [1 - 2 * (y! * y! + z! * z!), 2 * (x! * y! - z! * w!), 2 * (x! * z! + y! * w!), 2 * (x! * y! + z! * w!), 1 - 2 * (x! * x! + z! * z!), 2 * (y! * z! - x! * w!), 2 * (x! * z! - y! * w!), 2 * (y! * z! + x! * w!), 1 - 2 * (x! * x! + y! * y!)];

/** 🧭️ A point of the line along the bone axis direction that a girth keeps fixed: its (v, w). */
export type Axis = readonly [number, number];

/** 🫃️ Whether the copies of a `repeat` follow a scaling across the line through `at`: they step along the bone only, and turn about that line. */
function follows(repeat: NonNullable<VolumeSolid["repeat"]>, at: Axis): boolean {
  const { translation = [0, 0, 0], rotationAxis = [0, 1, 0], rotationRad = 0, origin = [0, 0, 0] } = repeat;
  const along = rotationRad === 0 || (Math.abs(rotationAxis[1]!) < 1e-9 && Math.abs(rotationAxis[2]!) < 1e-9 && Math.abs(origin[1]! - at[0]) < 1e-9 && Math.abs(origin[2]! - at[1]) < 1e-9);
  return along && Math.abs(translation[1]!) < 1e-9 && Math.abs(translation[2]!) < 1e-9;
}

/** 🛢️ A solid scaled by `girth` across the bone axis only, about the line through `at` along it: `(u, v, w) ↦ (u, v₀ + g (v − v₀), w₀ + g (w − w₀))`. Where the own rotation lets a `transform` say so only the transform changes; a solid turned against the bone (or a `repeat` that does not follow) becomes the polyhedron of its mesh. */
export function girthed<S extends VolumeSolid>(solid: S, girth: number, at: Axis, quality: ReturnType<typeof qualityOf>): S {
  const factor = [1, girth, girth];
  const shift = [0, (1 - girth) * at[0], (1 - girth) * at[1]];
  const { translation = [0, 0, 0], rotation, scale = [1, 1, 1] } = solid.transform ?? {};
  const turn = matrixOf(rotation ?? [0, 0, 0, 1]);
  const local = [0, 1, 2].map((i) => [0, 1, 2].map((j) => [0, 1, 2].reduce((sum, k) => sum + turn[3 * k + i]! * factor[k]! * turn[3 * k + j]!, 0)));
  const aligned = local.every((row, i) => row.every((value, j) => i === j || Math.abs(value) < 1e-9));
  if (aligned && (solid.repeat === undefined || follows(solid.repeat, at)))
  {
    const widened = { ...solid, transform: { translation: [0, 1, 2].map((d) => factor[d]! * translation[d]! + shift[d]!) as unknown as Vector3, ...(rotation === undefined ? {} : { rotation }), scale: [scale[0]! * local[0]![0]!, scale[1]! * local[1]![1]!, scale[2]! * local[2]![2]!] } };
    replacedFrom(solid, widened);
    return widened;
  }
  const { positions: p, indices } = meshOf(solid, quality);
  const vertices: Vector3[] = [];
  const triangles: (readonly [number, number, number])[] = [];
  for (const { a, b } of solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat)) {
    const first = vertices.length;
    for (let i = 0; i < p.length; i += 3) vertices.push([0, 1, 2].map((d) => factor[d]! * (a[3 * d]! * p[i]! + a[3 * d + 1]! * p[i + 1]! + a[3 * d + 2]! * p[i + 2]! + b[d]!) + shift[d]!) as unknown as Vector3);
    for (let t = 0; t < indices.length; t += 3) triangles.push([first + indices[t]!, first + indices[t + 1]!, first + indices[t + 2]!]);
  }
  const { id, bone, material, role, tone, swatch, slender, sheet, envelope, texture, sectionFaces, weights, tags } = solid;
  const kept = Object.fromEntries(Object.entries({ id, bone, material, role, tone, swatch, slender, sheet, envelope, texture, sectionFaces, weights, tags }).filter(([, value]) => value !== undefined));
  return { ...kept, kind: "polyhedron", vertices, triangles } as unknown as S;
}

/** 🎯️ The line a girth of an organ keeps: the bone axis where the organ surrounds it, else the line along the bone through the point of the organ nearest the axis, so the organ stays on what it grows from. */
export function axisOf(measures: readonly Measure[]): Axis {
  const spans = (d: 1 | 2): boolean => Math.min(...measures.map((m) => m.lo[d])) < 0 && Math.max(...measures.map((m) => m.hi[d])) > 0;
  if (spans(1) && spans(2)) return [0, 0];
  const near = measures.map((m) => m.base).sort((a, b) => a[1] * a[1] + a[2] * a[2] - (b[1] * b[1] + b[2] * b[2]) || a[0] - b[0])[0]!;
  return [near[1], near[2]];
}

/** 🔍️ A solid scaled by `size` about the fixed point `pivot` of its bone frame: `x ↦ pivot + size · (x − pivot)`. Only the `transform` changes (the scale factors are multiplied, the translation moves towards the pivot) and, of a `repeat`, its step and its centre, so every kind keeps its authored geometry and all copies shrink as one. */
export function resized<S extends VolumeSolid>(solid: S, size: number, pivot: Vector3): S {
  const { translation = [0, 0, 0], rotation, scale = [1, 1, 1] } = solid.transform ?? {};
  const moved = (point: Vector3): Vector3 => [0, 1, 2].map((d) => pivot[d]! + size * (point[d]! - pivot[d]!)) as unknown as Vector3;
  const { repeat } = solid;
  const sized: S = {
    ...solid,
    ...(repeat === undefined ? {} : { repeat: { ...repeat, ...(repeat.translation === undefined ? {} : { translation: repeat.translation.map((step) => step * size) as unknown as Vector3 }), origin: moved(repeat.origin ?? [0, 0, 0]) } }),
    transform: {
      translation: moved(translation),
      ...(rotation === undefined ? {} : { rotation }),
      scale: [scale[0]! * size, scale[1]! * size, scale[2]! * size],
    },
  };
  replacedFrom(solid, sized);
  return sized;
}

/** 🧲️ Whether solids hang on the plant and where: a solid must come within one smallest printable feature of the plant or of another attached solid, at rest.
 *
 * @see ../🩺️check/🟦️.ts — the validator
 * @see ../🧱️body/🟦️.ts — the pivots of part organs
 */
import type { Asset, Slug, Vector3, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import { restFrames } from "../../🦴️rig/🟦️.ts";
import { geometryOf, repeatMaps, unplacedMesh } from "../../🧊️volume/🥽️posed/🟦️.ts";
import type { Organ } from "../🧫️tissue/🟦️.ts";

type Point = readonly [number, number, number];
type Box = { readonly lo: number[]; readonly hi: number[] };
type Face = Box & { readonly corners: readonly [Point, Point, Point] };
type Mesh = Box & { readonly id: Slug; readonly points: readonly Point[]; readonly triangles: readonly (readonly [Point, Point, Point])[]; readonly faces: readonly Face[] };

/** 🔩️ The tessellation attachment is judged on: coarse, a touch needs no round silhouette. */
const COARSE = { chordM: 0.02, minSegments: 8, maxSegments: 12 } as const;

const boxOf = (points: readonly Point[]): Box => {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  for (const p of points)
    for (let d = 0; d < 3; d++) {
      if (p[d]! < lo[d]!) lo[d] = p[d]!;
      if (p[d]! > hi[d]!) hi[d] = p[d]!;
    }
  return { lo, hi };
};

const sub = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: Point, b: Point): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Point, b: Point): Point => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const along = (a: Point, d: Point, t: number): Point => [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t];

/** 📏️ The squared distance of a point to a triangle (Ericson, Real-Time Collision Detection, 5.1.5), by numbers alone: a tree asks this millions of times. */
export function pointTriangle2(p: Point, a: Point, b: Point, c: Point): number {
  const [px, py, pz] = p;
  const [ax, ay, az] = a;
  const abx = b[0] - ax, aby = b[1] - ay, abz = b[2] - az;
  const acx = c[0] - ax, acy = c[1] - ay, acz = c[2] - az;
  const apx = px - ax, apy = py - ay, apz = pz - az;
  const d1 = abx * apx + aby * apy + abz * apz;
  const d2 = acx * apx + acy * apy + acz * apz;
  if (d1 <= 0 && d2 <= 0) return squared(apx, apy, apz);
  const bpx = px - b[0], bpy = py - b[1], bpz = pz - b[2];
  const d3 = abx * bpx + aby * bpy + abz * bpz;
  const d4 = acx * bpx + acy * bpy + acz * bpz;
  if (d3 >= 0 && d4 <= d3) return squared(bpx, bpy, bpz);
  const vc = d1 * d4 - d3 * d2;
  if (vc <= 0 && d1 >= 0 && d3 <= 0) {
    const t = d1 / (d1 - d3);
    return squared(px - (ax + abx * t), py - (ay + aby * t), pz - (az + abz * t));
  }
  const cpx = px - c[0], cpy = py - c[1], cpz = pz - c[2];
  const d5 = abx * cpx + aby * cpy + abz * cpz;
  const d6 = acx * cpx + acy * cpy + acz * cpz;
  if (d6 >= 0 && d5 <= d6) return squared(cpx, cpy, cpz);
  const vb = d5 * d2 - d1 * d6;
  if (vb <= 0 && d2 >= 0 && d6 <= 0) {
    const t = d2 / (d2 - d6);
    return squared(px - (ax + acx * t), py - (ay + acy * t), pz - (az + acz * t));
  }
  const va = d3 * d6 - d5 * d4;
  if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) {
    const t = (d4 - d3) / (d4 - d3 + (d5 - d6));
    return squared(px - (b[0] + (c[0] - b[0]) * t), py - (b[1] + (c[1] - b[1]) * t), pz - (b[2] + (c[2] - b[2]) * t));
  }
  const denominator = va + vb + vc;
  if (denominator === 0) return squared(apx, apy, apz);
  const s = vb / denominator, t = vc / denominator;
  return squared(px - (ax + abx * s + acx * t), py - (ay + aby * s + acy * t), pz - (az + abz * s + acz * t));
}

const squared = (x: number, y: number, z: number): number => x * x + y * y + z * z;

/** 🗡️ Where a segment from `p` to `q` passes through a triangle. */
function pierces(p: Point, q: Point, a: Point, b: Point, c: Point): boolean {
  const [d, e1, e2] = [sub(q, p), sub(b, a), sub(c, a)];
  const h = cross(d, e2);
  const det = dot(e1, h);
  if (Math.abs(det) < 1e-18) return false;
  const s = sub(p, a);
  const u = dot(s, h) / det;
  if (u < 0 || u > 1) return false;
  const k = cross(s, e1);
  const v = dot(d, k) / det;
  if (v < 0 || u + v > 1) return false;
  const t = dot(e2, k) / det;
  return t >= 0 && t <= 1;
}

const FRAMES = new WeakMap<Asset["rig"], ReturnType<typeof restFrames>>();

function framesOf(rig: Asset["rig"]): ReturnType<typeof restFrames> {
  let frames = FRAMES.get(rig);
  if (frames === undefined) FRAMES.set(rig, (frames = restFrames(rig)));
  return frames;
}

const near = (a: Box, b: Box, gap: number): boolean => a.lo[0]! - gap <= b.hi[0]! && b.lo[0]! - gap <= a.hi[0]! && a.lo[1]! - gap <= b.hi[1]! && b.lo[1]! - gap <= a.hi[1]! && a.lo[2]! - gap <= b.hi[2]! && b.lo[2]! - gap <= a.hi[2]!;

/** 🎁️ Whether a point lies in a box grown by `gap`. */
const within = (p: Point, box: Box, gap: number): boolean => p[0] >= box.lo[0]! - gap && p[0] <= box.hi[0]! + gap && p[1] >= box.lo[1]! - gap && p[1] <= box.hi[1]! + gap && p[2] >= box.lo[2]! - gap && p[2] <= box.hi[2]! + gap;

const turned = ([x, y, z, w]: readonly number[], [a, b, c]: Point): Point => {
  const [tx, ty, tz] = [2 * (y! * c - z! * b), 2 * (z! * a - x! * c), 2 * (x! * b - y! * a)];
  return [a + w! * tx + y! * tz - z! * ty, b + w! * ty + z! * tx - x! * tz, c + w! * tz + x! * ty - y! * tx];
};

/** 🫧️ The vertices of one copy of a solid in its bone frame: its geometry is tessellated without the `transform`, which is applied here, so the states of a season that only resize a solid share one tessellation. */
function placed(solid: VolumeSolid): { readonly points: readonly Point[]; readonly indices: ArrayLike<number> } {
  const { transform = {}, repeat: _repeat, ...plain } = solid;
  const { positions, indices } = plain.kind === "polyhedron" ? { positions: plain.vertices.flat(), indices: plain.triangles.flat() } : unplacedMesh(solid, COARSE);
  const { translation = [0, 0, 0], rotation, scale = [1, 1, 1] } = transform;
  const points: Point[] = [];
  for (let i = 0; i < positions.length; i += 3) {
    const sized: Point = [positions[i]! * scale[0]!, positions[i + 1]! * scale[1]!, positions[i + 2]! * scale[2]!];
    const [x, y, z] = rotation === undefined ? sized : turned(rotation, sized);
    points.push([x + translation[0]!, y + translation[1]!, z + translation[2]!]);
  }
  return { points, indices };
}

const MESHES = new WeakMap<VolumeSolid, WeakMap<Asset["rig"], Mesh[]>>();

/** 🧱️ The meshes of the copies of a solid in world coordinates at rest, made once per solid and rig. */
export function worldMeshes(asset: Asset, solid: VolumeSolid): Mesh[] {
  const twin = geometryOf(solid);
  let rigs = MESHES.get(twin);
  if (rigs === undefined) MESHES.set(twin, (rigs = new WeakMap()));
  let meshes = rigs.get(asset.rig);
  if (meshes === undefined) rigs.set(asset.rig, (meshes = meshed(asset, solid)));
  return meshes;
}

function meshed(asset: Asset, solid: VolumeSolid): Mesh[] {
  const { o, u, v, w } = framesOf(asset.rig)[solid.bone]!.frame;
  const own = placed(solid);
  const { indices } = own;
  const copies = solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat);
  return copies.map(({ a, b }) => {
    const points = own.points.map(([x, y, z]): Point => {
      const p = a[0]! * x + a[1]! * y + a[2]! * z + b[0]!;
      const q = a[3]! * x + a[4]! * y + a[5]! * z + b[1]!;
      const r = a[6]! * x + a[7]! * y + a[8]! * z + b[2]!;
      return [o[0]! + u[0]! * p + v[0]! * q + w[0]! * r, o[1]! + u[1]! * p + v[1]! * q + w[1]! * r, o[2]! + u[2]! * p + v[2]! * q + w[2]! * r];
    });
    const triangles: [Point, Point, Point][] = [];
    for (let t = 0; t < indices.length; t += 3) triangles.push([points[indices[t]!]!, points[indices[t + 1]!]!, points[indices[t + 2]!]!]);
    let faces: readonly Face[] | undefined;
    return {
      id: solid.id,
      points,
      triangles,
      get faces() {
        return (faces ??= triangles.map((corners) => ({ corners, ...boxOf(corners) })));
      },
      ...boxOf(points),
    };
  });
}

/** 🤝️ Whether two meshes come within `gap` of each other: a vertex near a face, an edge through a face, or one inside the other. Only the faces in the overlap of the two boxes are compared. */
export function touches(a: Mesh, b: Mesh, gap: number): boolean {
  if (!near(a, b, gap)) return false;
  const [facesA, facesB] = [a.faces.filter((face) => near(face, b, gap)), b.faces.filter((face) => near(face, a, gap))];
  for (const [from, faces, to] of [[a, facesA, facesB], [b, facesB, facesA]] as const) {
    const other = from === a ? b : a;
    const points = faces.length === 0 ? [] : from.points.filter((point) => within(point, other, gap));
    for (const face of to) {
      const [p, q, r] = face.corners;
      if (points.some((point) => within(point, face, gap) && pointTriangle2(point, p, q, r) <= gap * gap)) return true;
      if (faces.some((other) => near(other, face, 0) && (pierces(other.corners[0], other.corners[1], p, q, r) || pierces(other.corners[1], other.corners[2], p, q, r) || pierces(other.corners[2], other.corners[0], p, q, r)))) return true;
    }
  }
  return [[a, b], [b, a]].some(([inner, outer]) => {
    const start = inner!.points[0]!;
    if (![0, 1, 2].every((d) => start[d]! >= outer!.lo[d]! && start[d]! <= outer!.hi[d]!)) return false;
    const far: Point = [outer!.hi[0]! + 1, start[1] + 0.0137, start[2] + 0.0071];
    return outer!.triangles.filter(([p, q, r]) => pierces(start, far, p, q, r)).length % 2 === 1;
  });
}

/** 🗄️ Meshes filed in equal cubes, so the ones a box can reach are found without trying all of them; they come in the order they were filed in. */
function reaching(meshes: readonly Mesh[], gap: number): (box: Box) => readonly Mesh[] {
  let size = gap;
  for (const mesh of meshes) size += Math.max(mesh.hi[0]! - mesh.lo[0]!, mesh.hi[1]! - mesh.lo[1]!, mesh.hi[2]! - mesh.lo[2]!) / meshes.length;
  const cubes = new Map<number, number[]>();
  const each = (box: Box, grow: number, visit: (key: number) => void): boolean => {
    const from = [0, 1, 2].map((d) => Math.floor((box.lo[d]! - grow) / size));
    const to = [0, 1, 2].map((d) => Math.floor((box.hi[d]! + grow) / size));
    if ((to[0]! - from[0]! + 1) * (to[1]! - from[1]! + 1) * (to[2]! - from[2]! + 1) > 64) return false;
    for (let i = from[0]!; i <= to[0]!; i++) for (let j = from[1]!; j <= to[1]!; j++) for (let k = from[2]!; k <= to[2]!; k++) visit((i * 8191 + j) * 8191 + k);
    return true;
  };
  const wide: number[] = [];
  meshes.forEach((mesh, at) => {
    const filed = each(mesh, 0, (key) => {
      const cube = cubes.get(key);
      if (cube === undefined) cubes.set(key, [at]);
      else cube.push(at);
    });
    if (!filed) wide.push(at);
  });
  return (box) => {
    const found = new Set<number>(wide);
    const searched = each(box, gap, (key) => {
      for (const at of cubes.get(key) ?? []) found.add(at);
    });
    return searched ? [...found].sort((a, b) => a - b).map((at) => meshes[at]!) : meshes;
  };
}

/** 🕸️ The ids of the added solids that reach the authored body neither directly nor through other added solids and do not rest on the ground (fallen leaves and fruit). */
export function detached(asset: Asset, authored: readonly VolumeSolid[], added: readonly VolumeSolid[], gap: number): Slug[] {
  let loose = added.map((solid) => ({ id: solid.id, meshes: worldMeshes(asset, solid) }));
  const lies = loose.filter((entry) => entry.meshes.some((mesh) => mesh.lo[1]! <= gap));
  loose = loose.filter((entry) => !lies.includes(entry));
  let front = [...authored.flatMap((solid) => worldMeshes(asset, solid)), ...lies.flatMap((entry) => entry.meshes)];
  while (loose.length > 0 && front.length > 0) {
    const around = reaching(front, gap);
    const reached = loose.filter((entry) => entry.meshes.some((mesh) => around(mesh).some((other) => touches(mesh, other, gap))));
    loose = loose.filter((entry) => !reached.includes(entry));
    front = reached.flatMap((entry) => entry.meshes);
  }
  return loose.map((entry) => entry.id);
}

/** 📌️ The vertex of a mesh nearest to another mesh that it touches, if it is nearer than `limit` (squared). */
function contact(mesh: Mesh, other: Mesh, limit: number): { readonly point: Point; readonly distance2: number } | undefined {
  let point: Point | undefined;
  let distance2 = limit;
  for (const from of mesh.points) {
    if (apart2(from, other) > distance2) continue;
    for (const face of other.faces) {
      if (apart2(from, face) > distance2) continue;
      const [a, b, c] = face.corners;
      const found = pointTriangle2(from, a, b, c);
      if (found < distance2) [point, distance2] = [from, found];
    }
  }
  return point === undefined ? undefined : { point, distance2 };
}

/** 📐️ The squared distance of a point to a box, shrunk by the rounding a distance into the box may carry. */
const apart2 = (p: Point, { lo, hi }: Box): number => {
  const x = Math.max(lo[0]! - p[0], 0, p[0] - hi[0]!);
  const y = Math.max(lo[1]! - p[1], 0, p[1] - hi[1]!);
  const z = Math.max(lo[2]! - p[2], 0, p[2] - hi[2]!);
  return (x * x + y * y + z * z) * (1 - 1e-9);
};

/** 🪢️ Where every organ of the parts hangs, in the frame of its bone, at its vertex nearest to what carries it. The `lasting` organs, which every stage shows, are reached outwards from the wood first, one layer after the other; every other organ then hangs on the nearest it touches of the wood and those, so it keeps its own twig whatever else passes by; the rest is reached from all of them. */
export function attachmentsOf<S extends VolumeSolid>(asset: Asset, wood: readonly VolumeSolid[], organs: readonly Organ<S>[], gap: number, lasting: ReadonlySet<Organ<S>> = new Set()): ReadonlyMap<Organ<S>, Vector3> {
  const out = new Map<Organ<S>, Vector3>();
  let loose = organs.map((organ) => ({ organ, meshes: organ.solids.flatMap((solid) => worldMeshes(asset, solid)) }));
  const trunk = wood.flatMap((solid) => worldMeshes(asset, solid));
  const hang = (entries: typeof loose, front: readonly Mesh[]): typeof loose => {
    const around = reaching(front, gap);
    const reached = entries.filter((entry) => {
      let best: { point: Point; distance2: number } | undefined;
      for (const mesh of entry.meshes)
        for (const other of around(mesh)) {
          if (!touches(mesh, other, gap)) continue;
          best = contact(mesh, other, best?.distance2 ?? Infinity) ?? best;
        }
      if (best === undefined) return false;
      const { o, u, v, w } = framesOf(asset.rig)[entry.organ.bone]!.frame;
      const d = sub(best.point, o as unknown as Point);
      out.set(entry.organ, [dot(d, u as unknown as Point), dot(d, v as unknown as Point), dot(d, w as unknown as Point)]);
      return true;
    });
    loose = loose.filter((entry) => !reached.includes(entry));
    return reached;
  };
  const outwards = (from: readonly Mesh[], eligible: (organ: Organ<S>) => boolean): Mesh[] => {
    const all: Mesh[] = [...from];
    for (let front = from; front.length > 0; ) {
      front = hang(loose.filter((entry) => eligible(entry.organ)), front).flatMap((entry) => entry.meshes);
      for (const mesh of front) all.push(mesh);
    }
    return all;
  };
  const firm = outwards(trunk, (organ) => lasting.has(organ));
  if (firm.length === 0) return out;
  const hung = hang(loose, firm).flatMap((entry) => entry.meshes);
  outwards(hung, () => true);
  return out;
}

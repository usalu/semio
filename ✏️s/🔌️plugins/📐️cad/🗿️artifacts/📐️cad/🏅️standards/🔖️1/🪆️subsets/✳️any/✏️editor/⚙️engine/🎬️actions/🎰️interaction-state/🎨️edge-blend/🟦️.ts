/** 🎨️ What a fillet or chamfer of straight edges of a planar solid allows: every point of the blend moves in proportion to its size, so one analysis gives the largest size and the outline at any size. */
import { ephemeralWeakMap } from "@semio-tech/framework";
import type { Vec3 } from "@semio-tech/framework/3d";
import type { BlendRefusalCode } from "./🗣️refusals/🟦️.ts";

export type BlendShape = "fillet" | "chamfer";

export interface PlanarFace {
  /** ➰️ Point indices; the outline counter-clockwise seen from outside, holes clockwise. */
  readonly loops: readonly (readonly number[])[];
  readonly curved?: boolean;
}

export interface PlanarSolid {
  readonly points: readonly Vec3[];
  readonly faces: readonly PlanarFace[];
  /** ⭕️ Point pairs joined by an arc instead of a straight edge. */
  readonly curvedEdges?: readonly (readonly [number, number])[];
}

/** 📍️ A point of a blend of size `s` lies at `at + rate · s`. */
export interface BlendPoint {
  readonly at: Vec3;
  readonly rate: Vec3;
}

export interface BlendGrip {
  readonly origin: Vec3;
  readonly direction: Vec3;
  readonly perSize: number;
}

export interface BlendAnalysis {
  readonly count: number;
  readonly length: number;
  readonly outward: number;
  readonly inward: number;
  readonly largest: number;
  readonly grip: BlendGrip;
  readonly lines: readonly (readonly BlendPoint[])[];
}

export interface BlendRefused {
  readonly refused: BlendRefusalCode;
}

const EPSILON = 1e-9;
const SHORTEST = 1e-4;
const LEVEL = 1e-3;
const PROBE = 0.1;
const END_CHORDS = 8;

const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const scale = (a: Vec3, s: number): Vec3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: Vec3, b: Vec3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = (a: Vec3): number => Math.hypot(a[0], a[1], a[2]);
const unit = (a: Vec3): Vec3 => scale(a, 1 / norm(a));
const distance = (a: Vec3, b: Vec3): number => norm(sub(a, b));
const lerp = (a: Vec3, b: Vec3, t: number): Vec3 => add(a, scale(sub(b, a), t));
const rounded = (value: number): number => Math.round(value * 1e6);
/** 🥇️ Orders points by x, then y, then z, each rounded to a millionth, so no choice depends on a runtime's own numbering. */
const compare = (a: Vec3, b: Vec3): number => rounded(a[0]) - rounded(b[0]) || rounded(a[1]) - rounded(b[1]) || rounded(a[2]) - rounded(b[2]);
const linePlane = (at: Vec3, along: Vec3, origin: Vec3, normal: Vec3): Vec3 => add(at, scale(along, dot(sub(origin, at), normal) / dot(along, normal)));

function lineLine(a: Vec3, along: Vec3, b: Vec3, other: Vec3): Vec3 | null {
  const normal = cross(along, other);
  const square = dot(normal, normal);
  if (square < 1e-18) return null;
  const between = sub(b, a);
  const on = add(a, scale(along, dot(cross(between, other), normal) / square));
  const across = add(b, scale(other, dot(cross(between, along), normal) / square));
  return distance(on, across) < 1e-7 ? on : null;
}

interface EdgeUse {
  readonly face: number;
  readonly forward: boolean;
}

interface Topology {
  readonly edges: readonly (readonly [number, number])[];
  readonly uses: readonly (readonly EdgeUse[])[];
  readonly normals: readonly Vec3[];
  readonly loops: readonly (readonly (readonly number[])[])[];
  readonly stars: ReadonlyMap<number, { readonly edges: ReadonlySet<number>; readonly faces: ReadonlySet<number> }>;
  readonly curved: ReadonlySet<number>;
}

const pairKey = (a: number, b: number): string => (a < b ? `${a}:${b}` : `${b}:${a}`);

function faceNormal(points: readonly Vec3[], loops: readonly (readonly number[])[]): Vec3 {
  const origin = points[loops[0]![0]!]!;
  let sum: Vec3 = [0, 0, 0];
  for (const loop of loops) loop.forEach((index, i) => (sum = add(sum, cross(sub(points[loop[(i + loop.length - 1) % loop.length]!]!, origin), sub(points[index]!, origin)))));
  return unit(sum);
}

function topologyOf(solid: PlanarSolid): Topology {
  const edges: (readonly [number, number])[] = [];
  const uses: EdgeUse[][] = [];
  const known = new Map<string, number>();
  const stars = new Map<number, { edges: Set<number>; faces: Set<number> }>();
  const loops = solid.faces.map((face, f) =>
    face.loops.map((loop) =>
      loop.map((a, i) => {
        const b = loop[(i + 1) % loop.length]!;
        let edge = known.get(pairKey(a, b));
        if (edge === undefined) {
          edge = edges.push([a, b]) - 1;
          uses.push([]);
          known.set(pairKey(a, b), edge);
        }
        uses[edge]!.push({ face: f, forward: edges[edge]![0] === a });
        for (const vertex of [a, b]) {
          const star = stars.get(vertex) ?? { edges: new Set<number>(), faces: new Set<number>() };
          star.edges.add(edge);
          star.faces.add(f);
          stars.set(vertex, star);
        }
        return edge;
      }),
    ),
  );
  const curved = new Set((solid.curvedEdges ?? []).flatMap(([a, b]) => known.get(pairKey(a, b)) ?? []));
  return { edges, uses, normals: solid.faces.map((face) => faceNormal(solid.points, face.loops)), loops, stars, curved };
}

const topologies = ephemeralWeakMap<PlanarSolid, Topology>("s.plugins.cad.editor.edge-blend-topologies");

function cachedTopology(solid: PlanarSolid): Topology {
  let found = topologies.get(solid);
  if (!found) topologies.set(solid, (found = topologyOf(solid)));
  return found;
}

/** 🔢️ The edges of a solid as point pairs, numbered in the order the faces first walk them. */
export function solidEdges(solid: PlanarSolid): readonly (readonly [number, number])[] {
  return cachedTopology(solid).edges;
}

interface Patch {
  readonly faces: readonly [number, number];
  readonly normals: readonly [Vec3, Vec3];
  readonly into: readonly [Vec3, Vec3];
  readonly tangency: readonly [Vec3, Vec3];
  readonly axis: Vec3;
  readonly sign: number;
  readonly start: Vec3;
  readonly centre: Vec3;
}

interface Plane {
  readonly origin: Vec3;
  readonly normal: Vec3;
}

interface Corner {
  readonly points: ReadonlyMap<number, Vec3>;
  readonly patches: readonly number[];
  readonly cap?: number;
  readonly plane?: Plane;
}

interface Probe {
  readonly solid: PlanarSolid;
  readonly topology: Topology;
  readonly shape: BlendShape;
  readonly size: number;
  readonly patches: ReadonlyMap<number, Patch>;
  readonly corners: ReadonlyMap<number, Corner>;
}

function patchOf(solid: PlanarSolid, topology: Topology, edge: number, shape: BlendShape, size: number): Patch | BlendRefused {
  const [first, second] = [...topology.uses[edge]!].sort((a, b) => a.face - b.face);
  if (!first || !second || topology.uses[edge]!.length !== 2) return { refused: "edge-gone" };
  const normals = [topology.normals[first.face]!, topology.normals[second.face]!] as const;
  const [a, b] = topology.edges[edge]!;
  const start = solid.points[a]!;
  const along = unit(first.forward ? sub(solid.points[b]!, start) : sub(start, solid.points[b]!));
  const axis = cross(normals[0], normals[1]);
  if (norm(axis) < LEVEL) return { refused: "faces-flat" };
  const sign = dot(axis, along) > 0 ? 1 : -1;
  const into = [cross(normals[0], along), cross(normals[1], scale(along, -1))] as const;
  const centre = sub(start, scale(add(normals[0], normals[1]), (sign * size) / (1 + dot(normals[0], normals[1]))));
  const tangency = (side: 0 | 1): Vec3 => (shape === "fillet" ? add(centre, scale(normals[side], sign * size)) : add(start, scale(into[side], size)));
  return { faces: [first.face, second.face], normals, into, tangency: [tangency(0), tangency(1)], axis: unit(axis), sign, start, centre };
}

function cornerOf(solid: PlanarSolid, topology: Topology, vertex: number, picked: readonly number[], patches: ReadonlyMap<number, Patch>, shape: BlendShape, size: number): Corner | BlendRefused {
  const star = topology.stars.get(vertex)!;
  if (star.edges.size !== 3 || star.faces.size !== 3) return { refused: "corner-crowded" };
  const points = new Map<number, Vec3>();
  const faces = [...star.faces].sort((a, b) => a - b);
  if (faces.some((face) => solid.faces[face]!.curved)) return { refused: "face-curved" };
  const origin = solid.points[vertex]!;
  if (picked.length === 1) {
    const patch = patches.get(picked[0]!)!;
    const cap = faces.find((face) => !patch.faces.includes(face))!;
    const plane = { origin, normal: topology.normals[cap]! };
    patch.faces.forEach((face, side) => points.set(face, linePlane(patch.tangency[side]!, patch.axis, plane.origin, plane.normal)));
    return { points, patches: picked, cap, plane };
  }
  if (new Set(picked.map((edge) => patches.get(edge)!.sign)).size > 1) return { refused: "corner-mixed" };
  let shared = -1;
  for (const face of faces) {
    const own = picked.map((edge) => patches.get(edge)!).filter((patch) => patch.faces.includes(face));
    const lines = own.map((patch) => [patch.tangency[patch.faces.indexOf(face) as 0 | 1], patch.axis] as const);
    if (own.length === 1) {
      const third = [...star.edges].find((edge) => !picked.includes(edge) && topology.uses[edge]!.some((use) => use.face === face))!;
      const [a, b] = topology.edges[third]!;
      lines.push([solid.points[a]!, unit(sub(solid.points[b]!, solid.points[a]!))]);
    }
    const found = lineLine(lines[0]![0], lines[0]![1], lines[1]![0], lines[1]![1]);
    if (!found) return { refused: "corner-skewed" };
    points.set(face, found);
    if (own.length === 2) shared = face;
  }
  if (picked.length === 2) {
    const [one, other] = faces.filter((face) => face !== shared).map((face) => points.get(face)!);
    if (distance(one!, other!) > EPSILON) return { refused: "corner-unequal" };
    if (shape === "chamfer") return { points, patches: picked };
    const top = points.get(shared)!;
    const centre = sub(top, scale(topology.normals[shared]!, patches.get(picked[0]!)!.sign * size));
    return { points, patches: picked, plane: { origin: centre, normal: unit(cross(sub(top, centre), sub(one!, centre))) } };
  }
  if (shape === "fillet") {
    const normals = faces.map((face) => topology.normals[face]!);
    const square = normals.some((normal, i) => Math.abs(dot(normal, normals[(i + 1) % 3]!)) < EPSILON && Math.abs(dot(normal, normals[(i + 2) % 3]!)) < EPSILON);
    if (!square) return { refused: "corner-skewed" };
  } else if (picked.some((edge) => {
    const patch = patches.get(edge)!;
    return Math.abs(dot(sub(points.get(patch.faces[0])!, points.get(patch.faces[1])!), patch.axis)) > 1e-7;
  })) return { refused: "corner-skewed" };
  return { points, patches: picked };
}

function probeOf(solid: PlanarSolid, picked: readonly number[], shape: BlendShape): Probe | BlendRefused {
  const topology = cachedTopology(solid);
  if (picked.some((edge) => edge < 0 || edge >= topology.edges.length || !Number.isInteger(edge))) return { refused: "edge-gone" };
  if (picked.some((edge) => topology.curved.has(edge))) return { refused: "edge-curved" };
  if (picked.some((edge) => topology.uses[edge]!.some((use) => solid.faces[use.face]!.curved))) return { refused: "face-curved" };
  const selected = [...new Set(picked)].sort((a, b) => a - b);
  const size = PROBE * Math.min(...selected.map((edge) => distance(solid.points[topology.edges[edge]![0]]!, solid.points[topology.edges[edge]![1]]!)));
  const patches = new Map<number, Patch>();
  const meeting = new Map<number, number[]>();
  for (const edge of selected) {
    for (const vertex of topology.edges[edge]!) meeting.set(vertex, [...(meeting.get(vertex) ?? []), edge]);
    const patch = patchOf(solid, topology, edge, shape, size);
    if ("refused" in patch) return patch;
    patches.set(edge, patch);
  }
  const corners = new Map<number, Corner>();
  for (const [vertex, edges] of meeting) {
    const corner = cornerOf(solid, topology, vertex, edges, patches, shape, size);
    if ("refused" in corner) return corner;
    corners.set(vertex, corner);
  }
  return { solid, topology, shape, size, patches, corners };
}

const movingPoint = (probe: Probe, vertex: number, point: Vec3): BlendPoint => {
  const at = probe.solid.points[vertex]!;
  return { at, rate: scale(sub(point, at), 1 / probe.size) };
};

/** 🏃️ Where a vertex goes on the first of `faces` its corner reaches; a vertex no blend reaches stays. */
function cornerPoint(probe: Probe, vertex: number, faces: readonly number[]): BlendPoint {
  const corner = probe.corners.get(vertex);
  const face = faces.find((candidate) => corner?.points.has(candidate));
  return movingPoint(probe, vertex, face === undefined ? probe.solid.points[vertex]! : corner!.points.get(face)!);
}

interface Rail {
  readonly edge: number;
  readonly face: number | null;
  readonly ends: readonly [BlendPoint, BlendPoint];
}

function railsOf(probe: Probe): readonly Rail[] {
  return probe.topology.edges.flatMap(([a, b], edge): Rail[] => {
    if (probe.topology.curved.has(edge)) return [];
    const patch = probe.patches.get(edge);
    if (patch) return patch.faces.map((face) => ({ edge, face, ends: [cornerPoint(probe, a, [face]), cornerPoint(probe, b, [face])] }));
    const faces = probe.topology.uses[edge]!.map((use) => use.face);
    return [{ edge, face: null, ends: [cornerPoint(probe, a, faces), cornerPoint(probe, b, faces)] }];
  });
}

/** 📐️ How far a point lies along the two directions into the faces of a patch. */
function shares(patch: Patch, point: Vec3): readonly [number, number] {
  const offset = sub(point, patch.start);
  const cosine = dot(patch.into[0], patch.into[1]);
  const [a, b] = [dot(offset, patch.into[0]), dot(offset, patch.into[1])];
  const determinant = 1 - cosine * cosine;
  return [(a - cosine * b) / determinant, (b - cosine * a) / determinant];
}

/** 📏️ The size at which the blend of a patch reaches a point between its two faces. */
function reachingSize(shape: BlendShape, patch: Patch, point: Vec3): number {
  const [a, b] = shares(patch, point);
  if (shape === "chamfer") return a + b;
  const centre = scale(add(patch.normals[0], patch.normals[1]), -patch.sign / (1 + dot(patch.normals[0], patch.normals[1])));
  const square = a * a + b * b + 2 * a * b * dot(patch.into[0], patch.into[1]);
  const mixed = dot(sub(point, patch.start), centre);
  const bend = dot(centre, centre) - 1;
  return (mixed + Math.sqrt(Math.max(mixed * mixed - bend * square, 0))) / bend;
}

/** 📏️ The size at which the blend of one picked edge reaches an edge it does not move. */
function clearance(probe: Probe, edge: number, patch: Patch): number {
  const [from, to] = probe.topology.edges[edge]!;
  const bounds = ([[from, to], [to, from]] as const).map(([here, there]): Plane => {
    const corner = probe.corners.get(here)!;
    const normal = corner.cap === undefined ? patch.axis : probe.topology.normals[corner.cap]!;
    const toward = dot(sub(probe.solid.points[there]!, probe.solid.points[here]!), normal) > 0 ? 1 : -1;
    return { origin: probe.solid.points[here]!, normal: scale(normal, toward) };
  });
  const gauges: readonly ((point: Vec3) => number)[] = [(point) => shares(patch, point)[0], (point) => shares(patch, point)[1], ...bounds.map((plane) => (point: Vec3) => dot(sub(point, plane.origin), plane.normal))];
  let largest = Infinity;
  probe.topology.edges.forEach(([x, y], other) => {
    if (probe.patches.has(other) || probe.corners.has(x) || probe.corners.has(y)) return;
    const [a, b] = [probe.solid.points[x]!, probe.solid.points[y]!];
    let [low, high] = [0, 1];
    for (const gauge of gauges) {
      const [start, end] = [gauge(a) + EPSILON, gauge(b) + EPSILON];
      if (start < 0 && end < 0) low = 2;
      else if (start < 0) low = Math.max(low, start / (start - end));
      else if (end < 0) high = Math.min(high, start / (start - end));
    }
    if (low > high) return;
    for (const t of [low, high]) largest = Math.min(largest, reachingSize(probe.shape, patch, lerp(a, b, t)) - SHORTEST);
  });
  return largest;
}

type Flat = readonly [number, number];

/** 💥️ The first size above zero at which a moving point lies on a segment between two moving points, in a plane. */
function firstContact(point: readonly [Flat, Flat], from: readonly [Flat, Flat], to: readonly [Flat, Flat]): number {
  const area = (u: Flat, v: Flat): number => u[0] * v[1] - u[1] * v[0];
  const minus = (u: Flat, v: Flat): Flat => [u[0] - v[0], u[1] - v[1]];
  const [span, spanRate] = [minus(to[0], from[0]), minus(to[1], from[1])];
  const [offset, offsetRate] = [minus(point[0], from[0]), minus(point[1], from[1])];
  const square = area(spanRate, offsetRate);
  const linear = area(span, offsetRate) + area(spanRate, offset);
  const constant = area(span, offset);
  let roots: readonly number[] = [];
  if (Math.abs(square) < 1e-12) roots = Math.abs(linear) > 1e-12 ? [-constant / linear] : [];
  else {
    const under = linear * linear - 4 * square * constant;
    if (under >= 0) roots = [-1, 1].map((side) => (-linear + side * Math.sqrt(under)) / (2 * square));
  }
  return roots.reduce((best, root) => {
    if (root <= EPSILON) return best;
    const along: Flat = [span[0] + root * spanRate[0], span[1] + root * spanRate[1]];
    const reached: Flat = [offset[0] + root * offsetRate[0], offset[1] + root * offsetRate[1]];
    const length = along[0] ** 2 + along[1] ** 2;
    const share = length > 0 ? (along[0] * reached[0] + along[1] * reached[1]) / length : 0;
    return share >= -EPSILON && share <= 1 + EPSILON ? Math.min(best, root) : best;
  }, Infinity);
}

/** 📏️ The size at which a border of the blend meets another edge of its face that is not its neighbour. */
function collision(probe: Probe, rails: readonly Rail[]): number {
  let largest = Infinity;
  probe.solid.faces.forEach((face, f) => {
    const around = new Set(probe.topology.loops[f]!.flat());
    const rows = rails.filter((rail) => around.has(rail.edge) && (rail.face === null || rail.face === f));
    if (rows.every((row) => row.face === null)) return;
    const loop = face.loops[0]!;
    const origin = probe.solid.points[loop[0]!]!;
    const x = unit(sub(probe.solid.points[loop[1]!]!, origin));
    const y = cross(probe.topology.normals[f]!, x);
    const flat = (point: BlendPoint): readonly [Flat, Flat] => [
      [dot(sub(point.at, origin), x), dot(sub(point.at, origin), y)],
      [dot(point.rate, x), dot(point.rate, y)],
    ];
    rows.forEach((one, i) => {
      for (const other of rows.slice(i + 1)) {
        const vertices = probe.topology.edges[other.edge]!;
        if ((one.face === null && other.face === null) || probe.topology.edges[one.edge]!.some((vertex) => vertices.includes(vertex))) continue;
        for (const [points, line] of [[one, other], [other, one]] as const) {
          for (const point of points.ends) largest = Math.min(largest, firstContact(flat(point), flat(line.ends[0]), flat(line.ends[1])) - SHORTEST);
        }
      }
    });
  });
  return largest;
}

function largestSize(probe: Probe): number {
  const rails = railsOf(probe);
  let largest = Infinity;
  for (const { ends } of rails) {
    const span = sub(ends[1].at, ends[0].at);
    const length = norm(span);
    const growth = dot(sub(ends[1].rate, ends[0].rate), span) / length;
    if (growth < -1e-12) largest = Math.min(largest, (length - SHORTEST) / -growth);
  }
  for (const [edge, patch] of probe.patches) largest = Math.min(largest, clearance(probe, edge, patch));
  return Math.min(largest, collision(probe, rails));
}

/** 🌙️ The end curve of a patch at one of its vertices, from its first face to its second. */
function endCurve(probe: Probe, patch: Patch, vertex: number): readonly BlendPoint[] {
  const corner = probe.corners.get(vertex)!;
  const first = corner.points.get(patch.faces[0])!;
  if (probe.shape === "chamfer") return patch.faces.map((face) => movingPoint(probe, vertex, corner.points.get(face)!));
  const plane = corner.plane ?? { origin: first, normal: patch.axis };
  const x = scale(patch.normals[0], patch.sign);
  const y = cross(patch.axis, x);
  const turn = Math.atan2(patch.sign * dot(patch.normals[1], y), patch.sign * dot(patch.normals[1], x));
  return Array.from({ length: END_CHORDS + 1 }, (_, i) => {
    const angle = (turn * i) / END_CHORDS;
    const on = add(patch.centre, add(scale(x, probe.size * Math.cos(angle)), scale(y, probe.size * Math.sin(angle))));
    return movingPoint(probe, vertex, linePlane(on, patch.axis, plane.origin, plane.normal));
  });
}

function gripOf(probe: Probe, edge: number): BlendGrip {
  const patch = probe.patches.get(edge)!;
  const [a, b] = probe.topology.edges[edge]!;
  const steeper = Math.abs(patch.into[1][2]) - Math.abs(patch.into[0][2]);
  const side = steeper < -EPSILON || (steeper <= EPSILON && compare(patch.into[1], patch.into[0]) > 0) ? 1 : 0;
  return { origin: lerp(probe.solid.points[a]!, probe.solid.points[b]!, 0.5), direction: patch.into[side]!, perSize: distance(patch.tangency[side]!, patch.start) / probe.size };
}

/** 🫳️ The edges around a face, ending with the one that carries the grip: the one whose middle is greatest. */
export function pickedFaceEdges(solid: PlanarSolid, face: number): readonly number[] {
  const topology = cachedTopology(solid);
  const middle = (edge: number): Vec3 => lerp(solid.points[topology.edges[edge]![0]]!, solid.points[topology.edges[edge]![1]]!, 0.5);
  return [...topology.loops[face]!.flat()].sort((a, b) => compare(middle(a), middle(b)));
}

/** 🔬️ Analyses the blend of the picked edges without building it, or names why they cannot be blended. */
export function analyseBlend(solid: PlanarSolid, picked: readonly number[], shape: BlendShape): BlendAnalysis | BlendRefused {
  if (picked.length === 0) return { refused: "no-edges" };
  const probe = probeOf(solid, picked, shape);
  if ("refused" in probe) return probe;
  const lines: (readonly BlendPoint[])[] = [];
  let length = 0;
  let outward = 0;
  for (const [edge, patch] of probe.patches) {
    const [a, b] = probe.topology.edges[edge]!;
    length += distance(solid.points[a]!, solid.points[b]!);
    if (patch.sign > 0) outward++;
    for (const face of patch.faces) lines.push([cornerPoint(probe, a, [face]), cornerPoint(probe, b, [face])]);
    lines.push(endCurve(probe, patch, a), endCurve(probe, patch, b));
  }
  const count = probe.patches.size;
  return { count, length, outward, inward: count - outward, largest: largestSize(probe), grip: gripOf(probe, picked.at(-1)!), lines };
}

/** ✏️ The new edges a blend of `size` creates. */
export function blendOutline(analysis: BlendAnalysis, size: number): readonly (readonly Vec3[])[] {
  return analysis.lines.map((line) => line.map((point) => add(point.at, scale(point.rate, size))));
}

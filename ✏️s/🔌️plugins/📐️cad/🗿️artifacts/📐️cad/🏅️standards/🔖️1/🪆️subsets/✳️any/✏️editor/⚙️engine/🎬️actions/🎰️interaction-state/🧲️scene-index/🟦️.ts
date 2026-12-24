/** 🧲️ The per-session scene index behind `scene.snap` and `scene.host`: built once per model revision, queried by pointer moves through a spatial hash. */
import { ephemeralWeakMap } from "@semio-tech/framework";
import type { Vec3 } from "@semio-tech/framework/3d";
import type { SolidRecord, SpatialObjectRecord } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { type Opening, finiteOrNull, segmentParameter, vec3OrNull } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import type { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { PlanarSolid } from "../🎨️edge-blend/🟦️.ts";

export type SnapKind = "endpoint" | "intersection" | "midpoint" | "center" | "quadrant" | "perpendicular" | "tangent" | "edge" | "nearest" | "grid" | "none";

export interface SceneSnap {
  readonly point: Vec3;
  readonly kind: SnapKind;
  readonly id: string | null;
}

/** 🧱️ A box-shaped element seen as a host: its plan centre line, cross section and base. */
export interface HostFrame {
  readonly start: Vec3;
  readonly end: Vec3;
  readonly thickness: number;
  readonly height: number;
  readonly base: number;
  readonly yaw: number;
}

export interface SceneHost extends HostFrame {
  readonly id: string;
  readonly typology: string;
  readonly parameter: number;
  readonly point: Vec3;
  /** 🕳️ The holes already cut into it, in metres along its axis from `start` and above `base`. */
  readonly openings: readonly Opening[];
}

/** 🧊️ One element of the scene: a box given by its footprint corners in order, an upright cylinder whose frame starts and ends at its centre with its diameter as thickness, or a curve given by its points. */
export type SceneElement = { readonly id: string; readonly typology: string } & (
  | { readonly frame: HostFrame; readonly ring: readonly Vec3[]; readonly openings?: readonly Opening[] }
  | { readonly frame: HostFrame; readonly round: true; readonly openings?: readonly Opening[] }
  | { readonly points: readonly Vec3[] }
);

/** 🪜️ Ranks hosts by their base: `below` takes the highest at or under it, else the lowest over it; `above` only those at or over it, lowest first. */
export type HostLevel = { readonly below: number } | { readonly above: number };

export interface SceneIndex {
  snap(point: Vec3, tolerance: number): SceneSnap;
  /** 🧱️ The nearest host within `tolerance` in plan, measured to its axis or, with `footprint`, to its plan rectangle. */
  host(point: Vec3, typologies: readonly string[], tolerance: number, footprint?: boolean, level?: HostLevel): SceneHost | null;
  /** 🧊️ The prism of a box object; `round` or `curve` for an object that is no prism, `null` for none. */
  solid(id: string): PlanarSolid | "round" | "curve" | null;
}

/** 🪜️ The leading sort key of a host at `base`, or `null` where the level excludes it. */
function hostRank(base: number, level: HostLevel | undefined): readonly number[] | null {
  if (!level) return [0, 0];
  if ("above" in level) return base < level.above - EPSILON ? null : [0, quantum(base)];
  return base > level.below + EPSILON ? [1, quantum(base)] : [0, quantum(-base)];
}

/** 📏️ Plan distance from `point` to the rectangle of a host: its axis widened by half its thickness. */
function footprintGap(point: Vec3, frame: HostFrame): number {
  const length = Math.hypot(frame.end[0] - frame.start[0], frame.end[1] - frame.start[1]);
  if (length === 0) return Math.max(0, Math.hypot(point[0] - frame.start[0], point[1] - frame.start[1]) - frame.thickness / 2);
  const [cos, sin] = [(frame.end[0] - frame.start[0]) / length, (frame.end[1] - frame.start[1]) / length];
  const [x, y] = [point[0] - frame.start[0], point[1] - frame.start[1]];
  const along = x * cos + y * sin;
  return Math.hypot(Math.max(0, -along, along - length), Math.max(0, Math.abs(y * cos - x * sin) - frame.thickness / 2));
}

/** 📐️ Spacing of the world grid points snap falls back to in the app, in metres. */
export const SCENE_GRID_SPACING = 1;
const CELL = 2;
const CELL_LIMIT = 64;
const EPSILON = 1e-9;

interface Candidate {
  readonly kind: "endpoint" | "midpoint" | "center" | "edge";
  readonly order: number;
  readonly id: string;
  readonly a: Vec3;
  readonly b: Vec3;
}

const RANK: Readonly<Record<Candidate["kind"], number>> = { endpoint: 0, midpoint: 1, center: 2, edge: 3 };

const distance = (a: Vec3, b: Vec3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const lerp = (a: Vec3, b: Vec3, t: number): Vec3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const middle = (a: Vec3, b: Vec3): Vec3 => lerp(a, b, 0.5);
const mean = (points: readonly Vec3[]): Vec3 => [0, 1, 2].map((axis) => points.reduce((sum, p) => sum + p[axis]!, 0) / points.length) as unknown as Vec3;
const quantum = (value: number): number => Math.round(value * 1e9);
const roundHalfAway = (value: number): number => Math.sign(value) * Math.round(Math.abs(value));

/** 🧭️ The footprint and centre line of the box with minimum corner `origin`, `extent` and `yaw` about that corner; the axis is its longer plan side. */
export function boxElement(id: string, typology: string, origin: Vec3, extent: Vec3, yaw: number, openings: readonly Opening[] = []): SceneElement {
  const [cos, sin] = [Math.cos(yaw), Math.sin(yaw)];
  const corner = (u: number, v: number): Vec3 => [origin[0] + u * cos - v * sin, origin[1] + u * sin + v * cos, origin[2]];
  const ring = [corner(0, 0), corner(extent[0], 0), corner(extent[0], extent[1]), corner(0, extent[1])];
  const alongY = extent[1] > extent[0];
  const start = alongY ? middle(ring[0]!, ring[1]!) : middle(ring[0]!, ring[3]!);
  const end = alongY ? middle(ring[3]!, ring[2]!) : middle(ring[1]!, ring[2]!);
  return { id, typology, ring, openings, frame: { start, end, thickness: alongY ? extent[0] : extent[1], height: extent[2], base: origin[2], yaw: Math.atan2(end[1] - start[1], end[0] - start[0]) } };
}

/** ⭕️ The element of an upright cylinder standing on `base`. */
export function cylinderElement(id: string, typology: string, base: Vec3, radius: number, height: number): SceneElement {
  return { id, typology, round: true, openings: [], frame: { start: base, end: base, thickness: radius * 2, height, base: base[2], yaw: 0 } };
}

/** 🛢️ The typologies whose bare extent stands for a cylinder on its axis, and for a sphere about its centre. */
const AXIS_FRAMED: readonly string[] = ["building.building.column", "structure.structure.reinforcedconcretecolumn", "aec.building.column", "spatial.shape.solid.cylinder"];
const CENTRE_FRAMED: readonly string[] = ["spatial.shape.solid.sphere", "spatial.shape.entity.anchor"];

/** 🖼️ The element of a scene object that has no exact geometry: `origin` is the axis base of a cylinder typology, the centre of a sphere, else the minimum corner; a part of `shape` `cylinder` takes the corner and is round. */
export function objectElement(object: { readonly id: string; readonly typology: string; readonly origin: Vec3; readonly extent: Vec3; readonly yaw?: number; readonly shape?: string; readonly openings?: readonly Opening[] }): SceneElement {
  const { id, typology, origin, extent, openings } = object;
  const yaw = object.yaw ?? 0;
  const turned = (u: number, v: number, w: number): Vec3 => [origin[0] + u * Math.cos(yaw) - v * Math.sin(yaw), origin[1] + u * Math.sin(yaw) + v * Math.cos(yaw), origin[2] + w];
  if (object.shape === "cylinder") return cylinderElement(id, typology, turned(extent[0] / 2, extent[0] / 2, 0), extent[0] / 2, extent[2]);
  if (AXIS_FRAMED.includes(typology)) {
    const radius = Math.max(extent[0], extent[1]) / 2;
    return boxElement(id, typology, turned(-radius, -radius, 0), [radius * 2, radius * 2, extent[2]], yaw, openings);
  }
  if (CENTRE_FRAMED.includes(typology)) {
    const radius = Math.max(...extent) / 2;
    return boxElement(id, typology, turned(-radius, -radius, -radius), [radius * 2, radius * 2, radius * 2], yaw, openings);
  }
  return boxElement(id, typology, origin, extent, yaw, openings);
}

/** 📦️ The prism of a box element: its footprint ring extruded by its height; top, bottom, then the sides in ring order. */
export function prismSolid(element: SceneElement): PlanarSolid | null {
  if (!("ring" in element)) return null;
  const count = element.ring.length;
  const points = [...element.ring, ...element.ring.map((p): Vec3 => [p[0], p[1], p[2] + element.frame.height])];
  const ring = element.ring.map((_, i) => i);
  const sides = ring.map((a) => {
    const b = (a + 1) % count;
    return { loops: [[a, b, b + count, a + count]] };
  });
  return { points, faces: [{ loops: [ring.map((i) => i + count)] }, { loops: [[...ring].reverse()] }, ...sides] };
}

/** 🕳️ The openings recorded on a host as fractions of its length and height; an unreadable record has none. */
export function recordedOpenings(object: SpatialObjectRecord): readonly Opening[] {
  const rows = object.attributes?.openings;
  if (!Array.isArray(rows)) return [];
  const readable = rows.every((row) => row && typeof row === "object" && ["from", "to", "sill", "head"].every((key) => finiteOrNull((row as Record<string, unknown>)[key]) !== null));
  return readable ? (rows as Opening[]) : [];
}

/** 📏️ Recorded fractions as metres of a host frame. */
export function openingsInFrame(openings: readonly Opening[], frame: HostFrame): readonly Opening[] {
  const length = Math.hypot(frame.end[0] - frame.start[0], frame.end[1] - frame.start[1]);
  return openings.map((o) => ({ from: o.from * length, to: o.to * length, sill: o.sill * frame.height, head: o.head * frame.height }));
}

function frameElement(id: string, typology: string, frame: HostFrame, openings: readonly Opening[] = []): SceneElement {
  const length = Math.hypot(frame.end[0] - frame.start[0], frame.end[1] - frame.start[1]);
  const [nx, ny] = length === 0 ? [0, 0] : [(-(frame.end[1] - frame.start[1]) / length) * (frame.thickness / 2), ((frame.end[0] - frame.start[0]) / length) * (frame.thickness / 2)];
  const side = (p: Vec3, s: number): Vec3 => [p[0] + nx * s, p[1] + ny * s, p[2]];
  return { id, typology, frame, openings, ring: [side(frame.start, -1), side(frame.end, -1), side(frame.end, 1), side(frame.start, 1)] };
}

/** 📍️ The vertex ids and positions one solid owns. */
export function solidVertices(model: Model, solidId: string): ReadonlyMap<string, Vec3> {
  const out = new Map<string, Vec3>();
  for (const shellId of (model.solids as Record<string, { shellIds: readonly string[] }>)[solidId]?.shellIds ?? []) {
    for (const faceId of (model.shells as Record<string, { faceIds: readonly string[] }>)[shellId]?.faceIds ?? []) {
      for (const wireId of (model.faces as Record<string, { wireIds: readonly string[] }>)[faceId]?.wireIds ?? []) {
        for (const edgeId of (model.wires as Record<string, { edgeIds: readonly string[] }>)[wireId]?.edgeIds ?? []) {
          for (const vertexId of (model.edges as Record<string, { vertexIds: readonly string[] }>)[edgeId]?.vertexIds ?? []) {
            const vertex = (model.vertices as Record<string, { position: Vec3 }>)[vertexId];
            if (vertex) out.set(vertexId, vertex.position);
          }
        }
      }
    }
  }
  return out;
}

/** 🧊️ The solid ids an object is made of. */
export function objectSolids(model: Model, object: SpatialObjectRecord): readonly string[] {
  return Object.values(object.primitives).map(String).filter((id) => Object.prototype.hasOwnProperty.call(model.solids, id));
}

function frameFromBox(vertices: readonly Vec3[]): HostFrame | null {
  if (vertices.length !== 8) return null;
  const base = Math.min(...vertices.map((v) => v[2]));
  const height = Math.max(...vertices.map((v) => v[2])) - base;
  const bottom = vertices.filter((v) => Math.abs(v[2] - base) <= 1e-9);
  if (bottom.length !== 4 || height <= 0) return null;
  const centre = mean(bottom);
  const ring = [...bottom].sort((a, b) => Math.atan2(a[1] - centre[1], a[0] - centre[0]) - Math.atan2(b[1] - centre[1], b[0] - centre[0]));
  const sides = [distance(ring[0]!, ring[1]!), distance(ring[1]!, ring[2]!)];
  const long = sides[0]! >= sides[1]! ? 0 : 1;
  const [first, ...others] = bottom;
  const inward = others.reduce<readonly [number, number]>((sum, v) => [sum[0] + v[0] - first![0], sum[1] + v[1] - first![1]], [0, 0]);
  const forward = (ring[long + 1]![0] - ring[long]![0]) * inward[0] + (ring[long + 1]![1] - ring[long]![1]) * inward[1] >= 0;
  const [from, to] = forward ? [ring[long]!, ring[long + 1]!] : [ring[long + 1]!, ring[long]!];
  const length = sides[long]!;
  if (length <= 0 || sides[1 - long]! <= 0) return null;
  const yaw = Math.atan2(to[1] - from[1], to[0] - from[0]);
  const half: Vec3 = [(Math.cos(yaw) * length) / 2, (Math.sin(yaw) * length) / 2, 0];
  return {
    start: [centre[0] - half[0], centre[1] - half[1], base],
    end: [centre[0] + half[0], centre[1] + half[1], base],
    thickness: sides[1 - long]!,
    height,
    base,
    yaw,
  };
}

function authoredFrame(raw: unknown): HostFrame | null {
  if (!raw || typeof raw !== "object") return null;
  const f = raw as Record<string, unknown>;
  const start = vec3OrNull(f.start);
  const end = vec3OrNull(f.end);
  const numbers = [f.thickness, f.height, f.base, f.yaw];
  return start && end && numbers.every((n) => finiteOrNull(n) !== null) ? { start, end, thickness: f.thickness as number, height: f.height as number, base: f.base as number, yaw: f.yaw as number } : null;
}

/** 🧱️ The host frame of an object: the one recorded when it was cut, else the one of its single box solid. */
export function hostFrame(model: Model, object: SpatialObjectRecord): HostFrame | null {
  const recorded = authoredFrame(object.attributes?.hostFrame);
  if (recorded) return recorded;
  const solids = objectSolids(model, object);
  return solids.length === 1 ? frameFromBox([...solidVertices(model, solids[0]!).values()]) : null;
}

/** 🛢️ The element of an object that is one exact upright cylinder without faceted topology. */
function exactCylinder(model: Model, id: string, object: SpatialObjectRecord): SceneElement | null {
  const [first, ...others] = objectSolids(model, object);
  const solid = first === undefined || others.length > 0 ? undefined : (model.solids as Record<string, SolidRecord>)[first];
  const primitive = solid?.shellIds.length === 0 ? solid.solid : undefined;
  if (primitive?.kind !== "cylinder" || Math.hypot(primitive.axis[0], primitive.axis[1]) > EPSILON || primitive.axis[2] <= 0) return null;
  return cylinderElement(id, object.typology, primitive.base, primitive.radius, primitive.height);
}

/** 🧩️ The scene elements of a model, one per object with geometry, in model order. */
export function sceneElements(model: Model): readonly SceneElement[] {
  const out: SceneElement[] = [];
  for (const [id, object] of Object.entries(model.objects)) {
    const round = exactCylinder(model, id, object);
    if (round) {
      out.push(round);
      continue;
    }
    const frame = hostFrame(model, object);
    if (frame) {
      out.push(frameElement(id, object.typology, frame, recordedOpenings(object)));
      continue;
    }
    const points = curvePoints(model, object);
    if (points.length > 1) out.push({ id, typology: object.typology, points });
  }
  return out;
}

function curvePoints(model: Model, object: SpatialObjectRecord): readonly Vec3[] {
  const table = <T>(rows: unknown) => rows as Record<string, T | undefined>;
  const edgeIds = Object.values(object.primitives)
    .map(String)
    .flatMap((id) => table<{ edgeIds: readonly string[] }>(model.wires)[id]?.edgeIds ?? (table(model.edges)[id] ? [id] : []));
  const out: Vec3[] = [];
  for (const edgeId of edgeIds) {
    for (const vertexId of table<{ vertexIds: readonly string[] }>(model.edges)[edgeId]?.vertexIds ?? []) {
      const position = table<{ position: Vec3 }>(model.vertices)[vertexId]?.position;
      if (position && !(out.length > 0 && distance(out[out.length - 1]!, position) <= EPSILON)) out.push(position);
    }
  }
  return out;
}

/** 🏗️ Builds the index of a scene; `grid` is the spacing of the fallback world grid, or `null` for none. */
export function buildSceneIndex(elements: readonly SceneElement[], grid: number | null = SCENE_GRID_SPACING): SceneIndex {
  const cells = new Map<string, Candidate[]>();
  const wide: Candidate[] = [];
  const key = (x: number, y: number): string => `${x},${y}`;
  const put = (candidate: Candidate): void => {
    const [x0, x1] = [Math.floor(Math.min(candidate.a[0], candidate.b[0]) / CELL), Math.floor(Math.max(candidate.a[0], candidate.b[0]) / CELL)];
    const [y0, y1] = [Math.floor(Math.min(candidate.a[1], candidate.b[1]) / CELL), Math.floor(Math.max(candidate.a[1], candidate.b[1]) / CELL)];
    if ((x1 - x0 + 1) * (y1 - y0 + 1) > CELL_LIMIT) {
      wide.push(candidate);
      return;
    }
    for (let x = x0; x <= x1; x++) {
      for (let y = y0; y <= y1; y++) {
        const row = cells.get(key(x, y));
        if (row) row.push(candidate);
        else cells.set(key(x, y), [candidate]);
      }
    }
  };
  elements.forEach((element, order) => {
    const at = (kind: Candidate["kind"], a: Vec3, b: Vec3 = a): void => put({ kind, order, id: element.id, a, b });
    const segments: (readonly [Vec3, Vec3])[] = [];
    if ("points" in element) {
      element.points.forEach((point) => at("endpoint", point));
      for (let i = 1; i < element.points.length; i++) segments.push([element.points[i - 1]!, element.points[i]!]);
      segments.forEach(([a, b]) => at("midpoint", middle(a, b)));
    } else if ("round" in element) {
      const { start, height } = element.frame;
      at("center", start);
      at("center", [start[0], start[1], start[2] + height]);
    } else {
      const { ring, frame } = element;
      [...ring, frame.start, frame.end].forEach((point) => at("endpoint", point));
      ring.forEach((point, i) => segments.push([point, ring[(i + 1) % ring.length]!]));
      segments.forEach(([a, b]) => at("midpoint", middle(a, b)));
      at("center", middle(ring[0]!, ring[2]!));
      segments.push([frame.start, frame.end]);
    }
    for (const [a, b] of segments) if (distance(a, b) > 0) at("edge", a, b);
  });
  const solids = new Map<string, PlanarSolid | "round" | "curve">();
  return {
    solid(id) {
      let found = solids.get(id);
      if (found) return found;
      const element = elements.find((entry) => entry.id === id);
      if (!element) return null;
      found = "round" in element ? "round" : (prismSolid(element) ?? "curve");
      solids.set(id, found);
      return found;
    },
    snap(point, tolerance) {
      let best: { readonly rank: number; readonly gap: number; readonly order: number; readonly snap: SceneSnap } | null = null;
      const consider = (candidate: Candidate): void => {
        const on = candidate.kind === "edge" ? lerp(candidate.a, candidate.b, segmentParameter(point, candidate.a, candidate.b)) : candidate.a;
        const exact = distance(point, on);
        if (exact > tolerance + EPSILON) return;
        const rank = RANK[candidate.kind];
        const gap = quantum(exact);
        if (best && (rank - best.rank || gap - best.gap || candidate.order - best.order) >= 0) return;
        best = { rank, gap, order: candidate.order, snap: { point: on, kind: candidate.kind, id: candidate.id } };
      };
      for (let x = Math.floor((point[0] - tolerance - EPSILON) / CELL); x <= Math.floor((point[0] + tolerance + EPSILON) / CELL); x++) {
        for (let y = Math.floor((point[1] - tolerance - EPSILON) / CELL); y <= Math.floor((point[1] + tolerance + EPSILON) / CELL); y++) cells.get(key(x, y))?.forEach(consider);
      }
      wide.forEach(consider);
      const found = best as { readonly snap: SceneSnap } | null;
      if (found) return found.snap;
      if (grid !== null && grid > 0) {
        const on: Vec3 = [roundHalfAway(point[0] / grid) * grid, roundHalfAway(point[1] / grid) * grid, point[2]];
        if (distance(point, on) <= tolerance + EPSILON) return { point: on, kind: "grid", id: null };
      }
      return { point, kind: "none", id: null };
    },
    host(point, typologies, tolerance, footprint = false, level) {
      let best: SceneHost | null = null;
      let bestKey: readonly number[] = [];
      for (const element of elements) {
        if ("points" in element || !typologies.includes(element.typology)) continue;
        const { frame } = element;
        const flat: Vec3 = [point[0], point[1], frame.base];
        const parameter = segmentParameter(flat, frame.start, frame.end);
        const on = lerp(frame.start, frame.end, parameter);
        const gap = footprint ? footprintGap(flat, frame) : distance(flat, on);
        if (gap > tolerance + EPSILON) continue;
        const rank = hostRank(frame.base, level);
        if (!rank) continue;
        const key = [...rank, quantum(gap)];
        const better = key.findIndex((part, i) => part !== bestKey[i]);
        if (best && (better < 0 || key[better]! > bestKey[better]!)) continue;
        bestKey = key;
        best = { id: element.id, typology: element.typology, ...frame, parameter, point: on, openings: openingsInFrame(element.openings ?? [], frame) };
      }
      return best;
    },
  };
}

const SCENE_INDEXES = ephemeralWeakMap<Model, { readonly revision: number | null; readonly index: SceneIndex }>("s.plugins.cad.editor.scene-index");

const SCENE_GRIDS = ephemeralWeakMap<Model, { readonly spacing: number | null }>("s.plugins.cad.editor.scene-grid");

/** 🕸️ Sets the fallback world grid the snaps of `model` use; `null` for none. */
export function setSceneGrid(model: Model, spacing: number | null): void {
  SCENE_GRIDS.set(model, { spacing });
  SCENE_INDEXES.set(model, { revision: -1, index: buildSceneIndex([], spacing) });
}

/** 🧷️ Attaches a caller-built index that answers for `model` whatever its revision, as the Rust engine's `attach_scene`. */
export function attachSceneIndex(model: Model, index: SceneIndex): void {
  SCENE_INDEXES.set(model, { revision: null, index });
}

/** ♻️ The index of `model`, rebuilt only when its revision changed. */
export function sceneIndexFor(model: Model): SceneIndex {
  const cached = SCENE_INDEXES.get(model);
  if (cached && (cached.revision === null || cached.revision === model.revision)) return cached.index;
  const grid = SCENE_GRIDS.get(model);
  const index = buildSceneIndex(sceneElements(model), grid ? grid.spacing : SCENE_GRID_SPACING);
  SCENE_INDEXES.set(model, { revision: model.revision, index });
  return index;
}

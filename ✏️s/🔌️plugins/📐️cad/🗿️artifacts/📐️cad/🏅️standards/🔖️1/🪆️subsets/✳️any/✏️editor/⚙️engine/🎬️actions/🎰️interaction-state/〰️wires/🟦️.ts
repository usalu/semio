/** 〰️ `scene.wires`: the distinct connected wires of a selection of curves. */
import type { Vec3 } from "@semio-tech/framework/3d";
import type { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { sceneElements } from "../🧲️scene-index/🟦️.ts";

export interface SceneWire {
  readonly id: string;
  readonly edges: readonly string[];
  readonly closed: boolean;
  readonly length: number | null;
  readonly start: Vec3 | null;
  readonly end: Vec3 | null;
}

/** 〰️ One whole curve: its segment ids in order and its points; `length` is `null` when a segment is curved. */
export interface SceneCurve {
  readonly ids: readonly string[];
  readonly points: readonly Vec3[];
  readonly length: number | null;
}

/** 🧩️ One segment of an object; consecutive segments of one `object` chain while each starts where the last ends. */
export interface SceneSegment {
  readonly id: string;
  readonly object?: string;
  readonly points: readonly Vec3[];
  readonly curved?: boolean;
}

const JOIN = 1e-6;
const distance = (a: Vec3, b: Vec3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const sum = (lengths: readonly (number | null)[]): number | null => lengths.reduce<number | null>((total, length) => (total === null || length === null ? null : total + length), 0);

/** ⛓️ The whole curve of each segment id. */
export function chainCurves(segments: readonly SceneSegment[]): ReadonlyMap<string, SceneCurve> {
  const out = new Map<string, { ids: string[]; points: Vec3[]; length: number | null }>();
  const open = new Map<string, { ids: string[]; points: Vec3[]; length: number | null }>();
  for (const segment of segments) {
    if (segment.points.length < 2) continue;
    let curve = segment.object === undefined ? undefined : open.get(segment.object);
    if (!curve || distance(curve.points.at(-1)!, segment.points[0]!) > JOIN) {
      curve = { ids: [], points: [segment.points[0]!], length: 0 };
      if (segment.object !== undefined) open.set(segment.object, curve);
    }
    curve.ids.push(segment.id);
    curve.points.push(...segment.points.slice(1));
    const length = segment.curved ? null : segment.points.slice(1).reduce((total, point, i) => total + distance(segment.points[i]!, point), 0);
    curve.length = sum([curve.length, length]);
    out.set(segment.id, curve);
  }
  return out;
}

/** 〰️ Expands each picked segment to its whole curve and joins curves that share an end; a wire without a branch lists its segments in walking order from a free end. `null` without a selection list. */
export function distinctWires(curves: ReadonlyMap<string, SceneCurve>, selection: unknown): readonly SceneWire[] | null {
  if (!Array.isArray(selection)) return null;
  const picked = new Map<SceneCurve, string>();
  for (const target of selection) {
    const id = typeof target === "string" ? target : (target as { id?: unknown } | null)?.id;
    const curve = typeof id === "string" ? curves.get(id) : undefined;
    if (curve && !picked.has(curve)) picked.set(curve, id as string);
  }
  const members = new Map([...picked].map(([curve, id]) => [id, curve]));
  const ids = [...members.keys()];
  const vertices: Vec3[] = [];
  const vertexOf = (point: Vec3): number => {
    const found = vertices.findIndex((vertex) => distance(vertex, point) <= JOIN);
    return found >= 0 ? found : vertices.push(point) - 1;
  };
  const ends = new Map(ids.map((id) => [id, [vertexOf(members.get(id)!.points[0]!), vertexOf(members.get(id)!.points.at(-1)!)] as const]));
  const out: SceneWire[] = [];
  let left = ids;
  while (left.length > 0) {
    const group = [left[0]!];
    const reached = new Set<number>(ends.get(group[0]!));
    for (;;) {
      const more = left.filter((id) => !group.includes(id) && ends.get(id)!.some((vertex) => reached.has(vertex)));
      if (more.length === 0) break;
      group.push(...more);
      more.forEach((id) => ends.get(id)!.forEach((vertex) => reached.add(vertex)));
    }
    group.sort((a, b) => ids.indexOf(a) - ids.indexOf(b));
    left = left.filter((id) => !group.includes(id));
    const uses = group.flatMap((id) => ends.get(id)!);
    const degree = (vertex: number): number => uses.filter((used) => used === vertex).length;
    const wire = { id: group[0]!, closed: uses.every((vertex) => degree(vertex) === 2), length: sum(group.map((id) => members.get(id)!.length)) };
    if (uses.some((vertex) => degree(vertex) > 2)) {
      out.push({ ...wire, edges: group.flatMap((id) => members.get(id)!.ids), start: null, end: null });
      continue;
    }
    let at = uses.find((vertex) => degree(vertex) === 1) ?? ends.get(group[0]!)![0];
    const start = vertices[at]!;
    const walked = new Set<string>();
    const edges: string[] = [];
    while (walked.size < group.length) {
      const step = group.find((id) => !walked.has(id) && ends.get(id)!.includes(at))!;
      walked.add(step);
      const [first, second] = ends.get(step)!;
      edges.push(...(first === at ? members.get(step)!.ids : [...members.get(step)!.ids].reverse()));
      at = first === at ? second : first;
    }
    out.push({ ...wire, edges, start, end: vertices[at]! });
  }
  return out;
}

/** 🧵️ The whole curves of a model by segment, wire and curve-object id. */
export function sceneCurves(model: Model): ReadonlyMap<string, SceneCurve> {
  const table = <T>(rows: unknown) => rows as Record<string, T | undefined>;
  const vertices = table<{ position: Vec3 }>(model.vertices);
  const edges = table<{ vertexIds: readonly string[]; curve?: unknown }>(model.edges);
  const wires = Object.entries(model.wires as unknown as Record<string, { edgeIds: readonly string[] }>);
  const segment = (id: string, object?: string, after?: Vec3): SceneSegment => {
    const edge = edges[id];
    const ordered = (edge?.vertexIds ?? []).flatMap((vertexId) => (vertices[vertexId] ? [vertices[vertexId]!.position] : []));
    const flip = after !== undefined && ordered.length > 1 && distance(after, ordered.at(-1)!) <= JOIN && distance(after, ordered[0]!) > JOIN;
    return { id, ...(object === undefined ? {} : { object }), points: flip ? [...ordered].reverse() : ordered, curved: Boolean(edge?.curve) };
  };
  const segments: SceneSegment[] = [];
  const inWire = new Set<string>();
  for (const [wireId, wire] of wires) {
    let last: Vec3 | undefined;
    for (const edgeId of wire.edgeIds) {
      const next = segment(edgeId, wireId, last);
      last = next.points.at(-1);
      segments.push(next);
      inWire.add(edgeId);
    }
  }
  for (const id of Object.keys(model.edges)) if (!inWire.has(id)) segments.push(segment(id));
  const out = new Map(chainCurves(segments));
  for (const [wireId, wire] of wires) {
    const curve = out.get(wire.edgeIds[0] ?? "");
    if (curve) out.set(wireId, curve);
  }
  for (const element of sceneElements(model)) if ("points" in element && !out.has(element.id) && element.points.length > 1) out.set(element.id, chainCurves([{ id: element.id, points: element.points }]).get(element.id)!);
  return out;
}

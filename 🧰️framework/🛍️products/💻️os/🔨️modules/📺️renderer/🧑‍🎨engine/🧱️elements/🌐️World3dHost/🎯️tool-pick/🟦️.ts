/** 🎯️ Tool picking: while a tool asks for operands, the host picks exactly one object or sub-element of an accepted kind,
 * outlines it before the click and keeps the document selection untouched. The rules are shared with the wgpu host through
 * `🧪️tests/🧫️fixtures/🎯️tool-pick.json`. */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { isCurveOnlyWorldMesh } from "../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import type { WorldEngagementPreviewItem, WorldInstanceRecord, WorldMeshData, WorldMeshRecord } from "../🔭️scene-schema/🟦️.ts";

export type World3dToolPickRequest = { readonly accept: readonly string[]; readonly picked?: readonly string[] };
export type World3dPoint = readonly [number, number, number];
export type World3dToolPickElement = "object" | "vertex" | "edge" | "face";
export type World3dToolPickProjection = (point: World3dPoint) => { readonly x: number; readonly y: number; readonly depth: number } | null;
export type World3dToolPickResult =
  | { readonly type: "pick"; readonly objectId: string; readonly element: World3dToolPickElement; readonly index?: number; readonly point: World3dPoint }
  | { readonly type: "refused"; readonly kind: string }
  | { readonly type: "none" };

/** 📏️ Screen distances within which a point or a line counts as under the pointer. */
export const WORLD3D_TOOL_PICK_TOLERANCE_PX = { vertex: 10, edge: 8 } as const;

type Hit = { readonly distance: number; readonly depth: number; readonly point: World3dPoint; readonly index: number };
type ObjectHits = { readonly instance: WorldInstanceRecord; readonly kind: string; vertex?: Hit; edge?: Hit; face?: Hit };

const WHOLE_OBJECT_ACCEPTS: Readonly<Record<string, readonly string[]>> = { wire: ["wire", "edge"], edge: ["wire", "edge"], face: ["face", "shell"], shell: ["shell"], solid: ["solid", "shell"] };

function placed(instance: WorldInstanceRecord, data: readonly number[], at: number): World3dPoint {
  const scale = instance.scale ?? [1, 1, 1];
  const [qx, qy, qz, qw] = instance.rotation ?? [0, 0, 0, 1];
  const position = instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0];
  const x = data[at]! * scale[0], y = data[at + 1]! * scale[1], z = data[at + 2]! * scale[2];
  const tx = 2 * (qy * z - qz * y), ty = 2 * (qz * x - qx * z), tz = 2 * (qx * y - qy * x);
  return [x + qw * tx + (qy * tz - qz * ty) + position[0], y + qw * ty + (qz * tx - qx * tz) + position[1], z + qw * tz + (qx * ty - qy * tx) + position[2]];
}

const mix = (a: World3dPoint, b: World3dPoint, t: number): World3dPoint => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const closer = (held: Hit | undefined, next: Hit): Hit => !held || next.distance < held.distance || (next.distance === held.distance && next.depth < held.depth) ? next : held;

function objectHits(instance: WorldInstanceRecord, mesh: WorldMeshData, pointer: readonly [number, number], project: World3dToolPickProjection): ObjectHits {
  const hits: ObjectHits = { instance, kind: instance.pickKind ?? (isCurveOnlyWorldMesh(mesh) ? "wire" : "solid") };
  const [px, py] = pointer;
  (mesh.vertexIds ?? []).forEach((index, at) => {
    if (index < 0 || index === 0xffffffff) return;
    const point = placed(instance, mesh.positions, at * 3), screen = project(point);
    if (!screen) return;
    const distance = Math.hypot(screen.x - px, screen.y - py);
    if (distance <= WORLD3D_TOOL_PICK_TOLERANCE_PX.vertex) hits.vertex = closer(hits.vertex, { distance, depth: screen.depth, point, index });
  });
  const edges = mesh.edgePositions ?? [];
  for (let at = 0; at + 6 <= edges.length; at += 6) {
    const from = placed(instance, edges, at), to = placed(instance, edges, at + 3), a = project(from), b = project(to);
    if (!a || !b) continue;
    const dx = b.x - a.x, dy = b.y - a.y, length = dx * dx + dy * dy;
    const t = length > 0 ? Math.min(1, Math.max(0, ((px - a.x) * dx + (py - a.y) * dy) / length)) : 0;
    const distance = Math.hypot(a.x + dx * t - px, a.y + dy * t - py);
    if (distance <= WORLD3D_TOOL_PICK_TOLERANCE_PX.edge) hits.edge = closer(hits.edge, { distance, depth: a.depth + (b.depth - a.depth) * t, point: mix(from, to, t), index: mesh.edgeIds?.[at / 6] ?? -1 });
  }
  for (let at = 0; at + 3 <= mesh.indices.length; at += 3) {
    const corners = [0, 1, 2].map(corner => placed(instance, mesh.positions, mesh.indices[at + corner]! * 3));
    const [a, b, c] = corners.map(project);
    if (!a || !b || !c) continue;
    const area = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
    if (Math.abs(area) < 1e-9) continue;
    const u = ((b.y - c.y) * (px - c.x) + (c.x - b.x) * (py - c.y)) / area;
    const v = ((c.y - a.y) * (px - c.x) + (a.x - c.x) * (py - c.y)) / area;
    const w = 1 - u - v;
    if (u < 0 || v < 0 || w < 0) continue;
    const depth = u * a.depth + v * b.depth + w * c.depth;
    if (hits.face && hits.face.depth <= depth) continue;
    const point = [0, 1, 2].map(axis => u * corners[0]![axis]! + v * corners[1]![axis]! + w * corners[2]![axis]!) as unknown as World3dPoint;
    hits.face = { distance: 0, depth, point, index: mesh.faceIds?.[at / 3] ?? -1 };
  }
  return hits;
}

function taken(hits: ObjectHits, accept: readonly string[]): World3dToolPickResult | undefined {
  const whole = hits.edge ?? hits.vertex ?? hits.face;
  if (!whole) return undefined;
  if (WHOLE_OBJECT_ACCEPTS[hits.kind]?.some(kind => accept.includes(kind))) return { type: "pick", objectId: hits.instance.id, element: "object", point: whole.point };
  if (hits.instance.componentPickable === false) return undefined;
  for (const element of ["vertex", "edge", "face"] as const) {
    const hit = hits[element];
    if (hit && hit.index >= 0 && accept.includes(element)) return { type: "pick", objectId: hits.instance.id, element, index: hit.index, point: hit.point };
  }
  return undefined;
}

/** 🎯️ The element a click at `pointer` takes. Lines and points are drawn over surfaces and therefore win over them; an object
 * of an accepted kind is taken whole, any other one gives its accepted vertex, edge or face. */
export function world3dToolPickResolve(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], pointer: readonly [number, number], accept: readonly string[], project: World3dToolPickProjection): World3dToolPickResult {
  const meshById = new Map(meshes.map(mesh => [mesh.id, mesh.data]));
  const under = instances.flatMap(instance => {
    const mesh = meshById.get(instance.meshId ?? instance.id);
    if (!mesh || instance.disabled || instance.provisional) return [];
    const hits = objectHits(instance, mesh, pointer, project);
    return hits.vertex || hits.edge || hits.face ? [hits] : [];
  });
  const rank = (hits: ObjectHits) => hits.edge ?? hits.vertex;
  under.sort((a, b) => {
    const left = rank(a), right = rank(b);
    if (left && right) return left.distance - right.distance || left.depth - right.depth;
    if (left || right) return left ? -1 : 1;
    return a.face!.depth - b.face!.depth;
  });
  for (const hits of under) {
    const result = taken(hits, accept);
    if (result) return result;
  }
  return under[0] ? { type: "refused", kind: under[0].kind } : { type: "none" };
}

/** 🖍️ What is drawn for one element: a vertex as a point, an edge as its pieces, a face as its boundary, an object as its
 * edges (its triangle boundary when it has none). */
export function world3dToolPickOutline(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], objectId: string, element: World3dToolPickElement, index?: number): readonly WorldEngagementPreviewItem[] {
  const instance = instances.find(entry => entry.id === objectId);
  const mesh = instance && meshes.find(entry => entry.id === (instance.meshId ?? instance.id))?.data;
  if (!instance || !mesh) return [];
  const segment = (from: World3dPoint, to: World3dPoint): WorldEngagementPreviewItem => ({ kind: "segment", from, to });
  if (element === "vertex") {
    const at = mesh.vertexIds?.indexOf(index!) ?? -1;
    return at < 0 ? [] : [{ kind: "point", position: placed(instance, mesh.positions, at * 3) }];
  }
  const edges = mesh.edgePositions ?? [];
  if (element === "edge" || (element === "object" && edges.length > 0)) {
    const items: WorldEngagementPreviewItem[] = [];
    for (let at = 0; at + 6 <= edges.length; at += 6) if (element === "object" || mesh.edgeIds?.[at / 6] === index) items.push(segment(placed(instance, edges, at), placed(instance, edges, at + 3)));
    return items;
  }
  const boundary = new Map<string, readonly [number, number] | null>();
  for (let at = 0; at + 3 <= mesh.indices.length; at += 3) {
    if (element === "face" && mesh.faceIds?.[at / 3] !== index) continue;
    for (let corner = 0; corner < 3; corner += 1) {
      const a = mesh.indices[at + corner]!, b = mesh.indices[at + ((corner + 1) % 3)]!;
      const key = a < b ? `${a}:${b}` : `${b}:${a}`;
      boundary.set(key, boundary.has(key) ? null : [a, b]);
    }
  }
  return [...boundary.values()].flatMap(pair => pair ? [segment(placed(instance, mesh.positions, pair[0] * 3), placed(instance, mesh.positions, pair[1] * 3))] : []);
}

const KIND_NAMES: Readonly<Record<string, { readonly en: string; readonly de: string }>> = {
  vertex: { en: "vertex", de: "Eckpunkt" },
  edge: { en: "edge", de: "Kante" },
  wire: { en: "curve", de: "Kurve" },
  face: { en: "face", de: "Fläche" },
  shell: { en: "surface", de: "Oberfläche" },
  solid: { en: "solid", de: "Körper" },
};

/** 🗣️ Why a click was refused and what can be clicked instead, in the document's language; a locale without a row gets every language. */
export function world3dToolPickMessage(kind: string, accept: readonly string[], locale: string): string {
  const sentence = (language: "en" | "de") => {
    const name = (entry: string) => KIND_NAMES[entry]?.[language] ?? entry;
    const list = accept.map(name).join(", ");
    return language === "de" ? `Hier nicht wählbar: ${name(kind)}. Anklickbar: ${list}.` : `Not accepted here: ${name(kind)}. Click: ${list}.`;
  };
  return localizedLabelTextV1({ en: sentence("en"), de: sentence("de") }, locale);
}

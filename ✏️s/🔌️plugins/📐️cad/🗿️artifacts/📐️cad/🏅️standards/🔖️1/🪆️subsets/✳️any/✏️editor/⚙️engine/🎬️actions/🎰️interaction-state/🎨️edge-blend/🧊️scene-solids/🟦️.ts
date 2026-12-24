/** 🧊️ The planar solids behind picked ids: model topology, or the prism of a box object of the scene; what `scene.edgeBlend`, `blend-outline` and the selection records read. */
import { ephemeralWeakMap } from "@semio-tech/framework";
import type { Vec3 } from "@semio-tech/framework/3d";
import type { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { objectSolids, sceneIndexFor } from "../../🧲️scene-index/🟦️.ts";
import { type BlendAnalysis, type BlendShape, type PlanarSolid, analyseBlend, blendOutline, pickedFaceEdges, solidEdges } from "../🟦️.ts";
import { BLEND_REFUSALS, type BlendRefusalCode } from "../🗣️refusals/🟦️.ts";

export type OwnerKind = "solid" | "face" | "wire";

export interface Owner {
  readonly owner: string;
  readonly ownerKind: OwnerKind;
}

/** 🧱️ One solid with the ids its edges and faces answer to. */
export interface OwnedSolid {
  readonly object: string;
  readonly solid: PlanarSolid;
  readonly edges: ReadonlyMap<string, number>;
  readonly faces: ReadonlyMap<string, number>;
}

const table = <Row>(rows: unknown) => rows as Record<string, Row | undefined>;
const has = (rows: unknown, id: string): boolean => Object.prototype.hasOwnProperty.call(rows as object, id);

const sub = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: Vec3, b: Vec3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

function loopOf(ends: readonly (readonly [number, number])[]): number[] {
  const left = [...ends];
  const first = left.shift();
  if (!first) return [];
  const loop = [...first];
  while (left.length > 0) {
    const at = loop.at(-1)!;
    const next = left.findIndex((pair) => pair.includes(at));
    if (next < 0) return [];
    const [a, b] = left.splice(next, 1)[0]!;
    loop.push(a === at ? b : a);
  }
  if (loop.at(-1) === loop[0]) loop.pop();
  if (loop.length > 2 && ends.length === 1) return [];
  return loop;
}

/** 🧭️ Turns every loop so that each edge is walked once each way, then all of them so that the volume is positive. */
function orient(points: readonly Vec3[], faces: { loops: number[][]; curved?: boolean }[]): void {
  const loops = faces.flatMap((face) => face.loops);
  const walks = new Map<string, { loop: number[]; forward: boolean }[]>();
  const keysOf = (loop: readonly number[]) => loop.map((a, i) => {
    const b = loop[(i + 1) % loop.length]!;
    return { key: a < b ? `${a}:${b}` : `${b}:${a}`, forward: a < b };
  });
  for (const loop of loops) for (const { key, forward } of keysOf(loop)) walks.set(key, [...(walks.get(key) ?? []), { loop, forward }]);
  const settled = new Set<number[]>();
  for (const seed of loops) {
    if (settled.has(seed)) continue;
    settled.add(seed);
    const queue = [seed];
    for (let at = 0; at < queue.length; at++) {
      for (const { key, forward } of keysOf(queue[at]!)) {
        for (const other of walks.get(key)!) {
          if (settled.has(other.loop)) continue;
          if (keysOf(other.loop).find((walk) => walk.key === key)!.forward === forward) other.loop.reverse();
          settled.add(other.loop);
          queue.push(other.loop);
        }
      }
    }
  }
  const volume = loops.reduce((sum, loop) => sum + loop.slice(1, -1).reduce((part, b, i) => part + dot(points[loop[0]!]!, cross(points[b]!, points[loop[i + 2]!]!)), 0), 0);
  if (volume < 0) for (const loop of loops) loop.reverse();
}

function planar(points: readonly Vec3[], loops: readonly (readonly number[])[]): boolean {
  const [a, ...rest] = loops.flat().map((i) => points[i]!);
  let normal: Vec3 = [0, 0, 0];
  for (let i = 1; i < rest.length && Math.hypot(...normal) <= 1e-9; i++) normal = cross(sub(rest[0]!, a!), sub(rest[i]!, a!));
  const length = Math.hypot(...normal);
  return length > 1e-9 && rest.every((point) => Math.abs(dot(sub(point, a!), normal)) / length <= 1e-6);
}

/** 🕸️ A solid of the model with its topology, or `null` for one without faces. */
function modelSolid(model: Model, object: string, solidId: string): OwnedSolid | null {
  const vertices = table<{ position: Vec3 }>(model.vertices);
  const edges = table<{ vertexIds: readonly string[]; curve?: unknown }>(model.edges);
  const points: Vec3[] = [];
  const pointByPlace = new Map<string, number>();
  const pointOf = (id: string): number => {
    const position = vertices[id]!.position;
    const place = position.map((value) => Math.round(value * 1e7)).join(",");
    let index = pointByPlace.get(place);
    if (index === undefined) pointByPlace.set(place, (index = points.push(position) - 1));
    return index;
  };
  const faces: { loops: number[][]; curved?: boolean }[] = [];
  const faceIds: string[] = [];
  const edgePoints = new Map<string, readonly [number, number]>();
  const curvedEdges: (readonly [number, number])[] = [];
  for (const shellId of table<{ shellIds: readonly string[] }>(model.solids)[solidId]?.shellIds ?? []) {
    for (const faceId of table<{ faceIds: readonly string[] }>(model.shells)[shellId]?.faceIds ?? []) {
      const face = table<{ wireIds: readonly string[]; surface?: { kind?: string } }>(model.faces)[faceId];
      if (!face) continue;
      const loops = face.wireIds.map((wireId) =>
        loopOf(
          (table<{ edgeIds: readonly string[] }>(model.wires)[wireId]?.edgeIds ?? []).flatMap((edgeId) => {
            const edge = edges[edgeId];
            const [a, b] = edge?.vertexIds ?? [];
            if (!a || !b || !vertices[a] || !vertices[b]) return [];
            const pair = [pointOf(a), pointOf(b)] as const;
            edgePoints.set(edgeId, pair);
            if (edge!.curve) curvedEdges.push(pair);
            return [pair];
          }),
        ),
      );
      const bounded = loops.filter((loop) => loop.length > 2);
      if (bounded.length === 0) continue;
      faceIds.push(faceId);
      faces.push({ loops: bounded, curved: (face.surface?.kind !== undefined && face.surface.kind !== "plane") || bounded.length !== loops.length });
    }
  }
  if (faces.length === 0) return null;
  orient(points, faces);
  for (const face of faces) face.curved ||= !planar(points, face.loops);
  const solid: PlanarSolid = { points, faces, curvedEdges };
  const numbered = solidEdges(solid);
  const index = new Map<string, number>();
  for (const [edgeId, [a, b]] of edgePoints) {
    const at = numbered.findIndex(([x, y]) => (x === a && y === b) || (x === b && y === a));
    if (at >= 0) index.set(edgeId, at);
  }
  numbered.forEach((_, n) => index.set(`${object}.edge.${n}`, n));
  return { object, solid, edges: index, faces: new Map(faceIds.flatMap((id, n) => [[id, n], [`${object}.face.${n}`, n]] as const)) };
}

interface Catalogue {
  readonly revision: number;
  readonly solids: ReadonlyMap<string, readonly OwnedSolid[]>;
  readonly owners: ReadonlyMap<string, Owner>;
  readonly byEntity: ReadonlyMap<string, OwnedSolid>;
}

function catalogueOf(model: Model): Catalogue {
  const solids = new Map<string, readonly OwnedSolid[]>();
  const owners = new Map<string, Owner>();
  const byEntity = new Map<string, OwnedSolid>();
  const wires = table<{ edgeIds: readonly string[] }>(model.wires);
  const edges = table<{ vertexIds: readonly string[] }>(model.edges);
  const claim = (id: string, owner: Owner): void => void (owners.has(id) || owners.set(id, owner));
  const claimEdge = (id: string, owner: Owner): void => {
    claim(id, owner);
    for (const vertex of edges[id]?.vertexIds ?? []) claim(vertex, owner);
  };
  const claimWire = (id: string, owner: Owner): void => {
    claim(id, owner);
    for (const edge of wires[id]?.edgeIds ?? []) claimEdge(edge, owner);
  };
  const claimFace = (id: string, owner: Owner): void => {
    claim(id, owner);
    for (const wire of table<{ wireIds: readonly string[] }>(model.faces)[id]?.wireIds ?? []) claimWire(wire, owner);
  };
  for (const [object, record] of Object.entries(model.objects)) {
    const own = objectSolids(model, record).flatMap((id) => {
      const built = modelSolid(model, object, id);
      if (!built) return [];
      const owner: Owner = { owner: object, ownerKind: "solid" };
      claim(id, owner);
      for (const shell of table<{ shellIds: readonly string[] }>(model.solids)[id]?.shellIds ?? []) for (const face of table<{ faceIds: readonly string[] }>(model.shells)[shell]?.faceIds ?? []) claimFace(face, owner);
      for (const key of [...built.edges.keys(), ...built.faces.keys()]) if (!byEntity.has(key)) byEntity.set(key, built);
      return [built];
    });
    if (own.length > 0) solids.set(object, own);
  }
  for (const [object, record] of Object.entries(model.objects)) {
    for (const id of Object.values(record.primitives).map(String)) {
      if (has(model.faces, id)) claimFace(id, { owner: object, ownerKind: "face" });
      else if (has(model.wires, id)) claimWire(id, { owner: object, ownerKind: "wire" });
      else if (has(model.edges, id)) claimEdge(id, { owner: object, ownerKind: "wire" });
    }
  }
  return { revision: model.revision, solids, owners, byEntity };
}

const catalogues = ephemeralWeakMap<Model, Catalogue>("s.plugins.cad.editor.edge-blend-catalogues");

function catalogue(model: Model): Catalogue {
  let found = catalogues.get(model);
  if (!found || found.revision !== model.revision) catalogues.set(model, (found = catalogueOf(model)));
  return found;
}

const prisms = ephemeralWeakMap<PlanarSolid, OwnedSolid>("s.plugins.cad.editor.edge-blend-prisms");

function sceneSolid(object: string, solid: PlanarSolid): OwnedSolid {
  let found = prisms.get(solid);
  if (!found) {
    found = { object, solid, edges: new Map(solidEdges(solid).map((_, n) => [`${object}.edge.${n}`, n])), faces: new Map(solid.faces.map((_, n) => [`${object}.face.${n}`, n])) };
    prisms.set(solid, found);
  }
  return found;
}

/** 🧱️ The solid of an object: its model topology, else the prism of its box in the scene. */
export function ownedSolid(model: Model, object: string): OwnedSolid | "round" | "curve" | null {
  const own = catalogue(model).solids.get(object)?.[0];
  if (own) return own;
  const found = sceneIndexFor(model).solid(object);
  return found === null || typeof found === "string" ? found : sceneSolid(object, found);
}

const PART_ID = /^(.+)\.(edge|face)\.\d+$/;

interface Picked {
  readonly owned: OwnedSolid;
  readonly edges: readonly number[];
}

function pickTarget(model: Model, target: unknown): Picked | { readonly refused: BlendRefusalCode } {
  const record = typeof target === "string" ? { id: target, kind: undefined } : (target as { id?: unknown; kind?: unknown } | null);
  const id = record?.id;
  if (typeof id !== "string" || (record?.kind !== undefined && record.kind !== "edge" && record.kind !== "face")) return { refused: "pick-solid-edges" };
  const part = PART_ID.exec(id);
  let owned = catalogue(model).byEntity.get(id);
  if (!owned && part) {
    const found = ownedSolid(model, part[1]!);
    if (found === "round") return { refused: part[2] === "edge" ? "edge-curved" : "face-curved" };
    if (found === "curve") return { refused: "pick-solid-edges" };
    owned = found ?? undefined;
  }
  if (!owned) return { refused: has(model.edges, id) || has(model.faces, id) ? "pick-solid-edges" : "edge-gone" };
  const edge = owned.edges.get(id);
  if (edge !== undefined) return { owned, edges: [edge] };
  const face = owned.faces.get(id);
  if (face === undefined) return { refused: "edge-gone" };
  return owned.solid.faces[face]!.loops.length > 1 ? { refused: "pick-solid-edges" } : { owned, edges: pickedFaceEdges(owned.solid, face) };
}

export interface BlendPick {
  readonly object: string | null;
  readonly ids: readonly string[];
  readonly refused?: BlendRefusalCode;
  readonly analysis?: BlendAnalysis;
}

const analyses = ephemeralWeakMap<PlanarSolid, Map<string, ReturnType<typeof analyseBlend>>>("s.plugins.cad.editor.edge-blend-analyses");

/** 🔎️ Resolves a selection to edges of one solid and analyses them; `null` when it is no list or empty. */
export function pickBlend(model: Model, selection: unknown, shape: BlendShape): BlendPick | null {
  if (!Array.isArray(selection) || selection.length === 0) return null;
  const ids = selection.map((target) => String(typeof target === "string" ? target : (target as { id?: unknown } | null)?.id));
  const rows = selection.map((target) => pickTarget(model, target));
  const found = rows.flatMap((row) => ("owned" in row ? [row] : []));
  const object = found.length > 0 && found.every((row) => row.owned.object === found[0]!.owned.object) ? found[0]!.owned.object : null;
  const failed = rows.find((row) => "refused" in row) as { readonly refused: BlendRefusalCode } | undefined;
  if (failed) return { object, ids, refused: failed.refused };
  if (found.some((row) => row.owned !== found[0]!.owned)) return { object, ids, refused: "edges-one-solid" };
  const { solid } = found[0]!.owned;
  const edges = found.flatMap((row) => row.edges);
  let cache = analyses.get(solid);
  if (!cache) analyses.set(solid, (cache = new Map()));
  const key = `${shape} ${edges.join(" ")}`;
  let analysis = cache.get(key);
  if (!analysis) cache.set(key, (analysis = analyseBlend(solid, edges, shape)));
  return "refused" in analysis ? { object, ids, refused: analysis.refused } : { object, ids, analysis };
}

/** 🎨️ The value `scene.edgeBlend` assigns. */
export function edgeBlendValue(model: Model, selection: unknown, shape: BlendShape): Readonly<Record<string, unknown>> | null {
  const pick = pickBlend(model, selection, shape);
  if (!pick) return null;
  const { object, ids: edges, analysis } = pick;
  if (!analysis) return { object, edges, refused: pick.refused!, reason: { ...BLEND_REFUSALS[pick.refused!] } };
  const { lines: _lines, ...measures } = analysis;
  return { object, edges, ...measures };
}

/** ✏️ The lines of a `blend-outline`, or `null` without a valid blend of this size. */
export function edgeBlendLines(model: Model, selection: unknown, shape: BlendShape, size: number | null): readonly (readonly Vec3[])[] | null {
  if (size === null || !(size > 0)) return null;
  const analysis = pickBlend(model, selection, shape)?.analysis;
  return analysis && size <= analysis.largest ? blendOutline(analysis, size) : null;
}

/** 🏷️ The object a picked vertex, edge or face belongs to, with the measures a scene prism gives its own ids. */
export function pickRecord(model: Model, id: string): Partial<Owner> & { readonly length?: number; readonly start?: Vec3; readonly end?: Vec3; readonly direction?: Vec3 } {
  const owner = catalogue(model).owners.get(id);
  if (owner) return owner;
  if (!PART_ID.test(id)) return {};
  const picked = pickTarget(model, id);
  if (!("owned" in picked)) return {};
  const { object, solid } = picked.owned;
  const owned = { owner: object, ownerKind: "solid" as const };
  const edge = picked.owned.edges.get(id);
  if (edge === undefined) return owned;
  const [start, end] = solidEdges(solid)[edge]!.map((point) => solid.points[point]!) as [Vec3, Vec3];
  const along = sub(end, start);
  const length = Math.hypot(...along);
  return { ...owned, length, start, end, direction: [along[0] / length, along[1] / length, along[2] / length] };
}

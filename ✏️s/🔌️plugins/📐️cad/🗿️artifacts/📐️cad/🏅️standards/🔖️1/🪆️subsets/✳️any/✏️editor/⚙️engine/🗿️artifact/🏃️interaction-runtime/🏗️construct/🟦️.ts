/** 🏗️ The `construct.parts` and `construct.hosted` commits: preview boxes become model geometry and objects in one undoable change. */
import type { Vec3 } from "@semio-tech/framework/3d";
import { type Opening, finiteOrNull, openingsOverlap } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import type { ObjectRef, SolidRef, SpatialObjectRecord, TypologyRef } from "@semio-tech/s-spatial-kernel-ts/geometry";
import type { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { ModelDiff, SpatialPreviewKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { type BoxPart, boxPartCorners, parseBoxParts, roundPartAxis } from "../../../🎬️actions/🖼️display-model/🟦️.ts";
import { type HostFrame, hostFrame, objectSolids, openingsInFrame, recordedOpenings, solidVertices } from "../../../🎬️actions/🎰️interaction-state/🧲️scene-index/🟦️.ts";
import type { ObjectChange } from "../../📨️interaction-model/🟦️.ts";
import { CommitRefusal } from "../🎚️commit-params/🟦️.ts";

export const CONSTRUCT_ACTIONS = ["construct.parts", "construct.hosted"] as const;
export type ConstructAction = (typeof CONSTRUCT_ACTIONS)[number];

export interface ConstructResult {
  readonly diff: ModelDiff;
  readonly objects: readonly ObjectChange[];
}

interface Range {
  readonly lo: Vec3;
  readonly hi: Vec3;
}

const EPSILON = 1e-9;

export function isConstructAction(action: string): action is ConstructAction {
  return (CONSTRUCT_ACTIONS as readonly string[]).includes(action);
}

function freeSolidId(model: Model, taken: Set<string>): SolidRef {
  for (let i = 1; ; i++) {
    const id = `part-${i}`;
    if (!Object.prototype.hasOwnProperty.call(model.solids, id) && !taken.has(id)) {
      taken.add(id);
      return id as SolidRef;
    }
  }
}

function mergeDiffs(diffs: readonly ModelDiff[]): ModelDiff {
  const out: Record<string, { added: unknown[]; removed: unknown[] }> = {};
  for (const diff of diffs) {
    for (const [section, change] of Object.entries(diff) as [string, { added?: readonly unknown[]; removed?: readonly unknown[] }][]) {
      const into = (out[section] ??= { added: [], removed: [] });
      into.added.push(...(change.added ?? []));
      into.removed.push(...(change.removed ?? []));
    }
  }
  return out as ModelDiff;
}

/** ⭕️ A round part as the exact cylinder solid it is, without faceted topology. */
function cylinderDiff(part: BoxPart, solid: SolidRef): ModelDiff {
  const { base, radius, height } = roundPartAxis(part);
  return { solids: { added: [{ id: solid, shellIds: [], solid: { kind: "cylinder", base, axis: [0, 0, 1], radius, height } }] } } as ModelDiff;
}

function boxDiff(preview: SpatialPreviewKernel, part: BoxPart, solid: SolidRef): ModelDiff {
  const [x, y, z] = part.origin;
  const width = Math.max(part.extent[0], part.extent[0] + (part.mitre ? part.mitre[1] - part.mitre[0] : 0));
  const diff = preview.boxModelDiff({ cornerA: [x, y, z], cornerB: [x + width, y + part.extent[1], z], height: part.extent[2], yaw: part.yaw }, solid);
  if (!part.rise && !part.mitre) return diff;
  const [cos, sin] = [Math.cos(part.yaw), Math.sin(part.yaw)];
  const corners = boxPartCorners(part);
  const vertices = (diff.vertices?.added ?? []).map((vertex) => {
    const [dx, dy] = [vertex.position[0] - x, vertex.position[1] - y];
    const far = -dx * sin + dy * cos > part.extent[1] / 2;
    const end = dx * cos + dy * sin > width / 2;
    const top = vertex.position[2] - z > part.extent[2] / 2;
    return { ...vertex, position: corners[(top ? 4 : 0) + (far ? (end ? 2 : 3) : end ? 1 : 0)]! };
  });
  const solids = (diff.solids?.added ?? []).map(({ solid: _primitive, ...record }) => record);
  return { ...diff, vertices: { added: vertices }, solids: { added: solids } };
}

/** 🧱️ The host frame of a mitred part: its local bounding length along the centre line, as the Rust scene index derives it, since its corners alone do not give the thickness. */
function mitredFrame(part: BoxPart): Record<string, unknown> {
  const [start, end] = part.mitre!;
  const [cos, sin] = [Math.cos(part.yaw), Math.sin(part.yaw)];
  const [width, depth, height] = part.extent;
  const at = (u: number): Vec3 => [part.origin[0] + u * cos - (depth / 2) * sin, part.origin[1] + u * sin + (depth / 2) * cos, part.origin[2]];
  return { start: at(Math.min(0, start)), end: at(width + Math.max(0, end)), thickness: depth, height, base: part.origin[2], yaw: part.yaw };
}

function partsOperand(raw: unknown, height?: unknown): readonly BoxPart[] {
  const common = height === undefined || height === null ? undefined : finiteOrNull(height);
  const parts = common === null ? null : parseBoxParts(raw, common);
  if (!parts) throw new CommitRefusal("The parts to build are incomplete or have no size.", "Die zu bauenden Teile sind unvollständig oder haben keine Grösse.");
  return parts;
}

function attributesOperand(raw: unknown): Readonly<Record<string, unknown>> {
  return raw && typeof raw === "object" && !Array.isArray(raw) ? (raw as Record<string, unknown>) : {};
}

/** 📭️ The boxes of an operand of a hosted commit, where nothing or an empty list means none. */
function optionalPartsOperand(raw: unknown): readonly BoxPart[] {
  return raw === null || raw === undefined || (Array.isArray(raw) && raw.length === 0) ? [] : partsOperand(raw);
}

function createParts(model: Model, preview: SpatialPreviewKernel, parts: readonly BoxPart[], typology: unknown, attributes: Readonly<Record<string, unknown>>, taken: Set<string>): ConstructResult {
  const diffs: ModelDiff[] = [];
  const objects: ObjectChange[] = [];
  for (const part of parts) {
    const kind = part.typology ?? (typeof typology === "string" && typology.length > 0 ? typology : null);
    if (!kind) throw new CommitRefusal("A part has no typology.", "Ein Teil hat keine Typologie.");
    const solid = freeSolidId(model, taken);
    diffs.push(part.shape === "cylinder" ? cylinderDiff(part, solid) : boxDiff(preview, part, solid));
    const id = `${kind}-${solid}`;
    const own = { ...(part.label === undefined ? {} : { label: part.label }), ...(part.mitre ? { hostFrame: mitredFrame(part) } : {}) };
    objects.push({ id, before: null, after: { id: id as ObjectRef, typology: kind as TypologyRef, primitives: { solid }, attributes: { ...attributes, ...own } } });
  }
  return { diff: mergeDiffs(diffs), objects };
}

function localRange(frame: HostFrame, points: readonly Vec3[]): Range {
  const [cos, sin] = [Math.cos(frame.yaw), Math.sin(frame.yaw)];
  const local = points.map((p): Vec3 => {
    const [dx, dy] = [p[0] - frame.start[0], p[1] - frame.start[1]];
    return [dx * cos + dy * sin, dy * cos - dx * sin, p[2]];
  });
  const extreme = (pick: (...values: number[]) => number): Vec3 => [0, 1, 2].map((axis) => pick(...local.map((p) => p[axis]!))) as unknown as Vec3;
  return { lo: extreme(Math.min), hi: extreme(Math.max) };
}

/** ✂️ The pieces of `box` outside `cut`: at most six boxes, split along the axis, then across, then in height. */
export function subtractRange(box: Range, cut: Range): readonly Range[] {
  if ([0, 1, 2].some((a) => cut.hi[a]! <= box.lo[a]! + EPSILON || cut.lo[a]! >= box.hi[a]! - EPSILON)) return [box];
  const pieces: Range[] = [];
  const lo = [...box.lo] as [number, number, number];
  const hi = [...box.hi] as [number, number, number];
  for (const axis of [0, 1, 2]) {
    if (cut.lo[axis]! > lo[axis]! + EPSILON) {
      const end = [...hi] as [number, number, number];
      end[axis] = cut.lo[axis]!;
      pieces.push({ lo: [...lo], hi: end });
      lo[axis] = cut.lo[axis]!;
    }
    if (cut.hi[axis]! < hi[axis]! - EPSILON) {
      const start = [...lo] as [number, number, number];
      start[axis] = cut.hi[axis]!;
      pieces.push({ lo: start, hi: [...hi] });
      hi[axis] = cut.hi[axis]!;
    }
  }
  return pieces;
}

/** 📐️ The ends of a solid's footprint in the host frame, each as its length coordinate on the near and the far side. */
function footprintEnds(solid: Range, points: readonly Vec3[]): { readonly left: readonly [number, number]; readonly right: readonly [number, number] } {
  const side = (across: number) => points.filter((p) => Math.abs(p[1] - across) <= 1e-6).map((p) => p[0]);
  const [near, far] = [side(solid.lo[1]), side(solid.hi[1])];
  return { left: [Math.min(...near), Math.min(...far)], right: [Math.max(...near), Math.max(...far)] };
}

/** ⛰️ The length ranges of a solid's slanted ends, which no opening may reach into. */
function mitredEnds(solid: Range, points: readonly Vec3[]): readonly (readonly [number, number])[] {
  const ends = footprintEnds(solid, points);
  return [ends.left, ends.right].map(([near, far]) => [Math.min(near, far), Math.max(near, far)] as const).filter(([low, high]) => high - low > 1e-6);
}

/** ✂️ Trims a cut piece to the slanted ends of the solid it came from; a piece that keeps length on one side only is a wedge. */
function trimToFootprint(piece: Range, solid: Range, points: readonly Vec3[]): { readonly u: number; readonly v: number; readonly z: number; readonly extent: Vec3; readonly mitre: readonly [number, number] } | null {
  const ends = footprintEnds(solid, points);
  const clamp = (line: readonly [number, number], bound: number, keep: (a: number, b: number) => number): [number, number] => {
    const at = (across: number) => line[0] + ((line[1] - line[0]) * (across - solid.lo[1])) / (solid.hi[1] - solid.lo[1]);
    return [keep(at(piece.lo[1]), bound), keep(at(piece.hi[1]), bound)];
  };
  const [left, right] = [clamp(ends.left, piece.lo[0], Math.max), clamp(ends.right, piece.hi[0], Math.min)];
  const [near, far] = [right[0] - left[0], right[1] - left[1]];
  if (Math.min(near, far) < -EPSILON || Math.max(near, far) <= EPSILON) return null;
  const slant = (value: number) => (Math.abs(value) <= EPSILON ? 0 : value);
  return { u: left[0], v: piece.lo[1], z: piece.lo[2], extent: [near, piece.hi[1] - piece.lo[1], piece.hi[2] - piece.lo[2]], mitre: [slant(left[1] - left[0]), slant(right[1] - right[0])] };
}

function removalDiff(model: Model, solidId: string): ModelDiff {
  const table = <T>(rows: unknown) => rows as Record<string, T>;
  const shells = table<{ shellIds: readonly string[] }>(model.solids)[solidId]?.shellIds ?? [];
  const faces = shells.flatMap((id) => table<{ faceIds: readonly string[] }>(model.shells)[id]?.faceIds ?? []);
  const wires = faces.flatMap((id) => table<{ wireIds: readonly string[] }>(model.faces)[id]?.wireIds ?? []);
  const edges = wires.flatMap((id) => table<{ edgeIds: readonly string[] }>(model.wires)[id]?.edgeIds ?? []);
  const removed = <T>(ids: readonly string[]) => ({ removed: [...new Set(ids)] as T[] });
  return {
    solids: removed([solidId]),
    shells: removed(shells),
    faces: removed(faces),
    wires: removed(wires),
    edges: removed(edges),
    vertices: removed([...solidVertices(model, solidId).keys()]),
  } as ModelDiff;
}

function cutHost(model: Model, preview: SpatialPreviewKernel, hostId: unknown, openings: readonly BoxPart[], taken: Set<string>): ConstructResult & { readonly host: SpatialObjectRecord } {
  const host = typeof hostId === "string" ? model.objects[hostId] : undefined;
  const frame = host ? hostFrame(model, host) : null;
  if (!host || (openings.length > 0 && !frame)) throw new CommitRefusal("The host element is missing or cannot be cut.", "Das Trägerelement fehlt oder kann nicht ausgeschnitten werden.");
  if (!frame || openings.length === 0) return { diff: mergeDiffs([]), objects: [], host };
  const solids = objectSolids(model, host);
  const length = Math.hypot(frame.end[0] - frame.start[0], frame.end[1] - frame.start[1]);
  const existing = recordedOpenings(host);
  const holes = [...openingsInFrame(existing, frame)];
  const added: Opening[] = [];
  const [cos, sin] = [Math.cos(frame.yaw), Math.sin(frame.yaw)];
  const originals = solids.map((id) => {
    const points = [...solidVertices(model, id).values()];
    const local = points.map((p): Vec3 => [(p[0] - frame.start[0]) * cos + (p[1] - frame.start[1]) * sin, (p[1] - frame.start[1]) * cos - (p[0] - frame.start[0]) * sin, p[2]]);
    return { range: localRange(frame, points), local };
  });
  let pieces = originals.map((owner) => ({ range: owner.range, owner }));
  for (const opening of openings) {
    if (opening.shape === "cylinder") throw new CommitRefusal("A round opening cannot be cut.", "Eine runde Öffnung kann nicht ausgeschnitten werden.");
    const turn = (opening.yaw - frame.yaw) / (Math.PI / 2);
    if (Math.abs(turn - Math.round(turn)) > 1e-6) throw new CommitRefusal("The opening is not aligned with its host.", "Die Öffnung ist nicht am Trägerelement ausgerichtet.");
    const cut = localRange(frame, boxPartCorners(opening));
    const hole = { from: cut.lo[0], to: cut.hi[0], sill: cut.lo[2] - frame.base, head: cut.hi[2] - frame.base };
    if (holes.some((other) => openingsOverlap(other, hole))) throw new CommitRefusal(`the opening overlaps an existing opening of ${host.id}`, `die Öffnung überschneidet eine vorhandene Öffnung in ${host.id}`);
    holes.push(hole);
    if (originals.some((row) => mitredEnds(row.range, row.local).some(([low, high]) => cut.lo[0] < high - 1e-6 && cut.hi[0] > low + 1e-6))) throw new CommitRefusal("The opening reaches into a mitred end of its host.", "Die Öffnung reicht in ein Gehrungsende des Trägerelements.");
    const share = (value: number, whole: number) => Math.min(1, Math.max(0, value / whole));
    added.push({ from: share(hole.from, length), to: share(hole.to, length), sill: share(hole.sill, frame.height), head: share(hole.head, frame.height) });
    const next = pieces.flatMap(({ range, owner }) => subtractRange(range, cut).map((rest) => ({ range: rest, owner })));
    if (next.length === pieces.length && next.every((piece, i) => piece.range === pieces[i]!.range)) throw new CommitRefusal("The opening lies outside its host.", "Die Öffnung liegt ausserhalb des Trägerelements.");
    pieces = next;
  }
  const trimmed = pieces.flatMap(({ range, owner }) => trimToFootprint(range, owner.range, owner.local) ?? []);
  if (trimmed.length === 0) throw new CommitRefusal("The openings would remove the whole host.", "Die Öffnungen würden das ganze Trägerelement entfernen.");
  const primitives: Record<string, string> = {};
  const diffs = solids.map((id) => removalDiff(model, id));
  trimmed.forEach((piece, i) => {
    const solid = freeSolidId(model, taken);
    primitives[i === 0 ? "solid" : `solid${i}`] = solid;
    diffs.push(
      boxDiff(
        preview,
        {
          origin: [frame.start[0] + piece.u * cos - piece.v * sin, frame.start[1] + piece.u * sin + piece.v * cos, piece.z],
          extent: piece.extent,
          yaw: frame.yaw,
          ...(piece.mitre[0] === 0 && piece.mitre[1] === 0 ? {} : { mitre: piece.mitre }),
        },
        solid,
      ),
    );
  });
  const cut: SpatialObjectRecord = { ...host, primitives: primitives as SpatialObjectRecord["primitives"], attributes: { ...host.attributes, hostFrame: frame, openings: [...existing, ...added] } };
  return { diff: mergeDiffs(diffs), objects: [{ id: host.id, before: host, after: cut }], host: cut };
}

/** 🏗️ Computes the model change of a construct commit without applying it; `produced` is the typology of hosted parts that name none. */
export function construct(action: ConstructAction, params: Readonly<Record<string, unknown>>, model: Model, preview: SpatialPreviewKernel, produced?: string | null): ConstructResult {
  const taken = new Set<string>();
  if (action === "construct.parts") return createParts(model, preview, partsOperand(params.parts, params.height), params.typology, attributesOperand(params.attributes), taken);
  const openings = optionalPartsOperand(params.openings);
  const parts = optionalPartsOperand(params.parts);
  if (openings.length === 0 && parts.length === 0) throw new CommitRefusal("There is nothing to cut or build.", "Es gibt nichts auszuschneiden oder zu bauen.");
  const cut = cutHost(model, preview, params.hostId, openings, taken);
  const made = createParts(model, preview, parts, params.typology ?? produced, { ...attributesOperand(params.attributes), hostId: cut.host.id }, taken);
  return { diff: mergeDiffs([cut.diff, made.diff]), objects: [...cut.objects, ...made.objects] };
}

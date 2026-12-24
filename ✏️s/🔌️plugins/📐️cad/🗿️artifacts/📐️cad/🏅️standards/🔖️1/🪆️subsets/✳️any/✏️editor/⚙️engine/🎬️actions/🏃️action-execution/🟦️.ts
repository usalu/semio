/** 🏃️ CAD editor actions: the box and transform helpers, the model-definition capability table, the declarative runtime, the action registry and the selection-apply runner. */
import type { Vec3 } from "@semio-tech/framework/3d";
import { AnchorAttachment, AnchorRecord, AnchorRef, EdgeRef, FaceRef, SolidRef, VertexRecord, VertexRef, WireRef } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { assertActionAvailableInModelDefinition } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-ownership";
import { Expr, ExprEnv, evalExpr, vec3OrNull } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import { InteractionEvent, SelectionTarget } from "@semio-tech/s-spatial-kernel-ts/geometry/selection";
import { admitCommitParams, hasCommitParams, refuseUnsupported, transformPoint } from "../../🗿️artifact/🏃️interaction-runtime/🎚️commit-params/🟦️.ts";
import { capabilityActionSpecJson, ensureTypologyObjectFromCreateDiff } from "../../🧬️typology/🟦️.ts";
import { EMPTY_MODEL_DIFF, ModelDiff, SpatialKernel, SpatialPreviewKernel, isEmptyModelDiff } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { dataLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { type ActionContextPatch, type ActionDef, type ActionRegistry, type ActionResult, type ActionSpec, shippedActionCatalog } from "../🧬️action-contract/🟦️.ts";
import { collectTargetVertices, executeSelectionApply, faceAnnotationCentroid, type InteractionEventModifiers, type InteractionPointSnap, interactionPointSnapFromEvent, parseSelectionTargetsFromUnknown, type SelectionApplyParams, selectionApplyParamsFromRecord, selectionCommandActionResult, selectionTargetsCenter, selectionTargetsFromActionResult, selectionTargetsPointTransformDiff, selectionTargetsWithMode, vertexPositionsTransformDiff, withResolvedInteractionPointsContext } from "../🧲️selection-targets/🟦️.ts";

// #region 📦️🎬️actions
// #region 🧮️ActionRegistry
function evalExprRecord(record: Record<string, Expr> | undefined, env: ExprEnv): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(record ?? {})) out[k] = evalExpr(v, env);
  return out;
}

function vec3Param(params: Record<string, unknown>, name: string, fallback: Vec3 = [0, 0, 0]): Vec3 {
  const v = params[name];
  return Array.isArray(v) && v.length >= 3 ? [Number(v[0]), Number(v[1]), Number(v[2])] : fallback;
}

function numericParam(params: Record<string, unknown>, name: string, fallback = 0): number {
  const v = params[name];
  return typeof v === "number" && Number.isFinite(v) ? v : fallback;
}

/** 🔳️ The ids of the box sub-mode helpers that derive footprint fields of the box session context. */
export const BOX_FOOTPRINT_ACTION_IDS = [
  "box.snapSquareFootprint",
  "box.rubberSquareFromCenter",
  "box.rubberCornerFromCenter",
  "box.setCubeHeightFromFootprint",
  "box.tripletRubber",
  "box.tripletCommit",
  "box.initPeakAboveOrigin",
  "box.peakFromOriginZ",
  "box.verticalRubberCorner",
  "box.verticalFinalizeFootprint",
  "box.cornerFromLengthWidth",
] as const;

/** 🔳️ The context fields (`origin`/`corner`/`height`, `yaw`, `peak`) one box sub-mode helper derives from the session context and the event; `undefined` while an input is missing. */
export function boxFootprintPatch(action: string, bag: Record<string, unknown>, event: { readonly point?: Vec3; readonly length?: number; readonly width?: number; readonly value?: unknown } | undefined): Record<string, unknown> | undefined {
  const sign = (value: number): number => (value < 0 ? -1 : 1);
  const has = (name: string): boolean => Array.isArray(bag[name]);
  const point = event?.point;
  if (action === "box.setCubeHeightFromFootprint") {
    if (!has("origin") || !has("corner")) return undefined;
    const origin = vec3Param(bag, "origin");
    const corner = vec3Param(bag, "corner");
    const dx = corner[0] - origin[0];
    const dy = corner[1] - origin[1];
    const side = Math.max(Math.abs(dx), Math.abs(dy));
    return { corner: [origin[0] + side * sign(dx), origin[1] + side * sign(dy), corner[2]], height: side };
  }
  if (action === "box.tripletRubber" || action === "box.tripletCommit") {
    if (!point || !has("p0") || !has("p1")) return undefined;
    const p0 = vec3Param(bag, "p0");
    const p1 = vec3Param(bag, "p1");
    const length = Math.hypot(p1[0] - p0[0], p1[1] - p0[1]);
    if (length <= 1e-9) return undefined;
    const x: [number, number] = [(p1[0] - p0[0]) / length, (p1[1] - p0[1]) / length];
    const y: [number, number] = [-x[1], x[0]];
    const width = (point[0] - p0[0]) * y[0] + (point[1] - p0[1]) * y[1];
    const origin: Vec3 = [p0[0] + Math.min(width, 0) * y[0], p0[1] + Math.min(width, 0) * y[1], p0[2]];
    const span = Math.abs(width);
    return { origin, corner: [origin[0] + length, origin[1] + span, origin[2]], yaw: Math.atan2(p1[1] - p0[1], p1[0] - p0[0]) };
  }
  if (action === "box.initPeakAboveOrigin" || action === "box.peakFromOriginZ") {
    if (!has("origin")) return undefined;
    const origin = vec3Param(bag, "origin");
    const z = action === "box.initPeakAboveOrigin" ? origin[2] + 0.25 : point?.[2];
    return z === undefined ? undefined : { peak: [origin[0], origin[1], z] };
  }
  if (action === "box.verticalRubberCorner" || action === "box.verticalFinalizeFootprint") {
    if (!point || !has("origin")) return undefined;
    const origin = vec3Param(bag, "origin");
    const corner: Vec3 = [point[0], point[1], origin[2]];
    if (action === "box.verticalRubberCorner") return { corner };
    const peakZ = has("peak") ? vec3Param(bag, "peak")[2] : origin[2];
    return { corner, origin: [origin[0], origin[1], Math.min(origin[2], peakZ)], height: Math.max(Math.abs(peakZ - origin[2]), 0.01) };
  }
  if (action === "box.cornerFromLengthWidth") {
    if (!has("origin")) return undefined;
    const sides = Array.isArray(event?.value) ? (event.value as number[]) : [event?.length, event?.width];
    const [length, width] = sides;
    if (typeof length !== "number" || typeof width !== "number") return undefined;
    const origin = vec3Param(bag, "origin");
    return { corner: [origin[0] + length, origin[1] + width, origin[2]] };
  }
  const anchorName = action === "box.snapSquareFootprint" ? "origin" : "rectCenter";
  if (!point || !has(anchorName)) return undefined;
  const anchor = vec3Param(bag, anchorName);
  const dx = point[0] - anchor[0];
  const dy = point[1] - anchor[1];
  const square = Math.max(Math.abs(dx), Math.abs(dy));
  if (action === "box.snapSquareFootprint") return { origin: anchor, corner: [anchor[0] + square * sign(dx), anchor[1] + square * sign(dy), anchor[2]] };
  const [hx, hy] = action === "box.rubberSquareFromCenter" ? [square, square] : [Math.abs(dx), Math.abs(dy)];
  return { origin: [anchor[0] - hx, anchor[1] - hy, anchor[2]], corner: [anchor[0] + hx, anchor[1] + hy, anchor[2]] };
}

async function runCreateBox(params: Record<string, unknown>, ctx: { readonly kernel: SpatialKernel; readonly preview: SpatialPreviewKernel }): Promise<ActionResult> {
  const cornerA = vec3Param(params, "cornerA", vec3Param(params, "p0"));
  const cornerB = vec3Param(params, "cornerB", vec3Param(params, "p1", [1, 1, 0]));
  const p2 = vec3Param(params, "p2", cornerB);
  const height = numericParam(params, "height", Math.max(Math.abs(cornerB[0] - cornerA[0]), Math.abs(cornerB[1] - cornerA[1]), Math.abs(p2[2] - cornerA[2]), 1));
  const yaw = numericParam(params, "yaw", 0);
  const box = yaw === 0 ? { cornerA, cornerB, height } : { cornerA, cornerB, height, yaw };
  if (ctx.kernel.createBoxFromCornersDiff) {
    const result = await ctx.kernel.createBoxFromCornersDiff(box);
    return { diff: result.diff, data: { solid: result.solid } };
  }
  const solid = await ctx.kernel.createBoxFromCorners(box);
  return { diff: ctx.preview.boxModelDiff(box, solid), data: { solid } };
}

const COMMIT_TARGET_TABLES = [["solid", "solids"], ["shell", "shells"], ["face", "faces"], ["wire", "wires"], ["edge", "edges"], ["vertex", "vertices"], ["anchor", "anchors"]] as const;

/** 🎯️ The targets a transform commits: picks as they are, and plain ids by the table of the model that holds them. */
function commitTargets(raw: unknown, model: Model) {
  return parseSelectionTargetsFromUnknown(Array.isArray(raw) ? raw.map((target) => (typeof target === "string" ? { kind: COMMIT_TARGET_TABLES.find(([, table]) => Object.prototype.hasOwnProperty.call(model[table], target))?.[0], id: target } : target)) : raw);
}

function transformDiff(params: Record<string, unknown>, ctx: { readonly model: Model; readonly preview: SpatialPreviewKernel }, copy: boolean): ModelDiff {
  const targets = commitTargets(params.targets ?? params.selection ?? params.seedTargets, ctx.model);
  const from = vec3Param(params, "from", selectionTargetsCenter(ctx.model, targets, ctx.preview) ?? [0, 0, 0]);
  const rawTo = vec3Param(params, "to", vec3Param(params, "cursor", from));
  const to = ctx.preview.constrainMovePoint(from, rawTo, String(params.moveMode ?? params.mode ?? "free"), vec3Param(params, "cplaneNormal", [0, 0, 1]));
  const delta = ctx.preview.vec3Sub(to, from);
  if (copy) {
    const offsets = (Array.isArray(params.offsets) ? params.offsets : [delta]) as readonly Vec3[];
    const ids = collectTargetVertices(ctx.model, targets);
    const added: VertexRecord[] = [];
    for (const id of ids) {
      const v = ctx.model.vertices[id];
      if (!v) continue;
      for (const offset of offsets) added.push({ id: `${id}-copy-${Math.random().toString(36).slice(2, 8)}` as VertexRef, position: ctx.preview.vec3Add(v.position, offset) });
    }
    return added.length ? { vertices: { added } } : EMPTY_MODEL_DIFF;
  }
  return selectionTargetsPointTransformDiff(ctx.model, targets, (point) => ctx.preview.vec3Add(point, delta));
}

function geometricTransform(action: string, params: Record<string, unknown>, ctx: { readonly model: Model }): ActionResult {
  const admitted = admitCommitParams(action, params);
  const targets = commitTargets(params.targets, ctx.model);
  if (admitted.keepOriginal !== true) return { diff: vertexPositionsTransformDiff(ctx.model, targets, (point) => transformPoint(action, admitted, point)) };
  const added: VertexRecord[] = [];
  for (const id of collectTargetVertices(ctx.model, targets)) {
    const vertex = ctx.model.vertices[id];
    if (vertex) added.push({ id: `${id}-copy-${Math.random().toString(36).slice(2, 8)}` as VertexRef, position: transformPoint(action, admitted, vertex.position) });
  }
  return { diff: added.length ? { vertices: { added } } : EMPTY_MODEL_DIFF };
}

function curveAction(action: "curve.controlPoint" | "curve.interpolate", params: Record<string, unknown>, ctx: { readonly preview: SpatialPreviewKernel }): ActionResult {
  const admitted = admitCommitParams(action, params);
  if (admitted.closed === true) refuseUnsupported("closed B-splines", "geschlossene B-Splines");
  const poles = admitted.points as readonly Vec3[];
  const through = action === "curve.interpolate";
  const curve = ctx.preview.nurbsCurveFromPoles(poles, through, through ? undefined : (admitted.degree as number));
  if (!curve || curve.kind !== "nurbs") return { diff: EMPTY_MODEL_DIFF };
  const tag = Math.random().toString(36).slice(2, 10);
  const start: VertexRecord = { id: `curve-${tag}-a` as VertexRef, position: poles[0]! };
  const end: VertexRecord = { id: `curve-${tag}-b` as VertexRef, position: poles.at(-1)! };
  const edge = { id: `curve-${tag}-e` as EdgeRef, vertexIds: [start.id, end.id], curve };
  return { diff: { vertices: { added: [start, end] }, edges: { added: [edge] }, wires: { added: [{ id: `curve-${tag}-w` as WireRef, edgeIds: [edge.id] }] } } };
}

type WireRecord = { readonly id: string; readonly edges?: readonly string[] };

function sectionWires(records: readonly WireRecord[], model: Model): { readonly model: Model; readonly ids: readonly string[]; readonly added: readonly { id: WireRef; edgeIds: EdgeRef[] }[] } {
  const added: { id: WireRef; edgeIds: EdgeRef[] }[] = [];
  const ids = records.map((record) => {
    const known = model.wires[record.id as WireRef];
    const edgeIds = [...(record.edges ?? known?.edgeIds ?? [record.id])] as EdgeRef[];
    if (edgeIds.some((id) => model.edges[id]?.curve)) refuseUnsupported("surfaces through curved edges", "Flächen durch gekrümmte Kanten");
    if (known && known.edgeIds.length === edgeIds.length) return record.id;
    const wire = { id: `section-wire-${record.id}` as WireRef, edgeIds };
    added.push(wire);
    return wire.id;
  });
  const extended = added.length ? Object.assign(new Model(), model, { wires: { ...model.wires, ...Object.fromEntries(added.map((wire) => [wire.id, wire])) } }) : model;
  return { model: extended, ids, added };
}

async function sectionSurface(commandId: "surface.loft" | "surface.sweep1", records: readonly WireRecord[], ctx: { readonly kernel: SpatialKernel; readonly model: Model }): Promise<ActionResult> {
  if (!ctx.kernel.executeCommandDiff) return { diff: EMPTY_MODEL_DIFF };
  const { model, ids, added } = sectionWires(records, ctx.model);
  const curves = ids.map((id) => ({ kind: "wire", id }));
  const { diff } = await ctx.kernel.executeCommandDiff(commandId, commandId === "surface.loft" ? { curves, model } : { targets: { rail: curves[0] }, sections: curves.slice(1), model });
  return { diff: added.length && diff && !isEmptyModelDiff(diff) ? { ...diff, wires: { added: [...added] } } : (diff ?? EMPTY_MODEL_DIFF) };
}

async function loftAction(params: Record<string, unknown>, ctx: { readonly kernel: SpatialKernel; readonly model: Model }): Promise<ActionResult> {
  const admitted = admitCommitParams("surface.loft", params);
  if (admitted.closed === true) refuseUnsupported("closed lofts", "geschlossene Lofts");
  if (admitted.ruled === true) refuseUnsupported("ruled lofts", "geradflächige Lofts");
  return sectionSurface("surface.loft", params.sections as readonly WireRecord[], ctx);
}

async function sweepAction(params: Record<string, unknown>, ctx: { readonly kernel: SpatialKernel; readonly model: Model }): Promise<ActionResult> {
  admitCommitParams("surface.sweep1", params);
  const sections = params.sections as readonly WireRecord[];
  if (sections.length > 1) refuseUnsupported("sweeps through several sections", "Sweeps durch mehrere Profile");
  return sectionSurface("surface.sweep1", [params.rail as WireRecord, ...sections], ctx);
}

function anchorAction(params: Record<string, unknown>, ctx: { readonly model: Model; readonly preview: SpatialPreviewKernel }): ActionResult {
  const hostKind = String(params.hostKind ?? "vertex") as AnchorAttachment["kind"];
  const hostId = String(params.hostId ?? "");
  const hitPoint = vec3Param(params, "hitPoint");
  const placement = ctx.preview.anchorPlacementFromEntity(ctx.model, hostKind, hostId, hitPoint);
  if (!placement) return { diff: EMPTY_MODEL_DIFF };
  const anchor: AnchorRecord = { id: `anchor-${Math.random().toString(36).slice(2, 10)}` as AnchorRef, ...placement };
  return { diff: { anchors: { added: [anchor] } }, data: anchor };
}

/** 🙅️ The shipped commits this kernel cannot build, each with what it refuses in English and German. */
export const UNBUILT_ACTIONS: Readonly<Record<string, readonly [string, string]>> = {
  "annotation.aligned": ["aligned dimensions", "ausgerichtete Bemaßungen"],
  "annotation.angular": ["angle dimensions", "Winkelbemaßungen"],
  "annotation.linear": ["linear dimensions", "lineare Bemaßungen"],
  "annotation.note": ["notes", "Notizen"],
  "annotation.radial": ["radius dimensions", "Radiusbemaßungen"],
  "array.grid": ["grid arrays", "Rasteranordnungen"],
  "array.polar": ["polar arrays", "polare Anordnungen"],
  "curve.ellipse": ["ellipses", "Ellipsen"],
  "curve.helix": ["helices", "Schraubenlinien"],
  "curve.offset": ["offset curves", "versetzte Kurven"],
  "curve.ring": ["closed curve rings", "geschlossene Linienzüge"],
  "curve.slot": ["slots", "Langlöcher"],
  "measure.angle": ["angle measurements", "Winkelmessungen"],
  "plane.fromFace": ["planes from a face", "Ebenen aus einer Fläche"],
  "plane.threePoints": ["planes from three points", "Ebenen aus drei Punkten"],
  "solid.cone": ["cones", "Kegel"],
  "solid.draft": ["drafts", "Entformungsschrägen"],
  "solid.offset": ["offset solids", "versetzte Körper"],
  "solid.pipe": ["pipes", "Rohre"],
  "solid.prism": ["prisms", "Prismen"],
  "solid.pyramid": ["pyramids", "Pyramiden"],
  "solid.revolve": ["solids of revolution", "Rotationskörper"],
  "solid.shell": ["shells", "ausgehöhlte Körper"],
  "solid.torus": ["tori", "Tori"],
  "solid.tube": ["tubes", "Hohlzylinder"],
  "surface.network": ["network surfaces", "Netzflächen"],
  "surface.planar": ["planar surfaces", "ebene Flächen"],
  "surface.sweep2": ["sweeps along two rails", "Sweeps entlang zweier Führungen"],
  "surface.trim": ["trimmed surfaces", "getrimmte Flächen"],
};

function modelDefinitionActionCapabilityDefs(): readonly ActionDef[] {
  return [
    { id: "primitive.createBoxFromCorners", run: runCreateBox },
    { id: "primitive.createBoxFrom3Points", run: runCreateBox },
    { id: "box.aabbFromDiagonalCorners", run: runCreateBox },
    { id: "entity.createAnchor", run: anchorAction },
    {
      id: "command.addPoint",
      run: (params) => {
        const ctx = (params.__context as Record<string, unknown>) ?? {};
        const field = String(params.field ?? "points");
        const key = params.key != null ? String(params.key) : null;
        const point = vec3Param(params, "point");
        const snap = interactionPointSnapFromEvent(params.__event as InteractionEvent | undefined);
        const cur = ctx[field];
        if (key) {
          const base = cur && typeof cur === "object" && !Array.isArray(cur) ? { ...(cur as Record<string, unknown>) } : {};
          base[key] = point;
          const patch: Record<string, unknown> = { [field]: base };
          if (field === "points" && (key === "from" || key === "to" || key === "center" || key === "start" || key === "end")) patch[key] = point;
          return { diff: EMPTY_MODEL_DIFF, patch: { set: patch } };
        }
        const arr = Array.isArray(cur) ? [...(cur as Vec3[])] : [];
        arr.push(point);
        const patch: Record<string, unknown> = { [field]: arr };
        if (field === "points") {
          const snaps = Array.isArray(ctx.pointSnaps) ? [...(ctx.pointSnaps as (InteractionPointSnap | null)[])] : [];
          snaps.push(snap);
          patch.pointSnaps = snaps;
        }
        return { diff: EMPTY_MODEL_DIFF, patch: { set: patch } };
      },
    },
    {
      id: "command.assignExtrusionDistance",
      run: (params) => {
        const bag = (params.__context as Record<string, unknown>) ?? {};
        const origin = vec3Param(bag, "origin", [0, 0, 0]);
        const direction = vec3Param(bag, "direction", [0, 0, 1]);
        const point = vec3OrNull((bag.points as Record<string, unknown> | undefined)?.distancePoint);
        if (!point) return { diff: EMPTY_MODEL_DIFF };
        const length = Math.hypot(direction[0], direction[1], direction[2]) || 1;
        const distance = [0, 1, 2].reduce((sum, axis) => sum + ((point[axis]! - origin[axis]!) * direction[axis]!) / length, 0);
        return { diff: EMPTY_MODEL_DIFF, patch: { set: { distance } }, data: distance };
      },
    },
    {
      id: "command.assignDirectionFromPoint",
      run: (params) => {
        const bag = (params.__context as Record<string, unknown>) ?? {};
        const event = params.__event as InteractionEvent | undefined;
        const origin = vec3Param(bag, "origin", vec3Param(bag, "prevPoint", [0, 0, 0]));
        const point = vec3Param(params, "point", (event as { readonly point?: Vec3 } | undefined)?.point ?? origin);
        const delta = [point[0] - origin[0], point[1] - origin[1], point[2] - origin[2]] as Vec3;
        const len = Math.hypot(delta[0], delta[1], delta[2]);
        const direction: Vec3 = len > 1e-9 ? [delta[0] / len, delta[1] / len, delta[2] / len] : [0, 0, 1];
        return { diff: EMPTY_MODEL_DIFF, patch: { set: { direction } }, data: direction };
      },
    },
    {
      id: "command.addSelection",
      run: (params) => {
        const field = String(params.field ?? "targets");
        const ctx = (params.__context as Record<string, unknown>) ?? {};
        const event = params.__event as InteractionEvent | undefined;
        const incoming = parseSelectionTargetsFromUnknown(params.targets ?? []);
        const modifiers = (event?.modifiers ?? params.modifiers ?? {}) as InteractionEventModifiers;
        const current = parseSelectionTargetsFromUnknown(ctx[field] ?? params.current ?? []);
        const merged = selectionTargetsWithMode(current, incoming, modifiers);
        return { diff: EMPTY_MODEL_DIFF, patch: { set: { [field]: merged } }, data: { targets: merged } };
      },
    },
    {
      id: "command.undoPick",
      run: (params) => {
        const ctx = (params.__context as Record<string, unknown>) ?? {};
        const field = String(params.field ?? "points");
        const cur = ctx[field];
        const clearKeys = Array.isArray(params.clearKeys) ? (params.clearKeys as string[]) : [];
        const patch: Record<string, unknown> = {};
        if (cur && typeof cur === "object" && !Array.isArray(cur)) {
          const base = { ...(cur as Record<string, unknown>) };
          for (const key of clearKeys) delete base[key];
          patch[field] = base;
          for (const key of clearKeys) patch[key] = undefined;
        } else if (Array.isArray(cur)) {
          patch[field] = cur.slice(0, -1);
        }
        return { diff: EMPTY_MODEL_DIFF, patch: { set: patch } };
      },
    },
    {
      id: "command.selectionBboxCenter",
      run: (params, ctx) => {
        const field = String(params.field ?? "from");
        const bag = (params.__context as Record<string, unknown>) ?? {};
        const targets = parseSelectionTargetsFromUnknown(params.targets ?? bag.targets ?? []);
        const center = selectionTargetsCenter(ctx.model, targets, ctx.preview);
        if (!center) return { diff: EMPTY_MODEL_DIFF };
        const points = bag.points && typeof bag.points === "object" && !Array.isArray(bag.points) ? { points: { ...(bag.points as Record<string, unknown>), [field]: center } } : {};
        return { diff: EMPTY_MODEL_DIFF, patch: { set: { [field]: center, ...points } }, data: center };
      },
    },
    {
      id: "command.finish",
      run: async (params, ctx) => {
        const commandId = String(params.commandId ?? "");
        const bag: Record<string, unknown> = { ...withResolvedInteractionPointsContext(ctx.model, (params.__context as Record<string, unknown>) ?? {}) };
        const points = bag.points;
        if (points && typeof points === "object" && !Array.isArray(points)) Object.assign(bag, points as Record<string, unknown>);
        for (const k of ["commandId", "resultKind", "__context", "__event", "pointSnaps"]) delete bag[k];
        if (!ctx.kernel.executeCommandDiff) return { diff: EMPTY_MODEL_DIFF, data: params.resultKind ?? null };
        const { diff } = await ctx.kernel.executeCommandDiff(commandId, { ...bag, model: ctx.model });
        return { diff: diff ?? EMPTY_MODEL_DIFF, data: params.resultKind ?? null };
      },
    },
    {
      id: "command.constrainMoveCursor",
      run: (params, ctx) => {
        const bag = (params.__context as Record<string, unknown>) ?? {};
        const points = bag.points && typeof bag.points === "object" && !Array.isArray(bag.points) ? (bag.points as Record<string, unknown>) : {};
        const from = vec3Param(params, "from", vec3Param(bag, "from", vec3Param(points, "from")));
        const to = vec3Param(params, "to", vec3Param(params, "point", from));
        const cursor = ctx.preview.constrainMovePoint(from, to, String(params.moveMode ?? bag.moveMode ?? "free"), vec3Param(params, "cplaneNormal", vec3Param(bag, "cplaneNormal", [0, 0, 1])));
        return { diff: EMPTY_MODEL_DIFF, patch: { set: { cursor } }, data: cursor };
      },
    },
    ...BOX_FOOTPRINT_ACTION_IDS.map(
      (id): ActionDef => ({
        id,
        run: (params) => {
          const bag = (params.__context as Record<string, unknown>) ?? {};
          const set = boxFootprintPatch(id, bag, params.__event as Parameters<typeof boxFootprintPatch>[2]);
          return { diff: EMPTY_MODEL_DIFF, patch: set ? { set } : undefined, data: set ?? null };
        },
      }),
    ),
    { id: "transform.move", run: (params, ctx) => ({ diff: transformDiff(params, ctx, false) }) },
    { id: "transform.copy", run: (params, ctx) => ({ diff: transformDiff(params, ctx, true) }) },
    { id: "transform.rotate", run: (params, ctx) => geometricTransform("transform.rotate", params, ctx) },
    { id: "transform.mirror", run: (params, ctx) => geometricTransform("transform.mirror", params, ctx) },
    { id: "transform.scale1d", run: (params, ctx) => geometricTransform("transform.scale1d", params, ctx) },
    { id: "transform.scale3d", run: (params, ctx) => geometricTransform("transform.scale3d", params, ctx) },
    { id: "curve.controlPoint", run: (params, ctx) => curveAction("curve.controlPoint", params, ctx) },
    { id: "curve.interpolate", run: (params, ctx) => curveAction("curve.interpolate", params, ctx) },
    { id: "surface.loft", run: loftAction },
    { id: "surface.sweep1", run: sweepAction },
    ...Object.entries(UNBUILT_ACTIONS).map(
      ([id, [en, de]]): ActionDef => ({ id, run: (params) => (hasCommitParams(id) && admitCommitParams(id, params), refuseUnsupported(en, de)) }),
    ),
    {
      id: "measure.vertexDistance",
      run: async (params, ctx) => {
        const a = String(params.a ?? params.vertexA ?? params.from) as VertexRef;
        const b = String(params.b ?? params.vertexB ?? params.to) as VertexRef;
        const data = await ctx.kernel.vertexDistance(a, b, ctx.model);
        const edgeId = `measure-${a}-${b}` as EdgeRef;
        const wireId = `measure-wire-${a}-${b}` as WireRef;
        return {
          data,
          diff: {
            edges: { added: [{ id: edgeId, vertexIds: [a, b] }] },
            wires: { added: [{ id: wireId, edgeIds: [edgeId] }] },
          },
        };
      },
    },
    {
      id: "measure.faceArea",
      run: async (params, ctx) => {
        const faceId = String(params.faceId ?? params.face ?? "");
        const data = await ctx.kernel.faceArea(faceId as FaceRef, ctx.model);
        const face = ctx.model.faces[faceId];
        const position = face ? faceAnnotationCentroid(ctx.model, face) : null;
        const diff = position ? { anchors: { added: [{ id: `area-${faceId}` as AnchorRef, position, attachment: { kind: "face", id: faceId as FaceRef, u: 0, v: 0 } }] } } : EMPTY_MODEL_DIFF;
        return { data, diff };
      },
    },
    {
      id: "measure.solidVolume",
      run: async (params, ctx) => {
        await ctx.kernel.syncSolidsFromModel(ctx.model);
        return { data: await ctx.kernel.solidVolume(String(params.solidId ?? params.solid) as SolidRef) };
      },
    },
    {
      id: "feature.extrudeWireToSolid",
      run: async (params, ctx) =>
        params.bothSides === true
          ? refuseUnsupported("extrusions to both sides", "beidseitige Extrusionen")
          : ctx.kernel.extrudeWireDiff
          ? ctx.kernel.extrudeWireDiff({ wireId: String(params.wireId ?? params.wire ?? ""), distance: numericParam(params, "distance", 1), direction: vec3Param(params, "direction", [0, 0, 1]), model: ctx.model })
          : { diff: EMPTY_MODEL_DIFF },
    },
    {
      id: "feature.offsetFaces",
      run: async (params, ctx) =>
        params.bothSides === true
          ? refuseUnsupported("offsets to both sides", "beidseitige Versätze")
          : ctx.kernel.offsetFacesDiff
          ? ctx.kernel.offsetFacesDiff({ faceIds: Array.isArray(params.faceIds) ? params.faceIds.map(String) : [String(params.faceId ?? "")], distance: numericParam(params, "distance", 1), model: ctx.model })
          : { diff: EMPTY_MODEL_DIFF },
    },
  ];
}

export async function executeActionCapability(
  actionId: string,
  params: Record<string, unknown>,
  args: Record<string, unknown>,
  ctx: {
    readonly kernel: SpatialKernel;
    readonly preview: SpatialPreviewKernel;
    readonly model: Model;
    readonly activeModelDefinitionId?: string | null;
  },
): Promise<unknown> {
  const def = modelDefinitionActionCapabilityDefs().find((d) => d.id === actionId);
  if (def?.run) return def.run(params, ctx);
  if (ctx.kernel.executeCommandDiff) {
    const result = await ctx.kernel.executeCommandDiff(actionId, { ...params, model: ctx.model });
    const typology = typeof params.typology === "string" ? params.typology : null;
    if (typology && !isEmptyModelDiff(result.diff)) ensureTypologyObjectFromCreateDiff(ctx.model, typology, result.diff);
    return result;
  }
  throw new Error(`Unknown action capability: ${actionId}`);
}

async function executeKernelFunction(
  functionName: string,
  actionId: string,
  params: Record<string, unknown>,
  callArgs: Record<string, unknown>,
  ctx: {
    readonly kernel: SpatialKernel;
    readonly preview: SpatialPreviewKernel;
    readonly model: Model;
    readonly activeModelDefinitionId?: string | null;
  },
): Promise<unknown> {
  const merged = { ...params, ...callArgs };
  if (functionName === "spatial.selection.apply") {
    return selectionCommandActionResult(executeSelectionApply(selectionApplyParamsFromRecord(merged), ctx));
  }
  if (functionName === "spatial.action.capability") {
    if (ctx.kernel.executeAction) return ctx.kernel.executeAction(actionId, merged, callArgs, ctx);
    return executeActionCapability(actionId, merged, callArgs, ctx);
  }
  throw new Error(`Unknown kernel function: ${functionName}`);
}

export class DeclarativeActionRuntime {
  private readonly spec: ActionSpec;
  constructor(spec: ActionSpec) {this.spec=spec;}

  async run(
    params: Record<string, unknown>,
    ctx: {
      readonly kernel: SpatialKernel;
      readonly preview: SpatialPreviewKernel;
      readonly model: Model;
      readonly activeModelDefinitionId?: string | null;
    },
  ): Promise<ActionResult> {
    const vars: Record<string, unknown> = {};
    const env: ExprEnv = {
      context: ((params.__context ?? {}) as Record<string, unknown>) ?? {},
      event: params.__event as Record<string, unknown> | undefined,
      params,
      vars,
      model: ctx.model,
      activeModelDefinitionId: ctx.activeModelDefinitionId,
      kernel: ctx.kernel,
      actionId: this.spec.id,
      metadata: ctx.model.metadata,
      preview: ctx.preview,
    };
    for (const v of this.spec.variables ?? []) vars[v.name] = await Promise.resolve(evalExpr(v.value, env));
    for (const step of this.spec.steps) {
      if (step.operation === "let") vars[step.name] = await Promise.resolve(evalExpr(step.value, env));
      else if (step.operation === "setContext") Object.assign(env.context, evalExprRecord(step.values, env));
      else if (step.operation === "deleteContext") for (const key of step.keys) delete env.context[key];
      else if (step.operation === "guard") {
        const ok = Boolean(await Promise.resolve(evalExpr(step.condition, env)));
        if (!ok) throw new Error(step.message ?? `Action guard failed: ${this.spec.id}`);
      } else if (step.operation === "kernel.call") {
        const result = await executeKernelFunction(step.function, this.spec.id, params, evalExprRecord(step.args, env), ctx);
        if (step.assignTo) vars[step.assignTo] = result;
      } else if (step.operation === "return") {
        const result = step.result ? await Promise.resolve(evalExpr(step.result, env)) : undefined;
        if (result && typeof result === "object" && !Array.isArray(result)) return result as ActionResult;
        return {
          diff: step.diff ? ((await Promise.resolve(evalExpr(step.diff, env))) as ModelDiff) : undefined,
          data: step.data ? await Promise.resolve(evalExpr(step.data, env)) : undefined,
          patch: step.patch ? ((await Promise.resolve(evalExpr(step.patch, env))) as ActionContextPatch) : undefined,
        };
      }
    }
    return {};
  }
}

/** 🧭️ Registers one action definition; returns a new registry (immutable update). */
export function registerActionDef(registry: ActionRegistry, def: ActionDef): ActionRegistry {
  const next = new Map(registry);
  next.set(def.id, def);
  return next;
}

/** 🧭️ Lists registered action definitions in stable id order. */
export function listActionDefs(registry: ActionRegistry): readonly ActionDef[] {
  return [...registry.values()].sort((a, b) => a.id.localeCompare(b.id));
}

/** 🧩️ Runs a registered action (`selection.apply`, geometry actions, …) without an interaction session. */
export async function runRegisteredAction(
  registry: ActionRegistry,
  id: string,
  params: Record<string, unknown>,
  ctx: {
    readonly kernel: SpatialKernel;
    readonly preview: SpatialPreviewKernel;
    readonly model: Model;
    readonly activeModelDefinitionId?: string | null;
  },
): Promise<ActionResult> {
  assertActionAvailableInModelDefinition(id, ctx.activeModelDefinitionId);
  const def = registry.get(id) ?? null;
  if (def?.spec) return new DeclarativeActionRuntime(def.spec).run(params, ctx);
  if (def?.run) return Promise.resolve(def.run(params, ctx));
  const kernelResult = await executeActionCapability(id, params, {}, ctx);
  if (kernelResult && typeof kernelResult === "object" && "diff" in (kernelResult as object)) return kernelResult as ActionResult;
  if (kernelResult && typeof kernelResult === "object" && "patch" in (kernelResult as object)) return kernelResult as ActionResult;
  if (kernelResult !== undefined) return { data: kernelResult };
  throw new Error(`Unknown action: ${id}`);
}

/** 🧭️ Shipped model-definition actions plus capability-backed fallbacks. */
export function modelDefinitionActionRegistry(): ActionRegistry {
  const map = new Map<string, ActionDef>();
  for (const spec of shippedActionCatalog()) map.set(spec.id, { id: spec.id, label: spec.label, spec });
  for (const def of modelDefinitionActionCapabilityDefs()) {
    if (map.has(def.id)) continue;
    map.set(def.id, {
      id: def.id,
      label: def.label ?? dataLabel(def.id),
      spec: capabilityActionSpecJson(def.id, def.label ?? dataLabel(def.id)) as ActionSpec,
    });
  }
  return map;
}

// #endregion 🧮️ActionRegistry
/** 🪪️ Runs `selection.apply` headless via `ActionRegistry` (no interaction session). */
export async function runSelectionApply(
  params: SelectionApplyParams,
  ctx: {
    readonly kernel: SpatialKernel;
    readonly preview: SpatialPreviewKernel;
    readonly model: Model;
    readonly activeModelDefinitionId?: string | null;
    readonly actions?: ActionRegistry;
  },
): Promise<readonly SelectionTarget[]> {
  const actions = ctx.actions ?? modelDefinitionActionRegistry();
  const result = await runRegisteredAction(
    actions,
    "selection.apply",
    {
      operation: params.operation,
      seedTargets: params.seedTargets ?? [],
      ...(params.kinds ? { kinds: params.kinds } : {}),
      __context: {},
      __event: { kind: "commit" },
    },
    ctx,
  );
  return selectionTargetsFromActionResult(result);
}

// #region 🔍️ConstructQuery
/** 🔍️ One named column in a `construct` result row. */
export type ConstructQueryRow = Readonly<Record<string, unknown>>;

/** 🔍️ `construct` runner output (`rows` for MATCH; CALL modeling yields `diff` geometry when present). */
export interface ConstructQueryResult {
  readonly rows: readonly ConstructQueryRow[];
  readonly data?: unknown;
  readonly diff?: ModelDiff;
}

/** 🔍️ Host wiring for `InteractionRuntime.query` (`@semio-tech/cad-js/query` supplies the default runner). */
export interface ConstructQueryContext {
  readonly model: Model;
  readonly kernel: SpatialKernel;
  readonly actions: ActionRegistry;
  readonly activeModelDefinitionId?: string | null;
  /** 🪪️ Default `seedTargets` for `CALL selection.*` when the call omits `seedTargets`. */
  readonly selectionTargets?: readonly SelectionTarget[];
}

/** 🔍️ Async bridge so core never imports `@semio-tech/cad-js/query`. */
export type ConstructRunner = (text: string, ctx: ConstructQueryContext) => Promise<ConstructQueryResult>;
// #endregion 🔍️ConstructQuery
// #endregion 📦️🎬️actions

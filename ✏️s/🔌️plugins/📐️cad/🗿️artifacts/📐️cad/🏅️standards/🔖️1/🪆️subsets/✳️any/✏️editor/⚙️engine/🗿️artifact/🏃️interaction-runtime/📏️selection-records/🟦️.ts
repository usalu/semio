/** 📏️ Selection records carry the measures of what they select, so expressions can use them without a kernel call. */
import type { Vec3 } from "@semio-tech/framework/3d";
import { planarArea } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import type { FaceRef, SolidRef } from "@semio-tech/s-spatial-kernel-ts/geometry";
import type { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { SelectionTarget } from "@semio-tech/s-spatial-kernel-ts/geometry/selection";
import type { SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { collectTargetVertices } from "../../../🎬️actions/🧲️selection-targets/🟦️.ts";
import { pickRecord } from "../../../🎬️actions/🎰️interaction-state/🎨️edge-blend/🧊️scene-solids/🟦️.ts";

const sub = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const norm = (a: Vec3): number => Math.hypot(a[0], a[1], a[2]);

function measures(model: Model, target: SelectionTarget): Record<string, unknown> {
  const table = <T>(rows: unknown) => rows as Record<string, T | undefined>;
  const vertices = table<{ position: Vec3 }>(model.vertices);
  const edges = table<{ vertexIds: readonly string[]; curve?: unknown }>(model.edges);
  const ends = (edgeId: string): readonly [Vec3, Vec3] | null => {
    const edge = edges[edgeId];
    const a = vertices[edge?.vertexIds[0] ?? ""]?.position;
    const b = vertices[edge?.vertexIds[1] ?? ""]?.position;
    return edge && !edge.curve && a && b ? [a, b] : null;
  };
  if (target.kind === "vertex") {
    const point = vertices[target.id]?.position;
    return point ? { point } : {};
  }
  if (target.kind === "edge") {
    const pair = ends(target.id);
    if (!pair) return {};
    const [start, end] = pair;
    const along = sub(end, start);
    const length = norm(along);
    return { length, start, end, ...(length > 0 ? { direction: along.map((part) => part / length) } : {}) };
  }
  if (target.kind === "wire") {
    const pairs = (table<{ edgeIds: readonly string[] }>(model.wires)[target.id]?.edgeIds ?? []).map(ends);
    if (pairs.length === 0 || pairs.some((pair) => !pair)) return {};
    const points: Vec3[] = [];
    for (const point of pairs.flatMap((pair) => [...pair!])) if (!(points.length > 0 && norm(sub(point, points.at(-1)!)) <= 1e-6)) points.push(point);
    const length = pairs.reduce((sum, pair) => sum + norm(sub(pair![1], pair![0])), 0);
    const closed = points.length > 3 && norm(sub(points[0]!, points.at(-1)!)) <= 1e-6;
    const plane = closed ? planarArea(points.slice(0, -1)) : null;
    const [start, end] = [points[0]!, points.at(-1)!];
    const straight = points.length === 2 ? { start, end, direction: sub(end, start).map((part) => part / norm(sub(end, start))) } : {};
    return { length, ...straight, ...(plane?.normal ? { area: plane.area, normal: plane.normal } : {}) };
  }
  if (target.kind === "face") {
    const wires = table<{ wireIds: readonly string[] }>(model.faces)[target.id]?.wireIds ?? [];
    const outline = wires.length === 1 ? measures(model, { ...target, kind: "wire", id: wires[0]! } as SelectionTarget) : {};
    return outline.area === undefined ? {} : { area: outline.area, normal: outline.normal };
  }
  return {};
}

/** 📦️ The `min` and `max` corners around the vertices a target reaches; nothing when it reaches none. */
function bounds(model: Model, target: SelectionTarget): { readonly min?: Vec3; readonly max?: Vec3 } {
  const vertices = model.vertices as unknown as Record<string, { position: Vec3 } | undefined>;
  const points = [...collectTargetVertices(model, [target])].flatMap((id) => vertices[id]?.position ? [vertices[id]!.position] : []);
  if (points.length === 0) return {};
  const corner = (pick: (...values: number[]) => number): Vec3 => [0, 1, 2].map((axis) => pick(...points.map((point) => point[axis]!))) as unknown as Vec3;
  return { min: corner(Math.min), max: corner(Math.max) };
}

/** 📏️ The targets with `owner` and `ownerKind` of picked vertices, edges and faces, and `min`, `max`, `point`, `length`, `area`, `volume`, `start`, `end`, `direction` and, for closed planar wires, `normal` where defined; solids and faces that are not one flat straight outline are measured by the kernel. */
export async function measuredTargets(model: Model, targets: readonly SelectionTarget[], kernel: SpatialKernel): Promise<readonly SelectionTarget[]> {
  return Promise.all(
    targets.map(async (target) => {
      const picked = target.kind === "vertex" || target.kind === "edge" || target.kind === "face" ? pickRecord(model, target.id) : {};
      if (target.kind === "face" && kernel.faceArea && Object.prototype.hasOwnProperty.call(model.faces, target.id) && measures(model, target).area === undefined) return { ...target, ...picked, ...bounds(model, target), area: await kernel.faceArea(target.id as FaceRef, model) };
      if (target.kind === "solid" && kernel.solidVolume && Object.prototype.hasOwnProperty.call(model.solids, target.id)) {
        await kernel.syncSolidsFromModel?.(model);
        return { ...target, ...bounds(model, target), volume: await kernel.solidVolume(target.id as SolidRef) };
      }
      return { ...target, ...picked, ...bounds(model, target), ...measures(model, target) };
    }),
  );
}

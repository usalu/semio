/** ⛰️ Tests convex supporting planes through bounded spatial support queries. */
import type { CutFace, CutPoint } from "../🟦️.ts";

type Plane = CutFace<unknown>["plane"];
interface Box { readonly min: CutPoint; readonly max: CutPoint }
interface Leaf extends Box { readonly points: readonly CutPoint[] }
interface Branch extends Box { readonly children: readonly [VertexTree, VertexTree] }
type VertexTree = Leaf | Branch;
interface PlaneFaces<Source> {
  readonly plane: Plane;
  readonly faces: CutFace<Source>[];
}

const LEAF_SIZE = 8;
const MAX_DEPTH = 32;
const MAX_SUPPORT_VISITS = 1_000_000;

function distance(plane: Plane, x: number, y: number, z: number): number {
  const { origin, normal } = plane;
  return (x - origin[0]) * normal[0] + (y - origin[1]) * normal[1] + (z - origin[2]) * normal[2];
}

function* vertexTree(points: readonly CutPoint[], depth = 0): Generator<void, VertexTree> {
  const min: [number, number, number] = [Infinity, Infinity, Infinity];
  const max: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const [index, point] of points.entries()) {
    if (index % 64 === 0) yield;
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis]!, point[axis]!);
      max[axis] = Math.max(max[axis]!, point[axis]!);
    }
  }
  if (points.length <= LEAF_SIZE || depth >= MAX_DEPTH) return { min, max, points };
  const spans = max.map((value, axis) => value - min[axis]!);
  const axis = spans.indexOf(Math.max(...spans));
  const middle = min[axis]! + spans[axis]! / 2;
  const lower: CutPoint[] = [], upper: CutPoint[] = [];
  for (const [index, point] of points.entries()) {
    if (index % 64 === 0) yield;
    (point[axis]! < middle ? lower : upper).push(point);
  }
  if (!lower.length || !upper.length) return { min, max, points };
  return { min, max, children: [yield* vertexTree(lower, depth + 1), yield* vertexTree(upper, depth + 1)] };
}

/** 📏️ Returns outward supporting planes only when every vertex lies in their back half-spaces. */
export function* convexPlanes<Source>(faces: readonly CutFace<Source>[], tolerance: number): Generator<void, readonly PlaneFaces<Source>[] | undefined> {
  const coordinates = new Map<string, CutPoint>();
  const groups = new Map<string, PlaneFaces<Source>>();
  for (const [index, face] of faces.entries()) {
    if (index % 64 === 0) yield;
    const { plane } = face;
    const offset = -distance(plane, 0, 0, 0);
    const key = `${plane.normal.join(",")}:${offset}`;
    const group = groups.get(key);
    if (group) group.faces.push(face);
    else groups.set(key, { plane, faces: [face] });
    for (const { point } of face.vertices) coordinates.set(point.join(","), point);
  }
  const root = yield* vertexTree([...coordinates.values()]);
  let visits = 0;
  for (const { plane } of groups.values()) {
    const [x, y, z] = plane.normal;
    const stack = [root];
    while (stack.length) {
      if (++visits > MAX_SUPPORT_VISITS) return;
      if (visits % 64 === 0) yield;
      const node = stack.pop()!;
      const { min, max } = node;
      if (distance(plane, x >= 0 ? max[0] : min[0], y >= 0 ? max[1] : min[1], z >= 0 ? max[2] : min[2]) <= tolerance) continue;
      if ("children" in node) stack.push(...node.children);
      else for (const point of node.points) {
        if (++visits > MAX_SUPPORT_VISITS) return;
        if (visits % 64 === 0) yield;
        if (distance(plane, ...point) > tolerance) return;
      }
    }
  }
  return [...groups.values()];
}

/** 🔭️ The camera-dependent part of a drawing: facet paints, line candidates, visibility, cleanup and fill regions. */
import * as THREE from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { Occluders, classifyOutline, clipEdge, clipTriangle, projectPoint, type ClipPoint, type Point } from "../../📐️line-visibility/🟦️.ts";
import { Cleanup, type LineClass } from "../../🧹️line-cleanup/🟦️.ts";
import { Regions } from "../../🗺️fill-regions/🟦️.ts";
import { Sampler, type Payload } from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import { FacetPainter, surfaceColor, type Paint, type SurfaceColor } from "../🎨️paint/🟦️.ts";
import type { LayerTable, SourcePlacement } from "../🗂️layers/🟦️.ts";
import { surfaceContacts, type Body, type DrawingModel, type Primitive } from "../🧊️model/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";
import type { Chain, FillPath } from "../📤️svg/🟦️.ts";

const HEALING_LENGTH = 0.5;
const MINIMUM_LENGTH = 0.25;
const BREP_TOLERANCE = 0.125;
const BREP_BUDGET = 16_384;

type Drawing = NonNullable<IconRenderRequest["drawing"]>;
type Vector = readonly [number, number, number];
type Triangle = readonly [Point, Point, Point];

/** 🧵️ Analytic edges of a model and the frame that places them. */
export interface IconBrepLinework {
  readonly payload: Payload;
  readonly matrixWorld: () => readonly number[];
}

export interface View {
  readonly model: DrawingModel;
  readonly primitives: readonly Primitive[];
  readonly layers: LayerTable;
  readonly camera: THREE.Camera;
  readonly width: number;
  readonly height: number;
  readonly drawing: Drawing;
  readonly painter: FacetPainter;
  readonly brep?: IconBrepLinework;
  readonly slices: Slices;
}

/** 👀️ Facing, paint and projected outline of every model triangle for one camera. */
export interface Faces {
  readonly facing: Float64Array;
  readonly paint: Int32Array;
  readonly target: Int32Array;
  readonly paints: (Paint & { readonly target: number })[];
  readonly polygons: (Point[] | undefined)[];
  readonly cuts: (readonly [Point, Point])[];
}

const ABSENT = -1;

function transform(matrix: readonly number[], x: number, y: number, z: number, w = 1): ClipPoint {
  return [
    matrix[0]! * x + matrix[4]! * y + matrix[8]! * z + matrix[12]! * w,
    matrix[1]! * x + matrix[5]! * y + matrix[9]! * z + matrix[13]! * w,
    matrix[2]! * x + matrix[6]! * y + matrix[10]! * z + matrix[14]! * w,
    matrix[3]! * x + matrix[7]! * y + matrix[11]! * z + matrix[15]! * w,
  ];
}

const inside = ([x, y, z, w]: ClipPoint) => x <= w && x >= -w && y <= w && y >= -w && z <= w && z >= -w;
const onNear = (point: ClipPoint) => Math.abs(point[2] + point[3]) <= 1e-9 * Math.abs(point[3]);

export function viewProjection(camera: THREE.Camera): number[] {
  camera.updateMatrixWorld(true);
  return new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).toArray();
}

/** 🎨️ Culls, paints and projects every triangle. */
export async function viewFaces({ model, primitives, layers, camera, width, height, drawing, painter, slices }: View): Promise<Faces> {
  const matrix = viewProjection(camera);
  const facing = new Float64Array(model.count).fill(NaN);
  const paint = new Int32Array(model.count).fill(ABSENT);
  const target = new Int32Array(model.count).fill(ABSENT);
  const polygons: Faces["polygons"] = new Array(model.count);
  const cuts: Faces["cuts"] = [];
  const paints: Faces["paints"] = [];
  const paintIds = new Map<string, number>();
  const placements = primitives.map((primitive) => layers.place(primitive.layer));
  const surfaces = new Map<THREE.Material, SurfaceColor>();
  const fills = new Map<string, string>();
  const solid = (css: string) => {
    let color = fills.get(css);
    if (color === undefined) fills.set(css, (color = `#${new THREE.Color(css).getHexString()}`));
    return color;
  };
  const { corners, normals, slots, materials } = model;
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    const slot = slots[face]!;
    const placement: SourcePlacement | undefined = placements[slot];
    if (!placement) continue;
    const source = (primitives[slot]!.object as THREE.Mesh).material;
    const material = Array.isArray(source) ? source[materials[face]!] : source;
    if (!material?.visible) continue;
    const base = face * 9;
    const a = transform(matrix, corners[base]!, corners[base + 1]!, corners[base + 2]!);
    const b = transform(matrix, corners[base + 3]!, corners[base + 4]!, corners[base + 5]!);
    const c = transform(matrix, corners[base + 6]!, corners[base + 7]!, corners[base + 8]!);
    const turn = a[0] * (b[1] * c[3] - c[1] * b[3]) - b[0] * (a[1] * c[3] - c[1] * a[3]) + c[0] * (a[1] * b[3] - b[1] * a[3]);
    facing[face] = turn;
    target[face] = placement.target;
    const front = turn > 0;
    if (turn === 0 || (material.side === THREE.FrontSide && !front) || (material.side === THREE.BackSide && front)) continue;
    let polygon: ClipPoint[];
    if (inside(a) && inside(b) && inside(c)) polygon = [a, b, c];
    else {
      polygon = clipTriangle([a, b, c]);
      if (polygon.length < 3) continue;
      if ([a, b, c].some((point) => point[2] + point[3] < 0)) {
        for (let index = 0; index < polygon.length; index++) {
          const from = polygon[index]!, to = polygon[(index + 1) % polygon.length]!;
          if (onNear(from) && onNear(to)) cuts.push([projectPoint(from, width, height), projectPoint(to, width, height)]);
        }
      }
    }
    polygons[face] = polygon.map((point) => projectPoint(point, width, height));
    let surface = surfaces.get(material);
    if (!surface) surfaces.set(material, (surface = surfaceColor(material)));
    const override = placement.fillColor ?? drawing.fillColor;
    const sign = front ? 1 : -1;
    const color = override ? solid(override) : painter.facet(surface, material.vertexColors ? model.tints[face] : undefined, sign * normals[face * 3]!, sign * normals[face * 3 + 1]!, sign * normals[face * 3 + 2]!);
    const key = `${placement.target}|${color}|${surface.opacity}`;
    let id = paintIds.get(key);
    if (id === undefined) paintIds.set(key, (id = paints.push({ target: placement.target, color, opacity: surface.opacity }) - 1));
    paint[face] = id;
  }
  return ranked({ facing, paint, target, paints, polygons, cuts });
}

/** 🔢️ Numbers paints by value, so that the order of the triangles decides nothing. */
function ranked(faces: Faces): Faces {
  const order = faces.paints.map((_, id) => id).sort((x, y) => {
    const a = faces.paints[x]!, b = faces.paints[y]!;
    return a.target - b.target || (a.color < b.color ? -1 : a.color > b.color ? 1 : a.opacity - b.opacity);
  });
  const rank = new Int32Array(order.length);
  for (const [position, id] of order.entries()) rank[id] = position;
  for (let face = 0; face < faces.paint.length; face++) if (faces.paint[face] !== ABSENT) faces.paint[face] = rank[faces.paint[face]!]!;
  return { ...faces, paints: order.map((id) => faces.paints[id]!) };
}

interface Candidate {
  readonly points: readonly [Vector, Vector];
  readonly target: number;
}

/** 🕸️ Walks the adjacency of one body: its line candidates and the edges where paint may change. */
function bodyEdges({ topology, faces: members }: Body, faces: Faces, angle: number, analytic: boolean, edge: number, facing: Float64Array): { line?: number; boundary: boolean } {
  let target = Infinity, first: number | undefined, differs = false, painted = false, incident = 0;
  for (const local of topology.edgeFaces(edge)) {
    const face = members[local]!;
    facing[local] = faces.facing[face]!;
    incident++;
    const paint = faces.paint[face]!;
    if (first === undefined) first = paint;
    else differs ||= paint !== first;
    painted ||= paint !== ABSENT;
    if (faces.target[face] !== ABSENT) target = Math.min(target, faces.target[face]!);
  }
  if (target === Infinity) return { boundary: false };
  const silhouette = topology.isSilhouette(edge, facing);
  const line = analytic ? silhouette && incident > 1 && !topology.isCrease(edge, angle) : silhouette || topology.isBoundary(edge) || topology.isCrease(edge, angle);
  return { line: line ? target : undefined, boundary: painted && (incident < 2 || silhouette || differs) };
}

/** 🖊️ Candidates, visibility classification and cleanup; the result holds the chains of each class and target. */
export async function viewLines(view: View, faces: Faces, shown: Record<LineClass, boolean>, outlined: boolean, fills: boolean): Promise<{ chains: Record<LineClass, Chain[][]>; boundaries: (readonly [Point, Point])[] }> {
  const { model, primitives, layers, camera, width, height, drawing, brep, slices } = view;
  const matrix = viewProjection(camera);
  const drawn = shown.visible || shown.hidden || shown.outline;
  const angle = drawing.creaseAngle ?? 30;
  const boundaries: (readonly [Point, Point])[] = [...faces.cuts];
  const candidates: Candidate[] = [];
  const clip = (point: Vector) => transform(matrix, point[0], point[1], point[2]);
  const boundary = (points: readonly [Vector, Vector]) => {
    const segment = clipEdge([clip(points[0]), clip(points[1])]);
    if (segment) boundaries.push([projectPoint(segment[0], width, height), projectPoint(segment[1], width, height)]);
  };
  for (const body of model.bodies) {
    const facing = new Float64Array(body.faces.length).fill(NaN);
    for (let edge = 0; edge < body.topology.edges; edge++) {
      if (slices.due()) await slices.pause();
      const found = bodyEdges(body, faces, angle, brep !== undefined, edge, facing);
      if (found.line !== undefined && drawn) candidates.push({ points: body.topology.points(edge), target: found.line });
      if (found.boundary && fills) boundary(body.topology.points(edge));
    }
  }
  const lines = drawn && drawing.intersectionLines !== false;
  if (fills || lines) {
    for (const { points, triangles: [a, b] } of await surfaceContacts(model, slices)) {
      if (slices.due()) await slices.pause();
      if (faces.target[a] === ABSENT || faces.target[b] === ABSENT) continue;
      if (lines) candidates.push({ points, target: faces.target[a]! });
      if (fills) boundary(points);
    }
  }
  const chains: Record<LineClass, Chain[][]> = { hidden: layers.targets.map(() => []), visible: layers.targets.map(() => []), outline: layers.targets.map(() => []) };
  if (!drawn) return { chains, boundaries };
  for (const { points, slot } of model.lines) {
    const placement = layers.place(primitives[slot]!.layer);
    if (placement) candidates.push({ points, target: placement.target });
  }
  const occluders = new Occluders(width, height);
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    const polygon = faces.polygons[face];
    if (!polygon || faces.paints[faces.paint[face]!]!.opacity < 1) continue;
    for (let index = 1; index + 1 < polygon.length; index++) occluders.add([polygon[0]!, polygon[index]!, polygon[index + 1]!] as Triangle);
  }
  const cleanup = new Cleanup({ healingLength: HEALING_LENGTH, minimumLength: MINIMUM_LENGTH });
  const classify = async (a: ClipPoint, b: ClipPoint, target: number) => {
    const segment = clipEdge([a, b]);
    if (!segment) return;
    const from = projectPoint(segment[0], width, height), to = projectPoint(segment[1], width, height);
    if (![...from, ...to].every(Number.isFinite) || (from[0] === to[0] && from[1] === to[1])) return;
    const at = (t: number): Point => [from[0] + t * (to[0] - from[0]), from[1] + t * (to[1] - from[1]), from[2] + t * (to[2] - from[2])];
    const insert = (start: Point, end: Point, lineClass: LineClass) => cleanup.insert([[start[0], start[1]], [end[0], end[1]]], lineClass, target);
    for (const { range: [start, end], hidden } of await slices.drain(occluders.classify([from, to]))) {
      if (hidden || !outlined) {
        insert(at(start), at(end), hidden ? "hidden" : "visible");
        continue;
      }
      const part = [at(start), at(end)] as const;
      const split = await slices.drain(classifyOutline(occluders, part));
      const along = (t: number): Point => [part[0][0] + t * (part[1][0] - part[0][0]), part[0][1] + t * (part[1][1] - part[0][1]), 0];
      for (const [x, y] of split.outline) insert(along(x), along(y), "outline");
      for (const [x, y] of split.rest) insert(along(x), along(y), "visible");
    }
  };
  for (const { points, target } of candidates) {
    if (slices.due()) await slices.pause();
    await classify(clip(points[0]), clip(points[1]), target);
  }
  if (brep) {
    const placed = new THREE.Matrix4().fromArray(matrix).multiply(new THREE.Matrix4().fromArray(brep.matrixWorld())).toArray();
    for (const { id, curve, layer } of brep.payload.edges) {
      const placement = layers.place(layer ?? "");
      if (!placement) continue;
      const sampler = new Sampler(curve, ([x, y, z, w]) => [...transform(placed, x!, y!, z!, w!)], [width, height], BREP_TOLERANCE, BREP_BUDGET);
      for (;;) {
        await slices.tick();
        const step = sampler.step();
        if (step.kind === "done") break;
        if (step.kind === "fault") throw new Error(`Icon SVG BRep edge ${id}: ${step.reason}`);
        if (step.kind === "segment") {
          const [a, b] = step.segment;
          await classify(transform(placed, ...a), transform(placed, ...b), placement.target);
        }
      }
    }
  }
  for (;;) {
    await slices.tick();
    const step = cleanup.step();
    if (step.kind === "complete") break;
    if (step.kind !== "polyline") continue;
    const { class: lineClass, source, points, closed } = step.polyline;
    if (shown[lineClass]) chains[lineClass][source]!.push({ points, closed });
  }
  return { chains, boundaries };
}

/** 🗺️ The exact visible regions, one path per paint, transparent sheets above from far to near. */
export async function viewFills({ width, height, slices }: View, faces: Faces, boundaries: readonly (readonly [Point, Point])[]): Promise<FillPath[]> {
  const regions = new Regions(width, height);
  for (let face = 0; face < faces.polygons.length; face++) {
    if (slices.due()) await slices.pause();
    const polygon = faces.polygons[face];
    if (!polygon) continue;
    const paint = faces.paint[face]!;
    const translucent = faces.paints[paint]!.opacity < 1;
    for (let index = 1; index + 1 < polygon.length; index++) {
      const triangle = [polygon[0]!, polygon[index]!, polygon[index + 1]!] as const;
      if (translucent) regions.addTranslucent(triangle, paint);
      else regions.addSurface(triangle, paint);
    }
  }
  for (const segment of boundaries) {
    if (slices.due()) await slices.pause();
    regions.addBoundary(segment);
  }
  for (;;) {
    await slices.tick();
    const step = regions.step();
    if (step.state !== "finished") continue;
    const paths = new Map<string, FillPath>();
    for (const { layer, paint, loops } of step.regions) {
      const key = `${layer}|${paint}`;
      let path = paths.get(key);
      if (!path) {
        const { target, color, opacity } = faces.paints[paint]!;
        paths.set(key, (path = { target, paint: { color, opacity }, depth: layer, loops: [] }));
      }
      path.loops.push(...loops);
    }
    return [...paths.values()];
  }
}

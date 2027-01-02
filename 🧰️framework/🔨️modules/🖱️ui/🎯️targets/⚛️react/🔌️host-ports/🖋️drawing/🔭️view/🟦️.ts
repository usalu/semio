/** 🔭️ The camera-dependent part of a drawing: facet paints, line candidates, visibility, cleanup and fill regions. */
import type { BoxBore } from "../✂️section/🪈️cylinder/bore-section.ts";
import * as THREE from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { Occluders, classifyOutline, clipDepthPolygon, clipEdge, clipTriangle, projectPoint, type ClipPoint, type Point, type Span } from "../../📐️line-visibility/🟦️.ts";
import { Cleanup, type LineClass } from "../../🧹️line-cleanup/🟦️.ts";
import { DEPTH_TOLERANCE, Regions } from "../../🗺️fill-regions/🟦️.ts";
import { Sampler, type Payload } from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import type { SphereCavitySection } from "../✂️section/🌐️sphere/cavities.ts";
import { hatchSection, sectionPieces, type SectionPoint } from "../../✂️section-cut/🟦️.ts";
import { HATCH_ANGLES, seesSection, type CutFace, type IconRenderSection } from "../✂️section/🟦️.ts";
import { FacetPainter, surfaceColor, type Paint, type SurfaceColor } from "../🎨️paint/🟦️.ts";
import type { LayerTable, SourcePlacement } from "../🗂️layers/🟦️.ts";
import type { TextureMeans } from "../🧵️textures/🟦️.ts";
import { surfaceContacts, type Body, type DrawingModel, type Primitive } from "../🧊️model/🟦️.ts";
import { Floats } from "../../🧺️flat-lists/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";
import type { Chain, FillPath, Point2, SectionPath } from "../📤️svg/🟦️.ts";

const HEALING_LENGTH = 0.5;
const BREP_TOLERANCE = 0.125;
const BREP_BUDGET = 16_384;
const COLORS = 2 ** 24;

type Drawing = NonNullable<IconRenderRequest["drawing"]>;
type Vector = readonly [number, number, number];
type Triangle = readonly [Point, Point, Point];

/** 🧵️ Analytic edges of a model and the frame that places them. */
export interface IconBrepLinework {
  readonly source: THREE.Object3D;
  /** 📎️ Marks node-attached linework that inherits the scene node’s source layer. */
  readonly assemblyPart?: boolean;
  readonly payload: Payload;
  readonly sphereCavities?: SphereCavitySection;
  readonly boxBore?: BoxBore;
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
  readonly textures: TextureMeans;
  readonly breps?: readonly IconBrepLinework[];
  readonly section?: IconRenderSection;
  /** 🫧️ Size below which lines connected to nothing else are left out: the thinnest line, at most one CSS pixel of the sheet. */
  readonly fragmentExtent: number;
  readonly slices: Slices;
}

/** 👀️ Facing, paint and projected outline of every model triangle for one camera. */
export interface Faces {
  readonly facing: Float64Array;
  readonly paint: Int32Array;
  readonly target: Int32Array;
  readonly paints: (Paint & { readonly target: number })[];
  /** ⬡️ The first coordinate of each face's projected outline in `outlines`, none for a face that is not seen; the next start ends it. */
  readonly starts: Int32Array;
  readonly outlines: Float64Array;
  readonly cuts: (readonly [Point, Point])[];
}

const ABSENT = -1;

/** 🚏️ A projected region boundary; `true` marks one whose ends lie on other boundaries, as the ends of a surface contact do. */
type Boundary = readonly [Point, Point, boolean?];

function transform(matrix: readonly number[], x: number, y: number, z: number, w = 1): ClipPoint {
  return [
    matrix[0]! * x + matrix[4]! * y + matrix[8]! * z + matrix[12]! * w,
    matrix[1]! * x + matrix[5]! * y + matrix[9]! * z + matrix[13]! * w,
    matrix[2]! * x + matrix[6]! * y + matrix[10]! * z + matrix[14]! * w,
    matrix[3]! * x + matrix[7]! * y + matrix[11]! * z + matrix[15]! * w,
  ];
}

const onNear = (point: ClipPoint) => Math.abs(point[2] + point[3]) <= 1e-9 * Math.abs(point[3]);

export function viewProjection(camera: THREE.Camera): number[] {
  camera.updateMatrixWorld(true);
  return new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).toArray();
}

/** 🎨️ Culls, paints and projects every triangle. */
export async function viewFaces({ model, primitives, layers, camera, width, height, drawing, painter, textures, slices }: View): Promise<Faces> {
  const matrix = viewProjection(camera);
  const facing = new Float64Array(model.count).fill(NaN);
  const paint = new Int32Array(model.count).fill(ABSENT);
  const target = new Int32Array(model.count).fill(ABSENT);
  const starts = new Int32Array(model.count + 1), outlines = new Floats(model.count * 9);
  const cuts: Faces["cuts"] = [];
  const paints: Faces["paints"] = [];
  const paintIds = new Map<number, (number | undefined)[]>();
  const placements = primitives.map((primitive) => layers.place(primitive.layer));
  const surfaces = new Map<THREE.Material, SurfaceColor>();
  const textured = new Map<string, SurfaceColor>();
  const fills = new Map<string, number>();
  const solid = (css: string) => {
    let color = fills.get(css);
    if (color === undefined) fills.set(css, (color = new THREE.Color(css).getHex()));
    return color;
  };
  const halfWidth = width * 0.5, halfHeight = height * 0.5;
  const { corners, normals, slots, materials } = model;
  const [mx0, my0, mz0, mw0, mx1, my1, mz1, mw1, mx2, my2, mz2, mw2, mx3, my3, mz3, mw3] = matrix as [number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number];
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    starts[face] = outlines.length;
    const slot = slots[face]!;
    const placement: SourcePlacement | undefined = placements[slot];
    if (!placement) continue;
    const source = (primitives[slot]!.object as THREE.Mesh).material;
    const material = Array.isArray(source) ? source[materials[face]!] : source;
    if (!material?.visible) continue;
    const base = face * 9;
    const x0 = corners[base]!, y0 = corners[base + 1]!, z0 = corners[base + 2]!, x1 = corners[base + 3]!, y1 = corners[base + 4]!, z1 = corners[base + 5]!, x2 = corners[base + 6]!, y2 = corners[base + 7]!, z2 = corners[base + 8]!;
    const ax = mx0 * x0 + mx1 * y0 + mx2 * z0 + mx3, ay = my0 * x0 + my1 * y0 + my2 * z0 + my3, az = mz0 * x0 + mz1 * y0 + mz2 * z0 + mz3, aw = mw0 * x0 + mw1 * y0 + mw2 * z0 + mw3;
    const bx = mx0 * x1 + mx1 * y1 + mx2 * z1 + mx3, by = my0 * x1 + my1 * y1 + my2 * z1 + my3, bz = mz0 * x1 + mz1 * y1 + mz2 * z1 + mz3, bw = mw0 * x1 + mw1 * y1 + mw2 * z1 + mw3;
    const cx = mx0 * x2 + mx1 * y2 + mx2 * z2 + mx3, cy = my0 * x2 + my1 * y2 + my2 * z2 + my3, cz = mz0 * x2 + mz1 * y2 + mz2 * z2 + mz3, cw = mw0 * x2 + mw1 * y2 + mw2 * z2 + mw3;
    const px = ax / aw, py = ay / aw, qx = bx / bw, qy = by / bw, rx = cx / cw, ry = cy / cw;
    const ux = qx - px, uy = qy - py, vx = rx - px, vy = ry - py;
    const area = ux * vy - uy * vx;
    const error = 16 * Number.EPSILON * ((Math.abs(ux) + Math.abs(vx)) * (Math.abs(py) + Math.abs(qy) + Math.abs(ry)) + (Math.abs(uy) + Math.abs(vy)) * (Math.abs(px) + Math.abs(qx) + Math.abs(rx)));
    let turn: number;
    if (Number.isFinite(area) && Number.isFinite(error)) turn = Math.abs(area) <= error ? 0 : Math.sign(aw) * Math.sign(bw) * Math.sign(cw) * area;
    else {
      const determinant = ax * (by * cw - cy * bw) - bx * (ay * cw - cy * aw) + cx * (ay * bw - by * aw);
      const fallbackError = 16 * Number.EPSILON * (Math.abs(ax) * (Math.abs(by * cw) + Math.abs(cy * bw)) + Math.abs(bx) * (Math.abs(ay * cw) + Math.abs(cy * aw)) + Math.abs(cx) * (Math.abs(ay * bw) + Math.abs(by * aw)));
      turn = Math.abs(determinant) <= fallbackError ? 0 : determinant;
    }
    facing[face] = turn;
    target[face] = placement.target;
    const front = turn > 0;
    if (turn === 0 || (material.side === THREE.FrontSide && !front) || (material.side === THREE.BackSide && front)) continue;
    if (Math.abs(ax) <= aw && Math.abs(ay) <= aw && Math.abs(az) <= aw && Math.abs(bx) <= bw && Math.abs(by) <= bw && Math.abs(bz) <= bw && Math.abs(cx) <= cw && Math.abs(cy) <= cw && Math.abs(cz) <= cw) {
      const at = outlines.extend(9), { data } = outlines;
      data[at] = (ax / aw) * halfWidth; data[at + 1] = (-ay / aw) * halfHeight; data[at + 2] = az / aw;
      data[at + 3] = (bx / bw) * halfWidth; data[at + 4] = (-by / bw) * halfHeight; data[at + 5] = bz / bw;
      data[at + 6] = (cx / cw) * halfWidth; data[at + 7] = (-cy / cw) * halfHeight; data[at + 8] = cz / cw;
    } else {
      const points: [ClipPoint, ClipPoint, ClipPoint] = [[ax, ay, az, aw], [bx, by, bz, bw], [cx, cy, cz, cw]];
      const polygon = clipTriangle(points);
      if (polygon.length < 3) continue;
      if (points.some((point) => point[2] + point[3] < 0)) {
        for (let index = 0; index < polygon.length; index++) {
          const from = polygon[index]!, to = polygon[(index + 1) % polygon.length]!;
          if (onNear(from) && onNear(to)) cuts.push([projectPoint(from, width, height), projectPoint(to, width, height)]);
        }
      }
      const at = outlines.extend(polygon.length * 3);
      for (const [index, point] of polygon.entries()) outlines.data.set(projectPoint(point, width, height), at + index * 3);
    }
    let surface = surfaces.get(material);
    if (!surface) surfaces.set(material, (surface = surfaceColor(material)));
    const mean = textures[slot]?.[materials[face]!];
    if (mean) {
      const key = `${slot}|${materials[face]}`;
      let painted = textured.get(key);
      if (!painted) textured.set(key, (painted = { ...surface, base: [surface.base[0] * mean[0], surface.base[1] * mean[1], surface.base[2] * mean[2]] }));
      surface = painted;
    }
    const override = placement.fillColor ?? drawing.fillColor;
    const sign = front ? 1 : -1;
    const color = override ? solid(override) : painter.facet(surface, material.vertexColors ? model.tints[face] : undefined, sign * normals[face * 3]!, sign * normals[face * 3 + 1]!, sign * normals[face * 3 + 2]!);
    const key = placement.target * COLORS + color;
    let shades = paintIds.get(key);
    if (!shades) paintIds.set(key, (shades = []));
    const coverageOpacity = model.faceOpacities?.[face] ?? -1;
    const opacity = (coverageOpacity >= 0 ? coverageOpacity : surface.opacity) * placement.opacity;
    let id = shades.find((known) => paints[known!]!.opacity === opacity);
    if (id === undefined) shades.push((id = paints.push({ target: placement.target, color: `#${color.toString(16).padStart(6, "0")}`, opacity }) - 1));
    paint[face] = id;
  }
  starts[model.count] = outlines.length;
  return ranked({ facing, paint, target, paints, starts, outlines: outlines.data.subarray(0, outlines.length), cuts });
}

/** 🧱️ One cut face the camera sees: its projected triangles for occlusion, its outline where visible paint changes. */
export interface Cap {
  readonly triangles: Triangle[];
  readonly loops: Point2[][];
  readonly opacity: number;
}

export interface Caps {
  readonly caps: Cap[];
  readonly paths: SectionPath[];
  readonly hatches: SectionPath[];
}

/**
 * 🧢️ The cut faces of a camera on the removed side: a solid poché, or a blank face that covers the surfaces (when the
 * drawing has fills) with its hatch lines on top. A piece narrower than `thin` cannot show hatch lines and is solid.
 */
export async function viewCaps({ camera, width, height, drawing, section, slices }: View, faces: readonly CutFace[], spacing: number, thin: number, blank: string): Promise<Caps> {
  const found: Caps = { caps: [], paths: [], hatches: [] };
  if (!section || !faces.length || !seesSection(camera, section)) return found;
  const matrix = viewProjection(camera);
  const project = (point: SectionPoint) => transform(matrix, point[0], point[1], point[2]);
  const surfaced = drawing.fill !== false && drawing.fillOpacity !== 0;
  const inks = new Map<string, SectionPath>();
  for (const face of faces) {
    if (slices.due()) await slices.pause();
    const { target, ink, opacity } = face;
    if (!face.shown || !face.regions.length) continue;
    const triangles: Triangle[] = [];
    for (const triangle of face.triangles) {
      if (slices.due()) await slices.pause();
      const polygon = clipTriangle(triangle.map(project) as [ClipPoint, ClipPoint, ClipPoint]).map((point) => projectPoint(point, width, height));
      for (let index = 1; index + 1 < polygon.length; index++) triangles.push([polygon[0]!, polygon[index]!, polygon[index + 1]!]);
    }
    const regions: Point2[][][] = [];
    for (const region of face.regions) {
      const contours: Point2[][] = [];
      for (const loop of region) {
        if (slices.due()) await slices.pause();
        const polygon = clipDepthPolygon(loop.map(project));
        if (polygon.length >= 3) contours.push(polygon.map(point => {
          const [x, y] = projectPoint(point, width, height);
          return [x, y];
        }));
      }
      if (contours.length) regions.push(contours);
    }
    if (!regions.length) continue;
    found.caps.push({ triangles, loops: regions.flat(), opacity });
    for (let loops of regions) {
      const angles = HATCH_ANGLES[section.hatch];
      if (angles.length) {
        const narrow: Point2[][] = [], wide: Point2[][] = [];
        for (const piece of sectionPieces(loops)) (piece.width < thin ? narrow : wide).push(...piece.loops.map((index) => loops[index]!));
        if (narrow.length) found.paths.push({ target, paint: { color: ink, opacity }, loops: narrow });
        loops = wide;
      }
      if (!loops.length) continue;
      if (section.hatch === "solid" || surfaced) found.paths.push({ target, paint: { color: section.hatch === "solid" ? ink : blank, opacity }, loops });
      for (const angle of angles) {
        const segments = await slices.drain(hatchSection(loops, spacing, angle, [-width / 2, -height / 2, width / 2, height / 2]));
        if (!segments.length) continue;
        const style = `${target}|${ink}|${opacity}`;
        let path = inks.get(style);
        if (!path) {
          inks.set(style, (path = { target, paint: { color: ink, opacity }, loops: [] }));
          found.hatches.push(path);
        }
        for (const segment of segments) path.loops.push(segment as Point2[]);
      }
    }
  }
  return found;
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

/** 🕸️ Walks the adjacency of one body: its line candidates and the edges where paint may change. */
function bodyEdges({ topology, faces: members }: Body, faces: Faces, section: DrawingModel["section"], angle: number, analytic: boolean, edge: number, facing: Float64Array): { line?: number; boundary: boolean } {
  let target = Infinity, first: number | undefined, differs = false, painted = false, along = section !== undefined;
  const incident = topology.incidence(edge);
  for (let index = 0; index < incident; index++) {
    const local = topology.faceAt(edge, index), face = members[local]!;
    along &&= section!.crossed[face] === 1;
    facing[local] = faces.facing[face]!;
    const paint = faces.paint[face]!;
    if (first === undefined) first = paint;
    else differs ||= paint !== first;
    painted ||= paint !== ABSENT;
    if (faces.target[face] !== ABSENT) target = Math.min(target, faces.target[face]!);
  }
  if (target === Infinity) return { boundary: false };
  const silhouette = topology.isSilhouette(edge, facing);
  const line = analytic ? silhouette && incident > 1 && !topology.isCrease(edge, angle) : silhouette || topology.isBoundary(edge) || topology.isCrease(edge, angle);
  const clipping = line && along && topology.points(edge).every((point) => Math.abs(section!.frame.distance(point)) <= 4 * section!.tolerance);
  return { line: line && !clipping ? target : undefined, boundary: painted && (incident < 2 || silhouette || differs) };
}

/**
 * 🖊️ Candidates, visibility classification and cleanup; every edge is classified once, for its lines and as a region
 * boundary. Cut faces occlude, and cut contours are section lines that nothing hides.
 */
export async function viewLines(view: View, faces: Faces, caps: readonly Cap[], cuts: readonly CutFace[], shown: Record<LineClass, boolean>, outlined: boolean, fills: boolean): Promise<{ chains: Record<LineClass, Chain[][]>; boundaries: Boundary[] }> {
  const { model, primitives, layers, camera, width, height, drawing, breps, slices } = view;
  const matrix = viewProjection(camera);
  const drawn = shown.visible || shown.hidden || shown.outline;
  const angle = drawing.creaseAngle ?? 30;
  const boundaries: Boundary[] = [...faces.cuts];
  const occluders = new Occluders(width, height, Math.ceil(faces.outlines.length / 9));
  const { outlines } = faces;
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    const from = faces.starts[face]!, end = faces.starts[face + 1]!;
    if (from === end || faces.paints[faces.paint[face]!]!.opacity < 1) continue;
    for (let at = from + 3; at + 3 < end; at += 3) {
      occluders.addCorners(outlines[from]!, outlines[from + 1]!, outlines[from + 2]!, outlines[at]!, outlines[at + 1]!, outlines[at + 2]!, outlines[at + 3]!, outlines[at + 4]!, outlines[at + 5]!);
    }
  }
  let nearest = Infinity, farthest = -Infinity;
  for (let at = 2; (fills || caps.length) && at < outlines.length; at += 3) {
    if (slices.due()) await slices.pause();
    nearest = Math.min(nearest, outlines[at]!);
    farthest = Math.max(farthest, outlines[at]!);
  }
  const margin = 2 * Math.max((farthest - nearest) * DEPTH_TOLERANCE || 0, 1e-12);
  for (const { triangles, opacity } of caps) {
    for (const triangle of triangles) {
      if (slices.due()) await slices.pause();
      if (opacity === 1) occluders.add(triangle.map(([x, y, z]): Point => [x, y, z - margin]) as unknown as Triangle);
    }
  }
  await slices.drain(occluders.prepare());
  for (const { loops } of fills ? caps : []) {
    for (const loop of loops) {
      if (slices.due()) await slices.pause();
      for (let index = 0; index < loop.length; index++) boundaries.push([[...loop[index]!, 0], [...loop[(index + 1) % loop.length]!, 0], true]);
    }
  }
  const cleanup = new Cleanup({ healingLength: HEALING_LENGTH, minimumExtent: view.fragmentExtent, hidden: shown.hidden });
  const clip = (point: Vector) => transform(matrix, point[0], point[1], point[2]);
  /** 🔎️ Hands the spans of one edge to `then`, at once when one step finds them, else in a scan that finishes both. */
  const scanned = (edge: readonly [Point, Point], then: (spans: Span[]) => Generator<void, void> | void): Generator<void, void> | void => {
    const spans = occluders.begin(edge);
    return spans ? then(spans) : resumed(then);
  };
  function* resumed(then: (spans: Span[]) => Generator<void, void> | void): Generator<void, void> {
    let spans: Span[] | undefined;
    do {
      yield;
      spans = occluders.resume();
    } while (!spans);
    const rest = then(spans);
    if (rest) yield* rest;
  }
  /** 🧱️ Keeps a segment as a region boundary; one whose line is not `seen` only unless surfaces hide all of it. */
  const bound = (from: Point, to: Point, junction: boolean, seen: boolean): Generator<void, void> | void => {
    if (seen) {
      boundaries.push([from, to, junction]);
      return;
    }
    return scanned([[from[0], from[1], from[2] - margin], [to[0], to[1], to[2] - margin]], (spans) => {
      if (!spans.every((span) => span.hidden)) boundaries.push([from, to, junction]);
    });
  };
  /** 🖍️ Inserts the spans of a line whose visible parts are split into outlines and the rest. */
  function* outline(from: Point, to: Point, target: number, spans: Span[]): Generator<void, boolean> {
    let seen = false;
    for (const { range: [start, end], hidden } of spans) {
      seen ||= !hidden;
      const at = (t: number): Point => [from[0] + t * (to[0] - from[0]), from[1] + t * (to[1] - from[1]), from[2] + t * (to[2] - from[2])];
      const part = [at(start), at(end)] as const;
      if (hidden) {
        cleanup.insertEnds(part[0][0], part[0][1], part[1][0], part[1][1], "hidden", target);
        continue;
      }
      const split = yield* classifyOutline(occluders, part);
      const along = (t: number): Point => [part[0][0] + t * (part[1][0] - part[0][0]), part[0][1] + t * (part[1][1] - part[0][1]), 0];
      const insert = (start: Point, end: Point, lineClass: LineClass) => cleanup.insertEnds(start[0], start[1], end[0], end[1], lineClass, target);
      for (const [x, y] of split.outline) insert(along(x), along(y), "outline");
      for (const [x, y] of split.rest) insert(along(x), along(y), "visible");
    }
    return seen;
  }
  /** 🚧️ Projects one segment, inserts its classified spans if it is a line of `target`, and keeps it as a region boundary unless surfaces hide all of it; the scan it may return finishes that. */
  const classify = (a: ClipPoint, b: ClipPoint, target: number | undefined, bounds: boolean, junction = false): Generator<void, void> | void => {
    const segment = clipEdge([a, b]);
    if (!segment) return;
    const from = projectPoint(segment[0], width, height), to = projectPoint(segment[1], width, height);
    if (!(Number.isFinite(from[0]) && Number.isFinite(from[1]) && Number.isFinite(from[2]) && Number.isFinite(to[0]) && Number.isFinite(to[1]) && Number.isFinite(to[2]))) return;
    if (from[0] === to[0] && from[1] === to[1]) return;
    if (target === undefined) return bounds ? bound(from, to, junction, false) : undefined;
    return scanned([from, to], (spans) => {
      if (outlined) {
        return (function* () {
          const seen = yield* outline(from, to, target, spans);
          const rest = bounds ? bound(from, to, junction, seen) : undefined;
          if (rest) yield* rest;
        })();
      }
      const x = to[0] - from[0], y = to[1] - from[1];
      let seen = false;
      for (const { range: [start, end], hidden } of spans) {
        seen ||= !hidden;
        cleanup.insertEnds(from[0] + start * x, from[1] + start * y, from[0] + end * x, from[1] + end * y, hidden ? "hidden" : "visible", target);
      }
      return bounds ? bound(from, to, junction, seen) : undefined;
    });
  };
  /** 🚰️ Classifies one segment to the end, in slices. */
  const classified = async (a: ClipPoint, b: ClipPoint, target: number) => {
    const rest = classify(a, b, target, false);
    if (rest) await slices.drain(rest);
  };
  const lines = drawn && drawing.intersectionLines !== false;
  const contacts = fills || lines ? await surfaceContacts(model, slices) : [];
  const certified = new Set(breps?.map(({ source }) => source));
  const analytic = certified.size ? primitives.map(({ object }) => {
    for (let ancestor: THREE.Object3D | null = object; ancestor; ancestor = ancestor.parent) {
      if (certified.has(ancestor)) return true;
    }
    return false;
  }) : [];
  const edges = function* (): Generator<void, void> {
    const facing = new Float64Array(model.bodies.reduce((most, body) => Math.max(most, body.faces.length), 0));
    for (const body of model.bodies) {
      const sourceFace = body.faces[0];
      const certifiedBody = sourceFace !== undefined && analytic[model.slots[sourceFace]!] === true;
      for (let edge = 0; edge < body.topology.edges; edge++) {
        if (slices.due()) yield;
        const found = bodyEdges(body, faces, model.section, angle, certifiedBody, edge, facing);
        const line = drawn ? found.line : undefined;
        const bounds = fills && found.boundary;
        if (line === undefined && !bounds) continue;
        const [a, b] = body.topology.points(edge);
        const rest = classify(clip(a), clip(b), line, bounds);
        if (rest) yield* rest;
      }
    }
    for (const { points, triangles: [a, b] } of contacts) {
      if (slices.due()) yield;
      if (faces.target[a] === ABSENT || faces.target[b] === ABSENT) continue;
      const rest = classify(clip(points[0]), clip(points[1]), lines ? faces.target[a]! : undefined, fills, true);
      if (rest) yield* rest;
    }
  };
  await slices.drain(edges());
  const cameraSeesCut = view.section && cuts.length > 0 && seesSection(camera, view.section);
  const cutLines = shown.section || (shown.hidden && !cameraSeesCut) ? cuts : [];
  for (const { target, lines, shown: materialShown } of cutLines) {
    if (!materialShown) continue;
    for (const [a, b] of lines) {
      if (slices.due()) await slices.pause();
      const segment = clipEdge([clip(a), clip(b)]);
      if (!segment) continue;
      const from = projectPoint(segment[0], width, height), to = projectPoint(segment[1], width, height);
      if (cameraSeesCut) {
        cleanup.insertEnds(from[0], from[1], to[0], to[1], "section", target);
        continue;
      }
      const dx = to[0] - from[0], dy = to[1] - from[1];
      if (!dx && !dy) continue;
      const scan = scanned([from, to], function* (spans) {
        for (const { range: [start, end], hidden } of spans) {
          if (slices.due()) yield;
          if (hidden ? shown.hidden : shown.section) cleanup.insertEnds(
            from[0] + start * dx, from[1] + start * dy, from[0] + end * dx, from[1] + end * dy,
            hidden ? "hidden" : "section", target,
          );
        }
      });
      if (scan) await slices.drain(scan);
    }
  }
  const chains: Record<LineClass, Chain[][]> = { section: layers.targets.map(() => []), hidden: layers.targets.map(() => []), visible: layers.targets.map(() => []), outline: layers.targets.map(() => []) };
  for (const { points, slot } of drawn ? model.lines : []) {
    if (slices.due()) await slices.pause();
    const placement = layers.place(primitives[slot]!.layer);
    if (placement) await classified(clip(points[0]), clip(points[1]), placement.target);
  }
  for (const brep of drawn ? breps ?? [] : []) {
    const worldMatrix = brep.matrixWorld();
    const placed = new THREE.Matrix4().fromArray(matrix).multiply(new THREE.Matrix4().fromArray(worldMatrix)).toArray();
    const section = view.section;
    const sectioned = model.section;
    const halfSpace = section && sectioned ? {
      tolerance: sectioned.tolerance,
      evaluate: (point: ClipPoint) => {
        const [x, y, z, w] = transform(worldMatrix, ...point);
        const [nx, ny, nz] = sectioned.frame.normal;
        return nx * (x - section.origin[0] * w) + ny * (y - section.origin[1] * w) + nz * (z - section.origin[2] * w);
      },
    } : undefined;
    for (const { id, curve, layer, periodicSeam } of brep.payload.edges) {
      if (periodicSeam) continue;
      const placement = layers.place(layer ?? "");
      if (!placement) continue;
      const sampler = new Sampler(curve, ([x, y, z, w]) => [...transform(placed, x!, y!, z!, w!)], [width, height], BREP_TOLERANCE, BREP_BUDGET, halfSpace);
      for (;;) {
        await slices.tick();
        const step = sampler.step();
        if (step.kind === "done") break;
        if (step.kind === "fault") throw new Error(`Icon SVG BRep edge ${id}: ${step.reason}`);
        if (step.kind === "segment") {
          const [a, b] = step.segment;
          await classified(transform(placed, ...a), transform(placed, ...b), placement.target);
        }
      }
    }
  }
  for (;;) {
    const step = cleanup.step();
    if (step.kind === "complete") break;
    if (step.kind !== "polyline") {
      if (slices.spent()) await slices.pause();
      continue;
    }
    if (slices.due()) await slices.pause();
    const { class: lineClass, source, points, closed } = step.polyline;
    if (lineClass === "section" || shown[lineClass]) chains[lineClass][source]!.push({ points, closed });
  }
  return { chains, boundaries };
}

/** 🗺️ The exact visible regions, one path per paint, transparent sheets above from far to near. */
export async function viewFills({ width, height, slices }: View, faces: Faces, boundaries: readonly Boundary[], acrossTargets: boolean): Promise<FillPath[]> {
  const regions = new Regions(width, height, Math.ceil(faces.outlines.length / 9));
  regions.back(faces.paints.map(({ target, color, opacity }) => (opacity < 1 ? undefined : { target, color: Number.parseInt(color.slice(1), 16) })), acrossTargets);
  const { starts, outlines } = faces;
  const translucent = faces.paints.map(({ opacity }) => opacity < 1);
  for (let face = 0; face + 1 < starts.length; face++) {
    if (slices.due()) await slices.pause();
    const from = starts[face]!, end = starts[face + 1]!, paint = faces.paint[face]!;
    for (let at = from + 3; at + 3 < end; at += 3) {
      regions.addCorners(outlines[from]!, outlines[from + 1]!, outlines[from + 2]!, outlines[at]!, outlines[at + 1]!, outlines[at + 2]!, outlines[at + 3]!, outlines[at + 4]!, outlines[at + 5]!, paint, translucent[paint]!);
    }
  }
  for (const [from, to, junction] of boundaries) {
    if (slices.due()) await slices.pause();
    regions.addBoundary([from, to], junction);
  }
  for (;;) {
    const step = regions.step();
    if (step.state !== "finished") {
      if (slices.spent()) await slices.pause();
      continue;
    }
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
    const backings = step.backings.map(({ target, color, loops }): FillPath => ({ target, paint: { color: `#${color.toString(16).padStart(6, "0")}`, opacity: 1 }, depth: -1, loops }));
    return [...backings, ...paths.values()];
  }
}

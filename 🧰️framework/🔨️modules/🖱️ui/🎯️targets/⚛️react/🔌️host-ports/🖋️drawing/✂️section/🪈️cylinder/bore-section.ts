/** 🕳️ Plane sections of a rectangular stock with a certified through bore. */
import { Vector3, type Matrix4 } from "three";
import { triangulateSectionLoops, type SectionBody, type SectionPoint, type SectionSegment } from "../../../✂️section-cut/🟦️.ts";
import { ellipseArc, planeCoordinates, sampleDiskCap, type SectionView } from "../📐️conic/🟦️.ts";

type Axis = 0 | 1 | 2;
type LocalPoint = [number, number, number];

export interface BoxBore {
  readonly min: SectionPoint;
  readonly max: SectionPoint;
  readonly axis: Axis;
  readonly center: SectionPoint;
  readonly radius: number;
  readonly termination?: { readonly level: number; readonly open: "lower" | "upper" };
}

const certified = new WeakSet<BoxBore>();

/** 🔏️ Binds a through bore to its certified generated solid. */
export function registerBoxBore(bore: BoxBore): BoxBore {
  certified.add(bore);
  return bore;
}

/** 🪵 Checks whether the renderer received the bore from the closed shell generator. */
export function isCertifiedBoxBore(bore: BoxBore): boolean {
  return certified.has(bore);
}

function sectionPolygon(bore: BoxBore, distance: (point: LocalPoint) => number, tolerance: number): LocalPoint[] {
  const vertices = Array.from({ length: 8 }, (_, code): LocalPoint => [
    (code & 1 ? bore.max : bore.min)[0], (code & 2 ? bore.max : bore.min)[1], (code & 4 ? bore.max : bore.min)[2],
  ]);
  const heights = vertices.map(distance), points: LocalPoint[] = [];
  for (const [index, vertex] of vertices.entries()) {
    const height = heights[index]!;
    if (Math.abs(height) <= tolerance) {
      points.push(vertex);
      continue;
    }
    for (const bit of [1, 2, 4]) {
      if (index & bit) continue;
      const end = vertices[index | bit]!, other = heights[index | bit]!;
      if (Math.abs(other) <= tolerance || Math.sign(height) === Math.sign(other)) continue;
      const fraction = height / (height - other);
      points.push([vertex[0] + (end[0] - vertex[0]) * fraction, vertex[1] + (end[1] - vertex[1]) * fraction, vertex[2] + (end[2] - vertex[2]) * fraction]);
    }
  }
  return points;
}

function clipBoreSide(points: readonly LocalPoint[], side: (point: LocalPoint) => number): LocalPoint[] {
  const result: LocalPoint[] = [];
  for (const [index, first] of points.entries()) {
    const next = points[(index + 1) % points.length]!, a = side(first), b = side(next);
    if (a >= 0) result.push(first);
    if ((a < 0 && b > 0) || (a > 0 && b < 0)) {
      const t = a / (a - b);
      result.push([first[0] + (next[0] - first[0]) * t, first[1] + (next[1] - first[1]) * t, first[2] + (next[2] - first[2]) * t]);
    }
  }
  return result;
}

function blindNotch(lower: number, upper: number, floor: number, open: "lower" | "upper", left: number, right: number, halfWidth: number): readonly [number, number][] {
  return open === "upper"
    ? [[left, lower], [right, lower], [right, upper], [halfWidth, upper], [halfWidth, floor],
      [-halfWidth, floor], [-halfWidth, upper], [left, upper]]
    : [[left, lower], [-halfWidth, lower], [-halfWidth, floor], [halfWidth, floor],
      [halfWidth, lower], [right, lower], [right, upper], [left, upper]];
}

async function clippedBoreLoops(
  view: SectionView, projection: Matrix4, polygon: readonly SectionPoint[],
  coordinates: (point: SectionPoint) => readonly [number, number],
  centre: Vector3, u: Vector3, v: Vector3, axialInside: (x: number, y: number) => boolean, tolerance: number,
  floor?: { x: number; y: number; offset: number },
): Promise<SectionPoint[][] | undefined> {
  const edges: SectionPoint[][] = [];
  const intersections: { angle: number; point: SectionPoint }[] = [];
  for (const [index, first] of polygon.entries()) {
    const next = polygon[(index + 1) % polygon.length]!;
    const [x, y] = coordinates(first), [endX, endY] = coordinates(next);
    const dx = endX - x, dy = endY - y, length = Math.hypot(dx, dy);
    if (!(length > tolerance) || !Number.isFinite(length)) return;
    const tx = dx / length, ty = dy / length;
    const projection = -(x * tx + y * ty), offset = x * ty - y * tx;
    const segments = [{ distance: 0, point: first }];
    if (Math.abs(Math.abs(offset) - 1) <= tolerance) {
      if (projection > -tolerance && projection < length + tolerance) return;
    } else if (Math.abs(offset) < 1) {
      const radius = Math.sqrt((1 - offset) * (1 + offset));
      for (const distance of [projection - radius, projection + radius]) {
        if (Math.abs(distance) <= tolerance || Math.abs(distance - length) <= tolerance) return;
        if (!(distance > 0 && distance < length)) continue;
        const sx = x + distance * tx, sy = y + distance * ty;
        if (!axialInside(sx, sy)) continue;
        const point = new Vector3(...first).lerp(new Vector3(...next), distance / length).toArray();
        segments.push({ distance, point });
        intersections.push({ angle: Math.atan2(sy, sx), point });
      }
    }
    segments.push({ distance: length, point: next });
    for (const [index, start] of segments.slice(0, -1).entries()) {
      const end = segments[index + 1]!, mid = (start.distance + end.distance) / 2;
      const sx = x + mid * tx, sy = y + mid * ty;
      if (Math.hypot(sx, sy) > 1 || !axialInside(sx, sy)) edges.push([start.point, end.point]);
    }
  }
  const floorPoints: SectionPoint[] = [];
  if (floor) {
    const magnitude = Math.hypot(floor.x, floor.y);
    const offset = floor.offset / magnitude;
    if (!Number.isFinite(offset) || Math.abs(Math.abs(offset) - 1) <= tolerance) return;
    if (Math.abs(offset) < 1) {
      const px = floor.x / magnitude, py = floor.y / magnitude;
      const half = Math.sqrt((1 - offset) * (1 + offset));
      for (const sign of [-1, 1]) {
        const x = offset * px - sign * half * py, y = offset * py + sign * half * px;
        const point = centre.clone().addScaledVector(u, x).addScaledVector(v, y).toArray();
        floorPoints.push(point);
        intersections.push({ angle: Math.atan2(y, x), point });
      }
    }
  }
  if (intersections.length < 2 || intersections.length % 2) return;
  intersections.sort((a, b) => a.angle - b.angle);
  const direction = u.clone().cross(v).dot(new Vector3(...view.model.section!.frame.normal));
  if (!direction || !Number.isFinite(direction)) return;
  for (const [index, a] of intersections.entries()) {
    const b = intersections[(index + 1) % intersections.length]!;
    const end = b.angle + (index === intersections.length - 1 ? 2 * Math.PI : 0);
    if (end - a.angle <= tolerance) return;
    const midpoint = (a.angle + end) / 2;
    if (!axialInside(Math.cos(midpoint), Math.sin(midpoint))) continue;
    const reverse = direction > 0;
    const arc = await ellipseArc(view, projection, centre, u, v, reverse ? end : a.angle, reverse ? a.angle : end);
    if (!arc) return;
    arc[0] = reverse ? b.point : a.point;
    arc[arc.length - 1] = reverse ? a.point : b.point;
    edges.push(arc);
  }
  if (floorPoints.length) {
    const starts = floorPoints.filter(point => !edges.some(edge => edge[0] === point));
    const ends = floorPoints.filter(point => !edges.some(edge => edge[edge.length - 1] === point));
    if (starts.length !== 1 || ends.length !== 1 || starts[0] === ends[0]) return;
    edges.push([starts[0]!, ends[0]!]);
  }
  const outgoing = new Map<SectionPoint, SectionPoint[]>(), incoming = new Set<SectionPoint>();
  for (const edge of edges) {
    const start = edge[0]!, end = edge[edge.length - 1]!;
    if (outgoing.has(start) || incoming.has(end)) return;
    outgoing.set(start, edge);
    incoming.add(end);
  }
  const loops: SectionPoint[][] = [];
  while (outgoing.size) {
    const start = outgoing.keys().next().value!;
    let next = start;
    const loop: SectionPoint[] = [];
    do {
      const edge = outgoing.get(next);
      if (!edge) return;
      outgoing.delete(next);
      loop.push(...edge.slice(0, -1));
      next = edge[edge.length - 1]!;
    } while (next !== start);
    if (loop.length < 3) return;
    loops.push(loop);
  }
  return loops;
}

/** ✂️ Reconstructs axial and elliptic bore sections at drawing precision. */
export async function boreSection(view: SectionView, projection: Matrix4, seed: SectionBody, bore: BoxBore, world: Matrix4): Promise<SectionBody | undefined> {
  const plane = view.section, cut = view.model.section;
  if (!plane || !cut) return;
  const { axis, center, radius, min, max, termination } = bore;
  const [u, v] = ([0, 1, 2] as const).filter(index => index !== axis) as [Axis, Axis];
  const normal = new Vector3(...cut.frame.normal), origin = new Vector3(...plane.origin);
  const localOrigin = new Vector3().setFromMatrixPosition(world);
  const depth = normal.dot(origin.sub(localOrigin));
  const gradient = [0, 1, 2].map(index => normal.dot(new Vector3().setFromMatrixColumn(world, index)));
  const tolerance = cut.tolerance, scale = Math.hypot(...gradient);
  if (!(scale > 0) || !Number.isFinite(depth) || !Number.isFinite(scale)) return;
  const points = sectionPolygon(bore, point => normal.dot(new Vector3(...point).applyMatrix4(world).sub(localOrigin)) - depth, tolerance);
  if (points.length < 3) return;
  const place = (point: SectionPoint): SectionPoint => new Vector3(...point).applyMatrix4(world).toArray();
  const centre = points.reduce((sum, point) => sum.add(new Vector3(...place(point))), new Vector3()).divideScalar(points.length);
  const towards = new Vector3(...cut.frame.u), across = new Vector3(...cut.frame.v);
  const angle = (point: LocalPoint) => {
    const delta = new Vector3(...place(point)).sub(centre);
    return Math.atan2(delta.dot(across), delta.dot(towards));
  };
  points.sort((a, b) => angle(a) - angle(b));
  let loops = [points.map(place)];
  const axial = gradient[axis]!, radialU = gradient[u]!, radialV = gradient[v]!;
  const offset = depth - radialU * center[u] - radialV * center[v];
  const localTolerance = tolerance / scale + 64 * Number.EPSILON * Math.max(...max.map((value, index) => value - min[index]!));
  if (Math.abs(axial) <= 64 * Number.EPSILON * scale) {
    const radial = Math.hypot(radialU, radialV);
    const height = offset / radial;
    if (Math.abs(Math.abs(height) - radius) <= localTolerance) return;
    if (Math.abs(height) < radius) {
      const halfWidth = Math.sqrt((radius - height) * (radius + height));
      const across = (point: LocalPoint) => (-radialV * (point[u] - center[u]) + radialU * (point[v] - center[v])) / radial;
      if (termination) {
        const limits = points.map(across);
        const left = Math.min(...limits), right = Math.max(...limits);
        if (!(left < -halfWidth - localTolerance && right > halfWidth + localTolerance)) return;
        const notch = blindNotch(min[axis], max[axis], termination.level, termination.open, left, right, halfWidth);
        const boundary = notch.map(([side, level]) => {
          const point: LocalPoint = [...center];
          point[axis] = level;
          point[u] += (radialU * height - radialV * side) / radial;
          point[v] += (radialV * height + radialU * side) / radial;
          return place(point);
        });
        const a = new Vector3(...boundary[1]!).sub(new Vector3(...boundary[0]!));
        const b = new Vector3(...boundary.at(-1)!).sub(new Vector3(...boundary[0]!));
        if (a.cross(b).dot(normal) < 0) boundary.reverse();
        loops = [boundary];
      } else {
        loops = [clipBoreSide(points, point => across(point) - halfWidth), clipBoreSide(points, point => -across(point) - halfWidth)]
          .filter(loop => loop.length >= 3).map(loop => loop.map(place));
      }
    }
  } else {
    const height = offset / axial, reach = radius * Math.hypot(radialU, radialV) / Math.abs(axial);
    if (!Number.isFinite(height) || !Number.isFinite(reach)) return;
    const lower = termination?.open === "upper" ? termination.level : min[axis];
    const upper = termination?.open === "lower" ? termination.level : max[axis];
    if (!(height + reach < lower - localTolerance || height - reach > upper + localTolerance)) {
      const ellipseOrigin: LocalPoint = [...center];
      ellipseOrigin[axis] = height;
      const x = new Vector3().setFromMatrixColumn(world, u).multiplyScalar(radius)
        .addScaledVector(new Vector3().setFromMatrixColumn(world, axis), -radialU * radius / axial);
      const y = new Vector3().setFromMatrixColumn(world, v).multiplyScalar(radius)
        .addScaledVector(new Vector3().setFromMatrixColumn(world, axis), -radialV * radius / axial);
      const worldCentre = new Vector3(...place(ellipseOrigin));
      if (height - reach > lower + localTolerance && height + reach < upper - localTolerance) {
        const hole = await sampleDiskCap(view, projection, seed, worldCentre, x, y, { min: -1, max: 1, midpoint: [0, 0] });
        if (!hole?.loops[0]) return;
        loops.push([...hole.loops[0]].reverse());
      } else {
        const coordinates = planeCoordinates(worldCentre, x, y);
        if (!coordinates) return;
        const levelX = -radius * radialU / axial, levelY = -radius * radialV / axial;
        const clipped = await clippedBoreLoops(view, projection, loops[0]!, coordinates, worldCentre, x, y, (s, t) => {
          const level = height + levelX * s + levelY * t;
          return level >= lower - localTolerance && level <= upper + localTolerance;
        }, localTolerance / radius, termination && { x: levelX, y: levelY, offset: termination.level - height });
        if (!clipped) return;
        loops = clipped;
      }
    }
  }
  const lines = loops.flatMap(loop => loop.map((point, index): SectionSegment => [point, loop[(index + 1) % loop.length]!]));
  const triangles = await view.slices.drain(triangulateSectionLoops(cut.frame, tolerance, lines));
  if (!triangles.length) return;
  return { ...seed, loops, lines, triangles };
}

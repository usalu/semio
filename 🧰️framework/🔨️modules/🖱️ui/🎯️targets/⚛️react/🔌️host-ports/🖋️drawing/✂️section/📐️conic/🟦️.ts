/** 📐️ Screen-bounded sampling and matching for sections of analytic disks. */
import { Vector3, Vector4, type Matrix4 } from "three";
import type { SectionBody, SectionPoint, SectionSegment, SectionTriangle } from "../../../✂️section-cut/🟦️.ts";
import type { View } from "../../🔭️view/🟦️.ts";

export const MAX_SIDES = 1024;
export const PIXEL_ERROR = 0.05;
const TURN = 2 * Math.PI;
export type SectionView = Pick<View, "breps" | "camera" | "height" | "model" | "primitives" | "section" | "slices" | "width">;
export type CutModelBody = NonNullable<SectionView["model"]["section"]>["bodies"][number];

function bandMinimum(a: number, b: number, band: DiskBand): number {
  const amplitude = Math.hypot(a, b);
  if (!amplitude) return 0;
  const at = Math.max(band.min, Math.min(band.max, -a / amplitude));
  return a * at - Math.abs(b) * Math.sqrt(Math.max(0, 1 - at * at));
}

function sideCount(projection: Matrix4, width: number, height: number, centre: Vector3, u: Vector3, v: Vector3, band: DiskBand): number | undefined {
  const c = new Vector4(...centre.toArray(), 1).applyMatrix4(projection);
  const a = new Vector4(...u.toArray(), 0).applyMatrix4(projection);
  const b = new Vector4(...v.toArray(), 0).applyMatrix4(projection);
  const changeW = Math.hypot(a.w, b.w), minimumW = c.w + bandMinimum(a.w, b.w, band);
  if (!(minimumW > 0) || c.z + c.w + bandMinimum(a.z + a.w, b.z + b.w, band) <= 0) return;
  const axisBound = (offset: number, amplitude: number) => {
    const scale = changeW / minimumW;
    return (amplitude * (1 + 2 * scale) + (Math.abs(offset) + amplitude) * (scale + 2 * scale * scale)) / minimumW;
  };
  const bound = Math.hypot(width / 2 * axisBound(c.x, Math.hypot(a.x, b.x)), height / 2 * axisBound(c.y, Math.hypot(a.y, b.y)));
  const sides = Math.max(12, Math.ceil(TURN * Math.sqrt(bound / (8 * PIXEL_ERROR))));
  return Number.isSafeInteger(sides) ? sides : undefined;
}

export interface DiskBand {
  readonly min: number;
  readonly max: number;
  readonly midpoint: readonly [number, number];
}

/** 📐️ Resolves coordinates in a possibly sheared plane basis. */
export function planeCoordinates(centre: Vector3, u: Vector3, v: Vector3): ((point: SectionPoint) => readonly [number, number]) | undefined {
  const uu = u.dot(u), vv = v.dot(v), uv = u.dot(v), determinant = uu * vv - uv * uv;
  if (!(determinant > uu * vv * 1e-14)) return;
  const radial = new Vector3();
  return (point) => {
    radial.set(...point).sub(centre);
    const x = radial.dot(u), y = radial.dot(v);
    return [(x * vv - y * uv) / determinant, (y * uu - x * uv) / determinant];
  };
}

export function matchingLoop(loop: readonly SectionPoint[], centre: Vector3, u: Vector3, v: Vector3, midpoint: readonly [number, number], matches: (s: number, t: number) => boolean): boolean {
  const coordinates = planeCoordinates(centre, u, v);
  return coordinates !== undefined && matchingWinding(loop, coordinates, midpoint, matches);
}

export function matchingWinding(loop: readonly SectionPoint[], coordinates: (point: SectionPoint) => readonly [number, number], midpoint: readonly [number, number], matches: (s: number, t: number) => boolean, requireMonotone = true): boolean {
  let direction = 0, turning = 0, prior: [number, number] | undefined;
  for (const point of [...loop, loop[0]!]) {
    const [s, t] = coordinates(point);
    if (!matches(s, t)) return false;
    const current: [number, number] = [s - midpoint[0], t - midpoint[1]];
    if (prior) {
      const angle = Math.atan2(prior[0] * current[1] - prior[1] * current[0], prior[0] * current[0] + prior[1] * current[1]);
      if (Math.abs(angle) > 1e-8) {
        if (requireMonotone && direction && direction !== Math.sign(angle)) return false;
        direction = Math.sign(angle);
        turning += angle;
      }
    }
    prior = current;
  }
  return Math.abs(Math.abs(turning) - TURN) < 1e-6;
}

function matchesBand(band: DiskBand, s: number, t: number): boolean {
  const radius = Math.hypot(s, t);
  const nearEnd = (band.min > -1 && Math.abs(s - band.min) < 1e-5) || (band.max < 1 && Math.abs(s - band.max) < 1e-5);
  return radius <= 1 + 1e-5 && (nearEnd || radius >= 0.49) && s >= band.min - 1e-5 && s <= band.max + 1e-5;
}

export async function makeCap(body: SectionBody, points: SectionPoint[], centre: SectionPoint, slices: SectionView["slices"]): Promise<SectionBody> {
  const lines: SectionSegment[] = [], triangles: SectionTriangle[] = [];
  for (const [index, first] of points.entries()) {
    if (slices.due()) await slices.pause();
    const next = points[(index + 1) % points.length]!;
    lines.push([first, next]);
    triangles.push([centre, first, next]);
  }
  return { ...body, loops: [points], lines, triangles };
}

async function boundaryPoints(centre: Vector3, u: Vector3, v: Vector3, band: DiskBand, sides: number, slices: SectionView["slices"]): Promise<SectionPoint[] | undefined> {
  const points: SectionPoint[] = [];
  const append = (angle: number) => points.push(centre.clone().addScaledVector(u, Math.cos(angle)).addScaledVector(v, Math.sin(angle)).toArray());
  if (band.min === -1 && band.max === 1) {
    if (sides > MAX_SIDES) return;
    for (let index = 0; index < sides; index++) {
      if (slices.due()) await slices.pause();
      append(TURN * index / sides);
    }
    return points;
  }
  const start = Math.acos(band.max), end = Math.acos(band.min), width = end - start;
  const steps = Math.max(2, Math.ceil(sides * width / TURN));
  if (2 * steps + 2 > MAX_SIDES) return;
  for (let index = 0; index <= steps; index++) {
    if (slices.due()) await slices.pause();
    append(start + width * index / steps);
  }
  for (let index = end === Math.PI ? 1 : 0; index <= (start === 0 ? steps - 1 : steps); index++) {
    if (slices.due()) await slices.pause();
    append(TURN - end + width * index / steps);
  }
  return points;
}

const fullDisk: DiskBand = { min: -1, max: 1, midpoint: [0, 0] };

/** 💍️ Pairs corresponding samples on an annulus so the cap triangles leave its inner loop open. */
export async function annularCap(view: SectionView, projection: Matrix4, body: CutModelBody, centre: Vector3, u: Vector3, v: Vector3, innerScale: number): Promise<SectionBody | undefined> {
  const count = sideCount(projection, view.width, view.height, centre, u, v, fullDisk);
  if (!count) return;
  const outer = await boundaryPoints(centre, u, v, fullDisk, count, view.slices);
  if (!outer) return;
  const inner = await boundaryPoints(centre, u.clone().multiplyScalar(innerScale), v.clone().multiplyScalar(innerScale), fullDisk, count, view.slices);
  if (!inner) return;
  const normal = new Vector3(...view.model.section!.frame.normal);
  if (u.clone().cross(v).dot(normal) < 0) {
    outer.reverse();
    inner.reverse();
  }
  const lines: SectionSegment[] = [], triangles: SectionTriangle[] = [];
  for (let index = 0; index < outer.length; index++) {
    if (view.slices.due()) await view.slices.pause();
    const next = (index + 1) % outer.length;
    const a = outer[index]!, b = outer[next]!, c = inner[next]!, d = inner[index]!;
    lines.push([a, b], [c, d]);
    triangles.push([a, b, c], [a, c, d]);
  }
  return { ...body, loops: [outer, inner.reverse()], lines, triangles };
}

/** ✂️ Reconstructs a corroborated ellipse or band without retaining the tessellated section edges. */
export async function conicCap(view: SectionView, projection: Matrix4, body: CutModelBody, centre: Vector3, u: Vector3, v: Vector3, band: DiskBand): Promise<SectionBody | undefined> {
  const loop = body.loops[0], cut = view.model.section;
  if (!cut || !loop || loop.length < 3 || loop.length > 4096 || body.loops.length !== 1 || body.open.length) return;
  if (!matchingLoop(loop, centre, u, v, band.midpoint, (s, t) => matchesBand(band, s, t))) return;
  return sampleDiskCap(view, projection, body, centre, u, v, band);
}

/** 💿️ Samples an oriented disk boundary at the view's screen-space tolerance. */
export async function sampleDiskBoundary(view: SectionView, projection: Matrix4, centre: Vector3, u: Vector3, v: Vector3, band: DiskBand): Promise<SectionPoint[] | undefined> {
  const cut = view.model.section;
  if (!cut) return;
  const sides = sideCount(projection, view.width, view.height, centre, u, v, band);
  if (!sides) return;
  const points = await boundaryPoints(centre, u, v, band, sides, view.slices);
  if (points && u.clone().cross(v).dot(new Vector3(...cut.frame.normal)) < 0) points.reverse();
  return points;
}

/** ✂️ Samples and triangulates a verified elliptic section. */
export async function sampleDiskCap(view: SectionView, projection: Matrix4, body: SectionBody, centre: Vector3, u: Vector3, v: Vector3, band: DiskBand): Promise<SectionBody | undefined> {
  const points = await sampleDiskBoundary(view, projection, centre, u, v, band);
  if (!points) return;
  const inside = centre.clone().addScaledVector(u, band.midpoint[0]).addScaledVector(v, band.midpoint[1]).toArray();
  return makeCap(body, points, inside, view.slices);
}

type Quadratic = readonly [Vector4, Vector4, Vector4];

/** 📐️ Samples a positive-weight conic arc using the projected control hull to bound its screen error. */
export async function conicArc(view: SectionView, projection: Matrix4, control: Quadratic): Promise<SectionPoint[] | undefined> {
  const output: SectionPoint[] = [];
  const at = ({ x, y, z, w }: Vector4): SectionPoint => [x / w, y / w, z / w];
  const pending = [control];
  let visited = 0;
  while (pending.length) {
    if (view.slices.due()) await view.slices.pause();
    if (++visited > 2 * MAX_SIDES) return;
    const [a, b, c] = pending.pop()!;
    const clip = [a, b, c].map(point => point.clone().applyMatrix4(projection));
    if (clip.some(point => !(point.w > 0) || !(point.z + point.w > 0))) return;
    const [first, middle, last] = clip.map(({ x, y, w }) => [view.width * x / (2 * w), view.height * y / (2 * w)] as const);
    const dx = last![0] - first![0], dy = last![1] - first![1];
    const mx = middle![0] - first![0], my = middle![1] - first![1];
    const length = dx * dx + dy * dy;
    const t = length ? Math.min(1, Math.max(0, (dx * mx + dy * my) / length)) : 0;
    if (Math.hypot(mx - t * dx, my - t * dy) <= PIXEL_ERROR) {
      output.push(at(a));
    } else {
      const ab = a.clone().lerp(b, 0.5), bc = b.clone().lerp(c, 0.5);
      const centre = ab.clone().lerp(bc, 0.5);
      pending.push([centre, bc, c], [a, ab, centre]);
    }
  }
  output.push(at(control[2]));
  return output;
}

/** 🌓 Samples an oriented ellipse arc with a screen-space error bound. */
export async function ellipseArc(view: SectionView, projection: Matrix4, center: Vector3, u: Vector3, v: Vector3, from: number, to: number): Promise<SectionPoint[] | undefined> {
  const segments = Math.ceil(Math.abs(to - from) / (Math.PI / 2));
  if (!segments) return;
  const points: SectionPoint[] = [];
  const control = (angle: number, weight: number) => new Vector4(
    weight * center.x + Math.cos(angle) * u.x + Math.sin(angle) * v.x,
    weight * center.y + Math.cos(angle) * u.y + Math.sin(angle) * v.y,
    weight * center.z + Math.cos(angle) * u.z + Math.sin(angle) * v.z,
    weight,
  );
  for (let index = 0; index < segments; index++) {
    const a = from + (to - from) * index / segments;
    const b = from + (to - from) * (index + 1) / segments;
    const pointsInArc = await conicArc(view, projection, [control(a, 1), control((a + b) / 2, Math.cos((b - a) / 2)), control(b, 1)]);
    if (!pointsInArc) return;
    if (index) pointsInArc.shift();
    points.push(...pointsInArc);
  }
  return points;
}

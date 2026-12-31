/** 🍩️ Two quartic section loops produced by an axis-parallel plane inside the torus hole. */
import { Vector3, Vector4, type Matrix4 } from "three";
import type { SectionBody, SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import { makeCap, matchingWinding, MAX_SIDES, PIXEL_ERROR, planeCoordinates, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

const TURN = 2 * Math.PI;

interface TubeSection {
  readonly centre: Vector3;
  readonly along: Vector3;
  readonly vertical: Vector3;
  readonly normal: Vector3;
  readonly major: number;
  readonly minor: number;
  readonly distance: number;
}

const position = (radius: number, distance: number) => Math.sqrt((radius + distance) * (radius - distance));

type Motion = readonly [amplitude: number, speed: number, bend: number];

export function projectedBend(view: SectionView, projection: Matrix4, centre: Vector3, along: Vector3, vertical: Vector3) {
  const c = new Vector4(...centre.toArray(), 1).applyMatrix4(projection);
  const u = new Vector4(...along.toArray(), 0).applyMatrix4(projection);
  const v = new Vector4(...vertical.toArray(), 0).applyMatrix4(projection);
  return ([amplitude, slope, bend]: Motion, [height, rise, turn]: Motion): number => {
    const minimumW = c.w - Math.abs(u.w) * amplitude - Math.abs(v.w) * height;
    const near = c.z + c.w - Math.abs(u.z + u.w) * amplitude - Math.abs(v.z + v.w) * height;
    if (!(minimumW > 0) || !(near > 0)) return Infinity;
    const firstW = (Math.abs(u.w) * slope + Math.abs(v.w) * rise) / minimumW;
    const secondW = (Math.abs(u.w) * bend + Math.abs(v.w) * turn) / minimumW;
    const second = (base: number, tangent: number, axial: number) => {
      const n = Math.abs(base) + tangent * amplitude + axial * height;
      const firstN = tangent * slope + axial * rise, secondN = tangent * bend + axial * turn;
      return (secondN + 2 * firstN * firstW + n * (secondW + 2 * firstW ** 2)) / minimumW;
    };
    return Math.hypot(view.width / 2 * second(c.x, Math.abs(u.x), Math.abs(v.x)), view.height / 2 * second(c.y, Math.abs(u.y), Math.abs(v.y)));
  };
}

function samples(view: SectionView, projection: Matrix4, section: TubeSection, sign: number): number | undefined {
  const { centre, along, vertical, major, minor, distance } = section;
  const min = position(major - minor, distance), max = position(major + minor, distance);
  const amplitude = (max - min) / 2;
  const slope = minor * (major + minor) / min;
  const bend = slope + (minor * distance / min) ** 2 / min;
  const midpoint = centre.clone().addScaledVector(along, sign * (min + max) / 2);
  const error = projectedBend(view, projection, midpoint, along.clone().multiplyScalar(sign), vertical)([amplitude, slope, bend], [minor, minor, minor]);
  const count = Math.max(12, Math.ceil(TURN * Math.sqrt(error / (8 * PIXEL_ERROR))));
  if (count <= MAX_SIDES) return count;
}

/** ✂️ Keeps the two loop identities while sampling their exact quartic boundary. */
export async function offsetTorusCap(view: SectionView, projection: Matrix4, body: CutModelBody, section: TubeSection): Promise<SectionBody | undefined> {
  const { centre, along, vertical, normal, major, minor, distance } = section;
  const coordinates = planeCoordinates(centre, along, vertical);
  if (!coordinates) return;
  const parts: SectionBody[] = [], signs = new Set<number>();
  for (const loop of body.loops) {
    let lower = Infinity, upper = -Infinity, radialMin = Infinity, radialMax = -Infinity;
    for (const point of loop) {
      if (view.slices.due()) await view.slices.pause();
      const [x] = coordinates(point), radius = Math.hypot(x, distance);
      lower = Math.min(lower, x);
      upper = Math.max(upper, x);
      radialMin = Math.min(radialMin, radius);
      radialMax = Math.max(radialMax, radius);
    }
    const sign = Math.sign(lower + upper), contraction = (radialMin + radialMax) / (2 * major);
    if (lower * upper <= 0 || signs.has(sign) || !(contraction >= Math.SQRT1_2 - 1e-5 && contraction <= 1 + 1e-5)) return;
    if (!matchingWinding(loop, (point) => {
      const [x, h] = coordinates(point);
      return [(Math.hypot(x, distance) / contraction - major) / minor, h / minor];
    }, [0, 0], (x, y) => {
      const radius = Math.hypot(x, y);
      return radius >= 0.49 && radius <= 1.04;
    })) return;
    signs.add(sign);
    const count = samples(view, projection, section, sign);
    if (!count) return;
    const points: SectionPoint[] = [];
    for (let index = 0; index < count; index++) {
      if (view.slices.due()) await view.slices.pause();
      const t = TURN * index / count;
      const radial = position(major + minor * Math.cos(t), distance);
      points.push(centre.clone().addScaledVector(along, sign * radial).addScaledVector(vertical, minor * Math.sin(t)).toArray());
    }
    if (along.clone().cross(vertical).dot(normal) * sign < 0) points.reverse();
    const inside = centre.clone().addScaledVector(along, sign * position(major, distance)).toArray();
    parts.push(await makeCap(body, points, inside, view.slices));
  }
  return { ...body, loops: parts.flatMap(part => part.loops), lines: parts.flatMap(part => part.lines), triangles: parts.flatMap(part => part.triangles) };
}

async function connectedBoundary(view: SectionView, projection: Matrix4, section: TubeSection): Promise<SectionPoint[] | undefined> {
  const { centre, along, vertical, major, minor, distance } = section;
  const outer = major + minor, inner = major - minor, width = position(outer, distance);
  const squared = width * width;
  const errorAt = projectedBend(view, projection, centre, along, vertical);
  const pending: [number, number][] = [[3 * Math.PI / 2, TURN], [Math.PI, 3 * Math.PI / 2], [Math.PI / 2, Math.PI], [0, Math.PI / 2]];
  const points: SectionPoint[] = [];
  let visited = 0;
  while (pending.length) {
    if (view.slices.due()) await view.slices.pause();
    if (++visited > 2 * MAX_SIDES) return;
    const [start, end] = pending.pop()!;
    const startCos = Math.abs(Math.cos(start)), endCos = Math.abs(Math.cos(end));
    const rMin = Math.hypot(distance, width * Math.min(startCos, endCos));
    const rMax = Math.hypot(distance, width * Math.max(startCos, endCos));
    const rootMin = Math.sqrt((rMin - inner) / (rMin + outer));
    const rootMax = Math.sqrt((rMax - inner) / (rMax + outer));
    const divisor = rMin + outer;
    const gradient = (outer + inner) / (divisor * divisor);
    const shapeSlope = gradient / (2 * rootMin);
    const shapeBend = gradient / (divisor * rootMin) + gradient * gradient / (4 * rootMin ** 3);
    const radialSlope = squared * Math.max(startCos, endCos) / rMin;
    const radialBend = (squared + radialSlope * radialSlope) / rMin;
    const zSlope = width * (rootMax + shapeSlope * radialSlope);
    const zBend = width * (rootMax + 2 * shapeSlope * radialSlope + shapeBend * radialSlope ** 2 + shapeSlope * radialBend);
    const error = errorAt([width, width, width], [minor, zSlope, zBend]);
    if (error * (end - start) ** 2 <= 8 * PIXEL_ERROR) {
      const x = width * Math.cos(start), radius = Math.hypot(distance, x);
      const h = width * Math.sin(start) * Math.sqrt((radius - inner) / (radius + outer));
      points.push(centre.clone().addScaledVector(along, x).addScaledVector(vertical, h).toArray());
    } else {
      const middle = (start + end) / 2;
      if (middle === start || middle === end) return;
      pending.push([middle, end], [start, middle]);
    }
  }
  return points;
}

/** ✂️ Closes the single star-shaped section where the offset plane runs through the tube. */
export async function connectedTorusCap(view: SectionView, projection: Matrix4, body: CutModelBody, section: TubeSection): Promise<SectionBody | undefined> {
  const { centre, along, vertical, normal, major, minor, distance } = section;
  const loop = body.loops[0], coordinates = planeCoordinates(centre, along, vertical);
  if (!loop || !coordinates || body.loops.length !== 1) return;
  let radialMax = 0;
  for (const point of loop) {
    if (view.slices.due()) await view.slices.pause();
    radialMax = Math.max(radialMax, Math.hypot(distance, coordinates(point)[0]));
  }
  const contraction = radialMax / (major + minor);
  if (!(contraction >= Math.SQRT1_2 - 1e-5 && contraction <= 1 + 1e-5)) return;
  const maximumTube = minor / Math.cos(Math.PI / 8);
  if (!matchingWinding(loop, coordinates, [0, 0], (x, h) => {
    const radius = Math.hypot(distance, x);
    const inner = radius - major, outer = radius / Math.min(1, contraction) - major;
    const min = Math.max(0, inner, -outer), max = Math.max(Math.abs(inner), Math.abs(outer));
    return Math.hypot(min, h) <= maximumTube && Math.hypot(max, h) >= 0.49 * minor;
  }, false)) return;
  const points = await connectedBoundary(view, projection, section);
  if (!points) return;
  if (along.clone().cross(vertical).dot(normal) < 0) points.reverse();
  return makeCap(body, points, centre.toArray(), view.slices);
}

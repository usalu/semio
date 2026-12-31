/** 🪈️ Sections of complete cylindrical B-rep bands. */
import { Matrix3, Matrix4, Vector3, Vector4, type Camera } from "three";
import type { SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework, View } from "../../🔭️view/🟦️.ts";
import { MAX_SIDES, PIXEL_ERROR } from "../📐️conic/🟦️.ts";

type Cylinder = NonNullable<IconBrepLinework["payload"]["cylinder"]>;
type Plane = Pick<NonNullable<View["section"]>, "origin" | "normal">;

/** ✂️ Samples the exact intersection of a finite cylinder and a section plane. */
export function sectionCylinder(cylinder: Cylinder, world: Matrix4, plane: Plane, camera: Camera, width: number, height: number): SectionPoint[] | undefined {
  const elements = world.elements;
  if (!elements.every(Number.isFinite) || elements[3] !== 0 || elements[7] !== 0 || elements[11] !== 0 || elements[15] !== 1 || ![...plane.origin, ...plane.normal, cylinder.radius, cylinder.lower, cylinder.upper, width, height].every(Number.isFinite) || !(cylinder.radius > 0) || !(cylinder.upper > cylinder.lower) || !(width > 0 && height > 0)) return;
  const linear = new Matrix3().setFromMatrix4(world);
  const base = new Vector3(...cylinder.frame.origin).applyMatrix4(world);
  const axis = new Vector3(...cylinder.frame.z).applyMatrix3(linear);
  const u = new Vector3(...cylinder.frame.x).applyMatrix3(linear).multiplyScalar(cylinder.radius);
  const v = new Vector3(...cylinder.frame.y).applyMatrix3(linear).multiplyScalar(cylinder.radius);
  const volume = Math.abs(u.clone().cross(v).dot(axis));
  if (!(volume > u.length() * v.length() * axis.length() * 1e-12)) return;
  const normal = new Vector3(...plane.normal);
  if (!(normal.lengthSq() > 0)) return;
  normal.normalize();
  const axial = normal.dot(axis), depth = normal.dot(new Vector3(...plane.origin).sub(base));
  const a = normal.dot(u), b = normal.dot(v), radial = Math.hypot(a, b);
  const span = cylinder.upper - cylinder.lower;
  if (radial > 0 && Math.abs(axial) * span <= radial / 8) {
    const first = (depth - axial * cylinder.lower) / radial, last = (depth - axial * cylinder.upper) / radial;
    const maximum = Math.max(Math.abs(first), Math.abs(last));
    if (maximum < 1) {
      const along = u.clone().multiplyScalar(a / radial).addScaledVector(v, b / radial);
      const across = u.clone().multiplyScalar(-b / radial).addScaledVector(v, a / radial);
      const lower = base.clone().addScaledVector(axis, cylinder.lower).addScaledVector(along, first);
      const rise = last - first, direction = axis.clone().multiplyScalar(span).addScaledVector(along, rise);
      const minimum = Math.sqrt((1 - maximum) * (1 + maximum));
      const steps = axialSamples(lower, direction, across, Math.abs(rise), minimum, camera, width, height);
      if (steps === undefined) return;
      const points: SectionPoint[] = [];
      const append = (t: number, sign: number) => {
        const offset = first + rise * t;
        points.push(lower.clone().addScaledVector(direction, t)
          .addScaledVector(across, sign * Math.sqrt((1 - offset) * (1 + offset))).toArray());
      };
      for (let i = 0; i <= steps; i++) append(i / steps, -1);
      for (let i = steps; i >= 0; i--) append(i / steps, 1);
      if (direction.clone().cross(across).dot(normal) < 0) points.reverse();
      return points;
    }
  }
  if (Math.abs(axial) <= axis.length() * 1e-12) return;
  const middle = depth / axial, swingU = -a / axial, swingV = -b / axial, swing = Math.hypot(swingU, swingV);
  if (middle + swing <= cylinder.lower || middle - swing >= cylinder.upper) return;
  const direction = swing ? [swingU / swing, swingV / swing] : [1, 0];
  const min = swing ? Math.max(-1, (cylinder.lower - middle) / swing) : -1;
  const max = swing ? Math.min(1, (cylinder.upper - middle) / swing) : 1;
  const centre = base.addScaledVector(axis, middle);
  const along = u.clone().multiplyScalar(direction[0]!).addScaledVector(v, direction[1]!).addScaledVector(axis, swing);
  const across = u.clone().multiplyScalar(-direction[1]!).addScaledVector(v, direction[0]!);
  camera.updateMatrixWorld();
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const c = new Vector4(...centre.toArray(), 1).applyMatrix4(projection), p = new Vector4(...along.toArray(), 0).applyMatrix4(projection), q = new Vector4(...across.toArray(), 0).applyMatrix4(projection);
  const minimum = (x: number, y: number) => {
    const amplitude = Math.hypot(x, y);
    if (!amplitude) return 0;
    const at = Math.max(min, Math.min(max, -x / amplitude));
    return x * at - Math.abs(y) * Math.sqrt(Math.max(0, 1 - at * at));
  };
  const w = c.w + minimum(p.w, q.w), change = Math.hypot(p.w, q.w);
  if (!(w > 0) || !(c.z + c.w + minimum(p.z + p.w, q.z + q.w) > 0)) return;
  const bound = (offset: number, amplitude: number) => {
    const scale = change / w;
    return (amplitude * (1 + 2 * scale) + (Math.abs(offset) + amplitude) * (scale + 2 * scale * scale)) / w;
  };
  const size = Math.hypot(width / 2 * bound(c.x, Math.hypot(p.x, q.x)), height / 2 * bound(c.y, Math.hypot(p.y, q.y)));
  const sides = Math.max(12, Math.ceil(2 * Math.PI * Math.sqrt(size / (8 * PIXEL_ERROR))));
  if (!Number.isSafeInteger(sides) || sides > MAX_SIDES) return;
  const points: SectionPoint[] = [];
  const append = (angle: number) => points.push(centre.clone().addScaledVector(along, Math.cos(angle)).addScaledVector(across, Math.sin(angle)).toArray());
  if (min === -1 && max === 1) {
    for (let i = 0; i < sides; i++) append(2 * Math.PI * i / sides);
  } else {
    const start = Math.acos(max), end = Math.acos(min), span = end - start, steps = Math.max(2, Math.ceil(sides * span / (2 * Math.PI)));
    if (2 * steps + 2 > MAX_SIDES) return;
    for (let i = 0; i <= steps; i++) append(start + span * i / steps);
    for (let i = end === Math.PI ? 1 : 0; i <= (start === 0 ? steps - 1 : steps); i++) append(2 * Math.PI - end + span * i / steps);
  }
  if (along.clone().cross(across).dot(normal) < 0) points.reverse();
  return points;
}

function axialSamples(lower: Vector3, direction: Vector3, across: Vector3, rise: number, minimum: number, camera: Camera, width: number, height: number): number | undefined {
  if (!rise) return 1;
  camera.updateMatrixWorld();
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const c = new Vector4(...lower.toArray(), 1).applyMatrix4(projection);
  const d = new Vector4(...direction.toArray(), 0).applyMatrix4(projection);
  const q = new Vector4(...across.toArray(), 0).applyMatrix4(projection);
  const w = Math.min(c.w, c.w + d.w) - Math.abs(q.w);
  const near = c.z + c.w + Math.min(0, d.z + d.w) - Math.abs(q.z + q.w);
  if (!(w > 0 && near > 0)) return;
  const speed = rise / minimum, bend = rise ** 2 / minimum ** 3;
  const dw = (Math.abs(d.w) + Math.abs(q.w) * speed) / w, ddw = Math.abs(q.w) * bend / w;
  const error = (base: number, slope: number, radial: number) => {
    const amplitude = Math.max(Math.abs(base), Math.abs(base + slope)) + Math.abs(radial);
    const derivative = Math.abs(slope) + Math.abs(radial) * speed;
    return (Math.abs(radial) * bend + 2 * derivative * dw + amplitude * (ddw + 2 * dw ** 2)) / w;
  };
  const extent = Math.hypot(width / 2 * error(c.x, d.x, q.x), height / 2 * error(c.y, d.y, q.y));
  const steps = Math.max(1, Math.ceil(Math.sqrt(extent / (8 * PIXEL_ERROR))));
  if (2 * (steps + 1) <= MAX_SIDES) return steps;
}

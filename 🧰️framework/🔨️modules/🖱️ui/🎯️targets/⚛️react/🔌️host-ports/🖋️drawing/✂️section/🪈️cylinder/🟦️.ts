/** 🪈️ Section caps derived from complete cylindrical B-rep bands. */
import { Matrix3, Matrix4, Vector3 } from "three";
import type { SectionBody } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework } from "../../🔭️view/🟦️.ts";

import { conicCap, makeCap, matchingLoop, type CutModelBody, type DiskBand, type SectionView } from "../📐️conic/🟦️.ts";

export async function cylindricalCap(view: SectionView, projection: Matrix4, brep: IconBrepLinework, body: CutModelBody): Promise<SectionBody | undefined> {
  const cylinder = brep.payload.cylinder;
  const plane = view.section;
  const cut = view.model.section;
  const loop = body.loops[0];
  if (!cylinder || !plane || !cut || !loop || loop.length < 3 || loop.length > 4096 || body.loops.length !== 1 || body.open.length) return;
  const world = new Matrix4().fromArray(brep.matrixWorld());
  const linear = new Matrix3().setFromMatrix4(world);
  const base = new Vector3(...cylinder.frame.origin).applyMatrix4(world);
  const axis = new Vector3(...cylinder.frame.z).applyMatrix3(linear);
  const u = new Vector3(...cylinder.frame.x).applyMatrix3(linear).multiplyScalar(cylinder.radius);
  const v = new Vector3(...cylinder.frame.y).applyMatrix3(linear).multiplyScalar(cylinder.radius);
  const normal = new Vector3(...cut.frame.normal);
  const axial = normal.dot(axis);
  const depth = normal.dot(new Vector3(...plane.origin).sub(base));
  if (Math.abs(axial) <= axis.length() * 1e-9) {
    const a = normal.dot(u), b = normal.dot(v), radial = Math.hypot(a, b);
    if (!(radial > 0) || !(axis.lengthSq() > 0)) return;
    const first = (depth - axial * cylinder.lower) / radial, last = (depth - axial * cylinder.upper) / radial;
    const middle = (first + last) / 2;
    if (Math.max(Math.abs(first), Math.abs(last)) >= 1 - 1e-8 || Math.abs(first - last) > 1e-12) return;
    const along = u.clone().multiplyScalar(a / radial).addScaledVector(v, b / radial);
    const across = u.clone().multiplyScalar(-b / radial).addScaledVector(v, a / radial);
    const halfHeight = (cylinder.upper - cylinder.lower) / 2;
    const centre = base.clone().addScaledVector(axis, cylinder.lower + halfHeight).addScaledVector(along, middle);
    const length = axis.clone().addScaledVector(along, -axial / radial).multiplyScalar(halfHeight);
    const width = across.clone().multiplyScalar(Math.sqrt(1 - middle * middle));
    const matches = (x: number, y: number) => Math.abs(x) <= 1 + 1e-5 && Math.abs(y) <= 1 + 1e-5 && (Math.abs(x) >= 1 - 1e-5 || Math.abs(y) >= 0.49);
    if (!matchingLoop(loop, centre, length, width, [0, 0], matches)) return;
    const point = (height: number, offset: number, sign: number) => base.clone().addScaledVector(axis, height).addScaledVector(along, offset)
      .addScaledVector(across, sign * Math.sqrt(1 - offset * offset)).toArray();
    const points = [point(cylinder.lower, first, -1), point(cylinder.upper, last, -1), point(cylinder.upper, last, 1), point(cylinder.lower, first, 1)];
    if (length.clone().cross(width).dot(normal) < 0) points.reverse();
    return makeCap(body, points, centre.toArray(), view.slices);
  }
  const middle = depth / axial;
  const swingU = -normal.dot(u) / axial, swingV = -normal.dot(v) / axial;
  const swing = Math.hypot(swingU, swingV), margin = cut.tolerance / Math.abs(axial);
  const full = middle - swing > cylinder.lower + margin && middle + swing < cylinder.upper - margin;
  if (!full && Math.min(cylinder.upper, middle + swing) - Math.max(cylinder.lower, middle - swing) <= margin) return;
  const direction: [number, number] = swing > 0 ? [swingU / swing, swingV / swing] : [1, 0];
  const min = full ? -1 : Math.max(-1, (cylinder.lower - middle) / swing);
  const max = full ? 1 : Math.min(1, (cylinder.upper - middle) / swing);
  const band: DiskBand = { min, max, midpoint: [(min + max) / 2, 0] };
  const centre = base.addScaledVector(axis, middle);
  const along = u.clone().multiplyScalar(direction[0]).addScaledVector(v, direction[1]).addScaledVector(axis, swing);
  const across = u.clone().multiplyScalar(-direction[1]).addScaledVector(v, direction[0]);
  return conicCap(view, projection, body, centre, along, across, band);
}


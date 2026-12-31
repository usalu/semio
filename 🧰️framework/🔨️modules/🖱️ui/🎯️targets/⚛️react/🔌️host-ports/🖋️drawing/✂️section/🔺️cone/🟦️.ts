/** 🔺️ Elliptic plane sections of a complete capped B-rep cone. */
import { Matrix3, Matrix4, Vector3 } from "three";
import type { SectionBody } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework } from "../../🔭️view/🟦️.ts";
import { baseTrimmedConeCap } from "./base-section.ts";
import { conicCap, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

/** ✂️ Maps the unit ellipse disk to the plane and trims it at the authored base. */
export async function sectionCone(view: SectionView, projection: Matrix4, body: CutModelBody, cone: NonNullable<IconBrepLinework["payload"]["cone"]>, world: Matrix4): Promise<SectionBody | undefined> {
  const plane = view.section, cut = view.model.section;
  if (!plane || !cut || !world.elements.every(Number.isFinite) || world.elements[3] !== 0 || world.elements[7] !== 0 || world.elements[11] !== 0 || world.elements[15] !== 1) return;
  const linear = new Matrix3().setFromMatrix4(world), normal = new Vector3(...cut.frame.normal);
  const apex = new Vector3(...cone.frame.origin).applyMatrix4(world);
  const axis = new Vector3(...cone.frame.z).applyMatrix3(linear);
  const u = new Vector3(...cone.frame.x).applyMatrix3(linear);
  const v = new Vector3(...cone.frame.y).applyMatrix3(linear);
  const axial = axis.dot(normal), depth = normal.dot(new Vector3(...plane.origin).sub(apex));
  const a = u.dot(normal), b = v.dot(normal), radial = Math.hypot(a, b);
  const along = radial ? u.clone().multiplyScalar(a / radial).addScaledVector(v, b / radial) : u;
  const across = radial ? u.clone().multiplyScalar(-b / radial).addScaledVector(v, a / radial) : v;
  const flare = cone.radius / cone.height;
  const crossesBase = Math.abs(depth - axial * cone.height) < radial * cone.radius;
  if (crossesBase || Math.abs(axial) <= flare * radial * (1 + 1e-10)) {
    return baseTrimmedConeCap(view, projection, body, { apex, axis, along, across, normal, flare, depth, radial, axial, base: cone.height });
  }
  const slope = radial / axial;
  const quadratic = 1 - (flare * slope) ** 2;
  if (!(quadratic > 1e-10)) return;
  const height = depth / axial / quadratic;
  const radius = flare * height;
  const tolerance = cut.tolerance / Math.abs(axial);
  if (!(height > tolerance) || !Number.isFinite(radius)) return;
  const change = -slope * radius;
  let min = -1, max = 1;
  if (change) {
    const tip = -height / change, base = (cone.height - height) / change;
    min = Math.max(-1, Math.min(tip, base));
    max = Math.min(1, Math.max(tip, base));
  } else if (height >= cone.height - tolerance) return;
  if (!(max - min > 1e-8)) return;
  const centre = apex.addScaledVector(axis, height).addScaledVector(along, -flare * slope * radius);
  const stretch = along.clone().addScaledVector(axis, -slope).multiplyScalar(radius);
  const width = across.clone().multiplyScalar(radius * Math.sqrt(quadratic));
  return conicCap(view, projection, body, centre, stretch, width, { min, max, midpoint: [(min + max) / 2, 0] });
}

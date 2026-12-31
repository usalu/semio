/** 🌐️ Plane sections of a complete affine-placed sphere. */
import { Matrix3, Matrix4, Vector3 } from "three";
import type { SectionBody } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework } from "../../🔭️view/🟦️.ts";
import { sampleDiskCap, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

const disk = { min: -1, max: 1, midpoint: [0, 0] } as const;

/** ✂️ Pulls the plane into the sphere frame and projects the resulting analytic circle. */
export async function sectionSphere(view: SectionView, projection: Matrix4, body: CutModelBody, sphere: NonNullable<IconBrepLinework["payload"]["sphere"]>, world: Matrix4): Promise<SectionBody | undefined> {
  const plane = view.section, cut = view.model.section;
  if (!plane || !cut || !world.elements.every(Number.isFinite) || world.elements[3] !== 0 || world.elements[7] !== 0 || world.elements[11] !== 0 || world.elements[15] !== 1) return;
  const linear = new Matrix3().setFromMatrix4(world), normal = new Vector3(...plane.normal);
  const { frame: { origin: center }, radius } = sphere;
  if (![...center, radius, ...plane.origin, ...plane.normal].every(Number.isFinite) || !(radius > 0) || !(normal.lengthSq() > 0)) return;
  normal.normalize();
  const centre = new Vector3(...center).applyMatrix4(world);
  const x = new Vector3(1, 0, 0).applyMatrix3(linear), y = new Vector3(0, 1, 0).applyMatrix3(linear), z = new Vector3(0, 0, 1).applyMatrix3(linear);
  if (!(Math.abs(x.dot(y.clone().cross(z))) > x.length() * y.length() * z.length() * 1e-12)) return;
  const localNormal = new Vector3(x.dot(normal), y.dot(normal), z.dot(normal));
  const scale = localNormal.length();
  if (!(scale > 0) || !Number.isFinite(scale)) return;
  localNormal.divideScalar(scale);
  const height = normal.dot(new Vector3(...plane.origin).sub(centre)) / scale;
  if (!(Math.abs(height) < radius - (cut.tolerance ?? 0) / scale)) return;
  const localRadius = Math.sqrt((radius - height) * (radius + height));
  const along = new Vector3(0, Math.abs(localNormal.z) < 0.9 ? 0 : 1, Math.abs(localNormal.z) < 0.9 ? 1 : 0).cross(localNormal).normalize();
  const across = localNormal.clone().cross(along);
  const place = (vector: Vector3) => x.clone().multiplyScalar(vector.x).addScaledVector(y, vector.y).addScaledVector(z, vector.z);
  centre.addScaledVector(place(localNormal), height);
  return sampleDiskCap(view, projection, body, centre, place(along).multiplyScalar(localRadius), place(across).multiplyScalar(localRadius), disk);
}

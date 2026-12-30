/** 🌐️ Plane sections of a complete affine-placed sphere. */
import { Matrix3, Matrix4, Vector3 } from "three";
import type { SectionBody } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework } from "../../🔭️view/🟦️.ts";
import { conicCap, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

const disk = { min: -1, max: 1, midpoint: [0, 0] } as const;

/** ✂️ Pulls the plane into the sphere frame and projects the resulting analytic circle. */
export async function sphericalCap(view: SectionView, projection: Matrix4, source: IconBrepLinework, body: CutModelBody): Promise<SectionBody | undefined> {
  const { sphere } = source.payload, plane = view.section, cut = view.model.section;
  if (!sphere || !plane || !cut) return;
  const world = new Matrix4().fromArray(source.matrixWorld());
  const linear = new Matrix3().setFromMatrix4(world), normal = new Vector3(...cut.frame.normal);
  const { frame, radius } = sphere;
  const centre = new Vector3(...frame.origin).applyMatrix4(world);
  const x = new Vector3(...frame.x).applyMatrix3(linear), y = new Vector3(...frame.y).applyMatrix3(linear), z = new Vector3(...frame.z).applyMatrix3(linear);
  const localNormal = new Vector3(x.dot(normal), y.dot(normal), z.dot(normal));
  const scale = localNormal.length();
  if (!(scale > 0) || !Number.isFinite(scale)) return;
  localNormal.divideScalar(scale);
  const height = normal.dot(new Vector3(...plane.origin).sub(centre)) / scale;
  if (!(Math.abs(height) < radius - cut.tolerance / scale)) return;
  const localRadius = Math.sqrt((radius - height) * (radius + height));
  const along = new Vector3(0, Math.abs(localNormal.z) < 0.9 ? 0 : 1, Math.abs(localNormal.z) < 0.9 ? 1 : 0).cross(localNormal).normalize();
  const across = localNormal.clone().cross(along);
  const place = (vector: Vector3) => x.clone().multiplyScalar(vector.x).addScaledVector(y, vector.y).addScaledVector(z, vector.z);
  centre.addScaledVector(place(localNormal), height);
  return conicCap(view, projection, body, centre, place(along).multiplyScalar(localRadius), place(across).multiplyScalar(localRadius), disk);
}

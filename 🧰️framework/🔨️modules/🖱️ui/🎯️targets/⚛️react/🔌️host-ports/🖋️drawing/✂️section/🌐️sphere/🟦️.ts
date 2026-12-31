/** 🌐️ Plane sections of a complete affine-placed sphere. */
import { Matrix3, Matrix4, Vector3 } from "three";
import type { SectionBody } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework } from "../../🔭️view/🟦️.ts";
import { conicCap, sampleDiskCap, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

const disk = { min: -1, max: 1, midpoint: [0, 0] } as const;

type SphereSectionSource = { readonly payload: Pick<IconBrepLinework["payload"], "sphere">; readonly matrixWorld: IconBrepLinework["matrixWorld"] };

function sphereDisk(view: SectionView, source: SphereSectionSource): { center: Vector3; u: Vector3; v: Vector3 } | null | undefined {
  const { sphere } = source.payload, plane = view.section, cut = view.model.section;
  if (!sphere || !plane || !cut) return;
  const world = new Matrix4().fromArray(source.matrixWorld());
  if (!world.elements.every(Number.isFinite) || world.elements[3] !== 0 || world.elements[7] !== 0 || world.elements[11] !== 0 || world.elements[15] !== 1) return;
  const determinant = world.determinant();
  if (!Number.isFinite(determinant) || determinant === 0) return;
  const linear = new Matrix3().setFromMatrix4(world), normal = new Vector3(...cut.frame.normal);
  const { frame, radius } = sphere;
  const centre = new Vector3(...frame.origin).applyMatrix4(world);
  const x = new Vector3(...frame.x).applyMatrix3(linear), y = new Vector3(...frame.y).applyMatrix3(linear), z = new Vector3(...frame.z).applyMatrix3(linear);
  const localNormal = new Vector3(x.dot(normal), y.dot(normal), z.dot(normal));
  const scale = localNormal.length();
  if (!(scale > 0) || !Number.isFinite(scale)) return;
  localNormal.divideScalar(scale);
  const height = normal.dot(new Vector3(...plane.origin).sub(centre)) / scale;
  const margin = Math.max(cut.tolerance / scale, 64 * Number.EPSILON * Math.max(radius, Math.abs(height)));
  if (Math.abs(height) > radius + margin) return null;
  if (!(Math.abs(height) < radius - margin)) return;
  const localRadius = Math.sqrt((radius - height) * (radius + height));
  const along = new Vector3(0, Math.abs(localNormal.z) < 0.9 ? 0 : 1, Math.abs(localNormal.z) < 0.9 ? 1 : 0).cross(localNormal).normalize();
  const across = localNormal.clone().cross(along);
  const place = (vector: Vector3) => x.clone().multiplyScalar(vector.x).addScaledVector(y, vector.y).addScaledVector(z, vector.z);
  centre.addScaledVector(place(localNormal), height);
  return { center: centre, u: place(along).multiplyScalar(localRadius), v: place(across).multiplyScalar(localRadius) };
}

/** ✂️ Pulls the plane into the sphere frame and verifies the analytic circle against the cut mesh. */
export async function sphericalCap(view: SectionView, projection: Matrix4, source: SphereSectionSource, body: CutModelBody): Promise<SectionBody | undefined> {
  const shape = sphereDisk(view, source);
  if (shape) return conicCap(view, projection, body, shape.center, shape.u, shape.v, disk);
}

/** 🌐️ Samples a spherical section independently of any mesh contour. */
export async function sampleSphericalSection(view: SectionView, projection: Matrix4, source: SphereSectionSource, seed: SectionBody): Promise<SectionBody | undefined> {
  const shape = sphereDisk(view, source);
  if (shape === null) return seed;
  if (shape) return sampleDiskCap(view, projection, seed, shape.center, shape.u, shape.v, disk);
}

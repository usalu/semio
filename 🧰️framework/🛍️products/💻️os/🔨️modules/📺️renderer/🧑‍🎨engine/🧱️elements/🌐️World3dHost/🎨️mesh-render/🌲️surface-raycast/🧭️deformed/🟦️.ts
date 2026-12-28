/** 🧭️ Picking large skinned and morphed surfaces. While a pose holds, the first ray copies the posed positions once and
 * builds a hierarchy over them; while it changes, a ray meets the posed box, so no hover ever walks every triangle.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | surface-raycast}; compared with three.js in `🧪️tests/🌲️raycast`.
 */
import { Box3, BufferAttribute, BufferGeometry, DoubleSide, Matrix4, Mesh, MeshBVH, Vector3 } from "@semio-tech/ui-react";

type Raycast = InstanceType<typeof Mesh>["raycast"];
type Geometry = InstanceType<typeof Mesh>["geometry"];

const DEFORMED = new WeakMap<Geometry, string | null>();
const POSED = new WeakMap<Geometry, { readonly key: string; readonly geometry: Geometry; readonly hierarchy: MeshBVH }>();

/** 🫧️ Names the pose a deformed geometry holds, `null` while it changes; its bounding box is the box of that pose. */
export function markWorldDeformed(geometry: Geometry, pose: string | null): void {
  DEFORMED.set(geometry, pose);
}

export const raycastWorldDeformed = (mesh: InstanceType<typeof Mesh>, raycaster: Parameters<Raycast>[0], intersects: Parameters<Raycast>[1]): void => {
  const source = mesh.geometry;
  const inverse = new Matrix4().copy(mesh.matrixWorld).invert();
  const ray = raycaster.ray.clone().applyMatrix4(inverse);
  if (!source.boundingBox) source.computeBoundingBox();
  if (!ray.intersectsBox(source.boundingBox as InstanceType<typeof Box3>)) return;
  const report = (local: InstanceType<typeof Vector3>, extra: object) => {
    const point = local.clone().applyMatrix4(mesh.matrixWorld);
    const distance = raycaster.ray.origin.distanceTo(point);
    if (distance >= raycaster.near && distance <= raycaster.far) intersects.push({ ...extra, point, distance, object: mesh } as Parameters<Raycast>[1][number]);
  };
  const pose = DEFORMED.has(source) ? DEFORMED.get(source)! : "";
  if (pose === null) {
    const entry = ray.intersectBox(source.boundingBox as InstanceType<typeof Box3>, new Vector3());
    if (entry) report(entry, {});
    return;
  }
  const key = `${pose}|${(mesh.morphTargetInfluences ?? []).join(",")}`;
  let held = POSED.get(source);
  if (held?.key !== key) {
    const count = source.getAttribute("position").count;
    const positions = new Float32Array(count * 3);
    const vertex = new Vector3();
    for (let at = 0; at < count; at += 1) mesh.getVertexPosition(at, vertex).toArray(positions, at * 3);
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(positions, 3));
    geometry.setIndex(source.index);
    POSED.set(source, (held = { key, geometry, hierarchy: new MeshBVH(geometry, { indirect: true }) }));
  }
  const hit = held.hierarchy.raycastFirst(ray, DoubleSide);
  if (hit) report(hit.point, { faceIndex: hit.faceIndex, face: hit.face });
};

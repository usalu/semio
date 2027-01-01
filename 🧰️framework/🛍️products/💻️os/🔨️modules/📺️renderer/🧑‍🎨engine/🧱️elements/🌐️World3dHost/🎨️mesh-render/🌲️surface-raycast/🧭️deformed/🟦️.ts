/** 🧭️ Picking large skinned and morphed surfaces. While a pose holds, the first ray copies the posed positions once and
 * builds a hierarchy over them; while it changes, a ray meets the posed box, so no hover ever walks every triangle.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | surface-raycast}; compared with three.js in `🧪️tests/🌲️raycast`.
 */
import { Box3, BufferAttribute, BufferGeometry, Mesh, MeshBVH, sceneHostPort, Vector3 } from "@semio-tech/ui-react";

import { worldLocalRay, worldRaycastTopology } from "../📏️local-ray.ts";

type Raycast = InstanceType<typeof Mesh>["raycast"];
type Geometry = InstanceType<typeof Mesh>["geometry"];
type SourceGeometry = InstanceType<typeof sceneHostPort.three.LineSegments>["geometry"] | InstanceType<typeof sceneHostPort.three.Points>["geometry"];

function cpuReadable(source: SourceGeometry): boolean {
  const readable = (attribute: unknown) => attribute !== null && typeof attribute === "object" && "getX" in attribute && typeof attribute.getX === "function";
  if (!readable(source.getAttribute("position"))) return false;
  for (const attribute of source.morphAttributes.position ?? []) if (!readable(attribute)) return false;
  for (const name of ["skinIndex", "skinWeight"]) {
    const attribute = source.getAttribute(name);
    if (attribute && !readable(attribute)) return false;
  }
  return true;
}

const DEFORMED = new WeakMap<SourceGeometry, { readonly holding: string | null; readonly revision: string }>();
const POSED = new WeakMap<SourceGeometry, { readonly key: string; readonly geometry: Geometry; readonly hierarchy: MeshBVH }>();
const POSED_STROKES = new WeakMap<SourceGeometry, { readonly key: string; readonly geometry: Geometry }>();
const EXACT_MOVING_STROKE_LIMIT = 4096;

/** 🫧️ Names the pose a deformed geometry holds, `null` while it changes; its bounding box is the box of that pose. */
export function markWorldDeformed(geometry: SourceGeometry, holding: string | null, revision = holding ?? ""): void {
  DEFORMED.set(geometry, { holding, revision });
}

export const raycastWorldDeformed = (mesh: InstanceType<typeof Mesh>, raycaster: Parameters<Raycast>[0], intersects: Parameters<Raycast>[1]): void => {
  const source = mesh.geometry;
  if (!cpuReadable(source)) return;
  const local = worldLocalRay(mesh, raycaster);
  if (!local) return;
  const { ray } = local;
  if (!source.boundingBox) source.computeBoundingBox();
  if (!ray.intersectsBox(source.boundingBox as InstanceType<typeof Box3>)) return;
  const report = (local: InstanceType<typeof Vector3>, extra: object) => {
    const point = local.clone().applyMatrix4(mesh.matrixWorld);
    const distance = raycaster.ray.origin.distanceTo(point);
    if (distance >= raycaster.near && distance <= raycaster.far) intersects.push({ ...extra, point, distance, object: mesh } as Parameters<Raycast>[1][number]);
  };
  const pose = DEFORMED.has(source) ? DEFORMED.get(source)!.holding : "";
  if (pose === null) {
    const entry = ray.intersectBox(source.boundingBox as InstanceType<typeof Box3>, new Vector3());
    if (entry) report(entry, {});
    return;
  }
  const key = `${pose}|${(mesh.morphTargetInfluences ?? []).join(",")}|${worldRaycastTopology(source)}`;
  let held = POSED.get(source);
  if (held?.key !== key) {
    held?.geometry.dispose();
    const count = source.getAttribute("position").count;
    const positions = new Float32Array(count * 3);
    const vertex = new Vector3();
    for (let at = 0; at < count; at += 1) mesh.getVertexPosition(at, vertex).toArray(positions, at * 3);
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(positions, 3));
    geometry.setIndex(source.index);
    geometry.setDrawRange(source.drawRange.start, source.drawRange.count);
    for (const group of source.groups) geometry.addGroup(group.start, group.count, group.materialIndex);
    for (const name of ["uv", "uv1"]) { const attribute = source.getAttribute(name); if (attribute) geometry.setAttribute(name, attribute); }
    POSED.set(source, (held = { key, geometry, hierarchy: new MeshBVH(geometry, { indirect: true }) }));
  }
  const hit = held.hierarchy.raycastFirst(ray, mesh.material, local.near, local.far);
  if (hit) report(hit.point, hit);
};

const { LineSegments, Points } = sceneHostPort.three;

type Stroke = InstanceType<typeof LineSegments> | InstanceType<typeof Points>;

function raycastWorldStroke<T extends Stroke>(object: T, native: T["raycast"], raycaster: Parameters<Raycast>[0], intersects: Parameters<Raycast>[1]): void {
  const source = object.geometry;
  const pose = DEFORMED.get(source);
  if (!pose) return native.call(object, raycaster, intersects);
  if (!cpuReadable(source)) return;

  const threshold = (object instanceof Points ? raycaster.params.Points : raycaster.params.Line)?.threshold ?? 1;
  if (!source.boundingBox) source.computeBoundingBox();
  const bounds = source.boundingBox!.clone().applyMatrix4(object.matrixWorld).expandByScalar(threshold);
  const entry = raycaster.ray.intersectBox(bounds, new Vector3());
  if (!entry) return;

  const position = source.getAttribute("position");
  if (pose.holding === null && position.count > EXACT_MOVING_STROKE_LIMIT) {
    const distance = raycaster.ray.origin.distanceTo(entry);
    if (distance >= raycaster.near && distance <= raycaster.far) intersects.push({ distance, point: entry, object });
    return;
  }

  const key = `${pose.revision}|${(object.morphTargetInfluences ?? []).join(",")}`;
  let held = POSED_STROKES.get(source);
  if (held?.key !== key) {
    held?.geometry.dispose();
    const count = position.count;
    const positions = new Float32Array(count * 3);
    const vertex = new Vector3();
    const surface = object as unknown as InstanceType<typeof Mesh>;
    const sample = surface.getVertexPosition ?? Mesh.prototype.getVertexPosition;
    for (let at = 0; at < count; at++) sample.call(surface, at, vertex).toArray(positions, at * 3);
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(positions, 3));
    geometry.setIndex(source.index);
    geometry.setDrawRange(source.drawRange.start, source.drawRange.count);
    POSED_STROKES.set(source, (held = { key, geometry }));
  }
  object.geometry = held.geometry;
  try {
    native.call(object, raycaster, intersects);
  } finally {
    object.geometry = source;
  }
}

/** 🪡️ Picks an authored line in its current morph pose. */
export const raycastWorldMorphLine: InstanceType<typeof LineSegments>["raycast"] = function (this: InstanceType<typeof LineSegments>, raycaster, intersects) {
  raycastWorldStroke(this, LineSegments.prototype.raycast, raycaster, intersects);
};

/** 🎯️ Picks an authored point in its current morph pose. */
export const raycastWorldMorphPoints: InstanceType<typeof Points>["raycast"] = function (this: InstanceType<typeof Points>, raycaster, intersects) {
  raycastWorldStroke(this, Points.prototype.raycast, raycaster, intersects);
};

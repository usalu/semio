/** 👷️ Prepares a static mesh's picking index in slices and delegates exact triangle hits to the scene port. */
import { Box3, BufferAttribute, BufferGeometry, Mesh, ThreeSphere, type Ray } from "@semio-tech/ui-react";
import { WORLD_BVH_TRIANGLES, worldSurfaceRaycast } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { raycastWorldSurfaceIndexV1, worldAffineLocalRayV1, worldRayMeetsBoundsV1, worldSurfaceIndexV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import type { WorldPickGateV1 } from "../../🛑️pick-gate/🟦️.ts";

type Geometry = InstanceType<typeof BufferGeometry>;
type SurfaceMesh = InstanceType<typeof Mesh>;
type Raycast = SurfaceMesh["raycast"];
type Revision = { readonly position: BufferAttribute; readonly positionVersion: number; readonly index: Geometry["index"]; readonly indexVersion: number; readonly revision: number };

const revisions = new WeakMap<Geometry, Revision>();

function staticSurface(geometry: Geometry): Revision | null {
  const position = geometry.getAttribute("position");
  const index = geometry.getIndex();
  if (!(position instanceof BufferAttribute) || position.itemSize !== 3 || position.normalized || (index?.count ?? position.count) < 3 * WORLD_BVH_TRIANGLES || geometry.morphAttributes.position?.length || geometry.hasAttribute("skinIndex")) return null;
  const previous = revisions.get(geometry);
  const positionVersion = position.version;
  const indexVersion = index?.version ?? 0;
  if (previous?.position === position && previous.positionVersion === positionVersion && previous.index === index && previous.indexVersion === indexVersion) return previous;
  const current = { position, positionVersion, index, indexVersion, revision: (previous?.revision ?? -1) + 1 };
  revisions.set(geometry, current);
  return current;
}

function localRay(mesh: SurfaceMesh, ray: Ray) {
  return worldAffineLocalRayV1(mesh.matrixWorld.elements, {
    origin: [ray.origin.x, ray.origin.y, ray.origin.z],
    direction: [ray.direction.x, ray.direction.y, ray.direction.z],
  });
}

function boundsOf(box: InstanceType<typeof Box3>) {
  return new Float64Array([box.min.x, box.min.y, box.min.z, box.max.x, box.max.y, box.max.z]);
}

export function createWorldStaticSurfacePickerV1(gate: WorldPickGateV1, geometry: Geometry) {
  let unregister: (() => void) | undefined;
  let prepared: { readonly source: Revision; readonly job: ReturnType<typeof worldSurfaceIndexV1> } | undefined;
  const probeGeometry = new BufferGeometry();
  const probeSphere = new ThreeSphere();
  const probeBox = new Box3();
  let probe: SurfaceMesh | undefined;

  function onSurfaceMesh(mesh: SurfaceMesh | null) {
    unregister?.();
    unregister = undefined;
    if (!mesh || !staticSurface(geometry)) return;

    unregister = gate.register((ray, signal) => {
      const source = staticSurface(mesh.geometry);
      if (!source || !mesh.visible) return null;
      const local = localRay(mesh, ray);
      if (!local) return null;
      const job = prepared?.source === source ? prepared.job : undefined;
      if (job?.index) return null;
      const bounds = job?.root ?? (source.revision === 0 && geometry.boundingBox ? boundsOf(geometry.boundingBox) : null);
      if (bounds && !worldRayMeetsBoundsV1(bounds, local)) return null;
      const opened = worldSurfaceIndexV1(geometry, source.revision, () => ({ positions: source.position.array, indices: source.index?.array ?? null }), signal);
      prepared = { source, job: opened };
      return opened.index ? null : opened;
    });
  }

  const raycast: Raycast = function (this: SurfaceMesh, raycaster, intersects) {
    const source = staticSurface(this.geometry);
    if (!source) return worldSurfaceRaycast.call(this, raycaster, intersects);
    const index = prepared?.source === source ? prepared.job.index : null;
    const local = localRay(this, raycaster.ray);
    if (!index || !local) return;

    const triad = this.geometry.drawRange;
    if (triad.start % 3 || Array.isArray(this.material) && this.geometry.groups.some(group => group.start % 3 || group.count % 3)) {
      return Mesh.prototype.raycast.call(this, raycaster, intersects);
    }
    probe ??= new Mesh(probeGeometry, this.material);
    probe.material = this.material;
    probe.matrixWorld.copy(this.matrixWorld);
    probeGeometry.attributes = this.geometry.attributes;
    probeGeometry.groups = this.geometry.groups;
    probeGeometry.setIndex(source.index);
    const root = index.boxes;
    probeBox.min.set(root[0]!, root[1]!, root[2]!);
    probeBox.max.set(root[3]!, root[4]!, root[5]!);
    probeGeometry.boundingSphere = probeBox.getBoundingSphere(probeSphere);

    let best: (typeof intersects)[number] | undefined;
    const hits: typeof intersects = [];
    raycastWorldSurfaceIndexV1(index, local, (distance, triangle) => {
      const at = triangle * 3;
      if (distance < raycaster.near || distance > raycaster.far || at < triad.start || at >= triad.start + triad.count) return false;
      probeGeometry.setDrawRange(at, Math.min(3, triad.start + triad.count - at));
      Mesh.prototype.raycast.call(probe!, raycaster, hits);
      best = hits[0] ?? best;
      const accepted = hits.length !== 0;
      hits.length = 0;
      return accepted;
    });
    if (best) intersects.push({ ...best, object: this });
  };

  return { onSurfaceMesh, raycast };
}

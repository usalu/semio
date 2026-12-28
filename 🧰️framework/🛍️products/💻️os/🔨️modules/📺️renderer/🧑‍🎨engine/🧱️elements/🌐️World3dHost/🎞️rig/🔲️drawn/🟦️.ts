/** 🔲️ What the rest of the host must know about playback: which instances a clip moves (they are never batched), and the
 * scene as drawn, so selection fit and marquee follow the pose instead of the records.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; compared with three.js in `🧪️tests/🔲️drawn`.
 */
import type { Group, Object3D, BufferGeometry } from "@semio-tech/ui-react";
import { type WorldInstanceRecord, type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { readRigLane } from "../🧬️lane/🟦️.ts";

const MARKED = new WeakMap<WorldInstanceRecord, WorldInstanceRecord>();

/** 🏃️ The same records with those a clip or skin moves marked `animated`; unchanged records keep their identity. */
export function rigAnimatedInstances(records: readonly WorldInstanceRecord[], rigJson: string | undefined): readonly WorldInstanceRecord[] {
  const lane = readRigLane(rigJson).lane;
  if (!lane) return records;
  const moving = new Set(lane.clips.flatMap((clip) => clip.channels.filter((channel) => channel.path !== "weights").map((channel) => channel.node)));
  for (const at of lane.order) if (moving.has(lane.nodes[at]!.parent)) moving.add(at);
  const nodes = new Set([...moving].map((at) => lane.nodes[at]!.id));
  const skinned = new Set(lane.bindings.map((binding) => binding.instance));
  if (nodes.size === 0 && skinned.size === 0) return records;
  return records.map((record) => {
    if (!skinned.has(record.id) && !nodes.has(record.id.slice(0, record.id.lastIndexOf("-")))) return record;
    let marked = MARKED.get(record);
    if (!marked) MARKED.set(record, (marked = { ...record, animated: true }));
    return marked;
  });
}

function corners(root: Object3D): number[] {
  const out: number[] = [];
  root.traverse((object) => {
    const mesh = object as Object3D & { isMesh?: boolean; geometry?: BufferGeometry };
    if (!mesh.isMesh || !mesh.geometry) return;
    if (!mesh.geometry.boundingBox) mesh.geometry.computeBoundingBox();
    const { min, max } = mesh.geometry.boundingBox!;
    for (let corner = 0; corner < 8; corner += 1) out.push(corner & 1 ? max.x : min.x, corner & 2 ? max.y : min.y, corner & 4 ? max.z : min.z);
  });
  return out;
}

/** 🫧️ Records as the posed scene draws them: a moved instance takes its drawn matrix, a deformed one also the corners of
 * its drawn box. Without a pose the inputs come back as they are. */
export function worldDrawnScene(group: Group | null, instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[]): { readonly instances: WorldInstanceRecord[]; readonly meshes: WorldMeshRecord[] } {
  const posed = new Map<string, Object3D>();
  for (const root of (group?.userData.world3dPosedRoots as ReadonlySet<Object3D> | undefined) ?? []) if (root.userData.world3dPosed) posed.set(root.userData.world3dInstanceId as string, root);
  if (posed.size === 0) return { instances: instances as WorldInstanceRecord[], meshes: meshes as WorldMeshRecord[] };
  const boxes: WorldMeshRecord[] = [];
  const drawn = instances.map((instance) => {
    const root = posed.get(instance.id);
    if (!root) return instance;
    root.updateWorldMatrix(true, true);
    const matrix = root.matrixWorld.toArray();
    if (root.userData.world3dPosed !== "deformed") return { ...instance, matrix };
    const meshId = `drawn:${instance.id}`;
    boxes.push({ id: meshId, data: { positions: corners(root), normals: [], indices: [] } });
    return { ...instance, meshId, matrix };
  });
  return { instances: drawn, meshes: boxes.length ? [...meshes, ...boxes] : (meshes as WorldMeshRecord[]) };
}

/** 🔢️ Instances placed by a column-major `matrix`: the pose the other layers read from it, the root that draws it and
 * the gizmo preview that keeps its shear.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | instance-layers}; compared with three.js in `🧪️tests/🔢️instance-matrix`.
 */
import { Matrix4, Quaternion, Vector3, type Group } from "@semio-tech/ui-react";
import { type WorldInstanceRecord } from "../../🔭️scene-schema/🟦️.ts";
import { applyGumballLivePreviewPoseToObject3D, type WorldGumballLivePose } from "../../🧮️gumball-math/🟦️.ts";

type Root = Group;

const determinant3 = (m: readonly number[]): number => m[0]! * (m[5]! * m[10]! - m[9]! * m[6]!) - m[4]! * (m[1]! * m[10]! - m[9]! * m[2]!) + m[8]! * (m[1]! * m[6]! - m[5]! * m[2]!);

/** 🪞️ Whether the matrix turns triangles inside out. */
export function worldMatrixMirrors(matrix: readonly number[]): boolean {
  return determinant3(matrix) < 0;
}

/** 📐️ The position, rotation and scale closest to `matrix`; a flattened matrix keeps its place and axis lengths. */
export function worldInstanceRootPoseV1(matrix: readonly number[]): WorldGumballLivePose {
  const position = new Vector3();
  const quaternion = new Quaternion();
  const scale = new Vector3();
  if (Math.abs(determinant3(matrix)) > 1e-12) new Matrix4().fromArray(matrix as number[]).decompose(position, quaternion, scale);
  else {
    position.set(matrix[12]!, matrix[13]!, matrix[14]!);
    scale.set(Math.hypot(matrix[0]!, matrix[1]!, matrix[2]!), Math.hypot(matrix[4]!, matrix[5]!, matrix[6]!), Math.hypot(matrix[8]!, matrix[9]!, matrix[10]!));
  }
  return { position: [position.x, position.y, position.z], quaternion: [quaternion.x, quaternion.y, quaternion.z, quaternion.w], scale: [scale.x, scale.y, scale.z] };
}

const DERIVED = new WeakMap<WorldInstanceRecord, WorldInstanceRecord>();

/** 🪪️ Every matrix instance also carries the pose framing, presence and the gizmo read; one derived record per source record. */
export function worldInstancesWithMatrixPose(records: readonly WorldInstanceRecord[]): readonly WorldInstanceRecord[] {
  if (!records.some((record) => record.matrix)) return records;
  return records.map((record) => {
    if (!record.matrix) return record;
    let derived = DERIVED.get(record);
    if (!derived) {
      const pose = worldInstanceRootPoseV1(record.matrix);
      DERIVED.set(record, (derived = { ...record, position: pose.position, rotation: pose.quaternion, scale: pose.scale }));
    }
    return derived;
  });
}

const composed = (pose: WorldGumballLivePose): Matrix4 => new Matrix4().compose(new Vector3(...pose.position), new Quaternion(...pose.quaternion), new Vector3(...pose.scale));

/** 📌️ Makes `root` draw `matrix` exactly, or lets it compose its own pose again without one. */
export function bindWorldInstanceRootMatrix(root: Root, matrix: readonly number[] | undefined): void {
  if (!matrix) {
    if (!root.userData.world3dMatrix) return;
    delete root.userData.world3dMatrix;
    root.matrixAutoUpdate = true;
    return;
  }
  root.userData.world3dMatrix = matrix;
  root.matrixAutoUpdate = false;
  const pose = worldInstanceRootPoseV1(matrix);
  root.position.set(...pose.position);
  root.quaternion.set(...pose.quaternion);
  root.scale.set(...pose.scale);
  root.matrix.fromArray(matrix as number[]);
  root.matrixWorldNeedsUpdate = true;
  root.updateMatrixWorld(true);
}

/** ✍️ Writes a gizmo preview pose: a matrix root moves by the change from its own pose, so shear and mirror survive. */
export function writeWorldInstanceRootPose(root: Root, pose: WorldGumballLivePose): void {
  const matrix = root.userData.world3dMatrix as readonly number[] | undefined;
  if (matrix) {
    const base = composed(worldInstanceRootPoseV1(matrix));
    if (base.determinant() !== 0) root.matrix.copy(composed(pose).multiply(base.invert()).multiply(new Matrix4().fromArray(matrix as number[])));
    root.matrixWorldNeedsUpdate = true;
  }
  applyGumballLivePreviewPoseToObject3D(root, pose);
}

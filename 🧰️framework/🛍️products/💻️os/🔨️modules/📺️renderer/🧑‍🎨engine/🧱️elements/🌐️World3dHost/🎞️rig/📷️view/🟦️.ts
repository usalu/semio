/** 📷️ The frustum of a glTF camera in a viewport of a given aspect: the whole authored picture stays visible, including the
 * infinite perspective specified by glTF when a camera has no far plane.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; compared with three.js in `🧪️tests/🎭️stage`.
 */
import type { Matrix4 } from "@semio-tech/ui-react";
import { type RigCamera, type RigLane } from "../🧬️lane/🟦️.ts";

export type RigFrustum = { readonly orthographic: boolean; readonly left: number; readonly right: number; readonly top: number; readonly bottom: number; readonly near: number; readonly far: number };

export function rigFrustum(camera: RigCamera, aspect: number): RigFrustum {
  const view = aspect > 0 && Number.isFinite(aspect) ? aspect : 1;
  const orthographic = camera.type === "orthographic";
  let height = orthographic ? Math.abs(camera.ymag) : camera.znear * Math.tan(camera.yfov / 2);
  const authored = orthographic ? Math.abs(camera.xmag / camera.ymag) : camera.aspectRatio;
  if (authored !== null && authored > view) height *= authored / view;
  const width = height * view;
  return { orthographic, left: -width, right: width, top: height, bottom: -height, near: camera.znear, far: camera.zfar ?? Infinity };
}

/** 🌌️ Writes the glTF camera projection in WebGL clip space, including the infinite-far limit. */
export function applyRigFrustum(matrix: Matrix4, frustum: RigFrustum): void {
  const { orthographic, left, right, top, bottom, near, far } = frustum;
  if (orthographic) {
    matrix.makeOrthographic(left, right, top, bottom, near, far);
  } else if (far === Infinity) {
    matrix.set(
      2 * near / (right - left), 0, (right + left) / (right - left), 0,
      0, 2 * near / (top - bottom), (top + bottom) / (top - bottom), 0,
      0, 0, -1, -2 * near,
      0, 0, -1, 0,
    );
  } else {
    matrix.makePerspective(left, right, top, bottom, near, far);
  }
}


const sameTuple = (left: readonly number[], right: readonly number[]): boolean =>
  left.length === right.length && left.every((value, at) => value === right[at]);

function sameCameraPath(left: RigLane, right: RigLane, leftNode: number, rightNode: number): boolean {
  while (leftNode >= 0 && rightNode >= 0) {
    const a = left.nodes[leftNode];
    const b = right.nodes[rightNode];
    if (!a || !b || !sameTuple(a.translation, b.translation) || !sameTuple(a.rotation, b.rotation) || !sameTuple(a.scale, b.scale)) return false;
    leftNode = a.parent;
    rightNode = b.parent;
  }
  return leftNode === rightNode;
}

function uniqueCamera(previous: RigLane, selected: RigCamera, next: RigLane): RigCamera | undefined {
  let match: RigCamera | undefined;
  for (const camera of next.cameras) {
    if (camera.name !== selected.name || camera.type !== selected.type || camera.znear !== selected.znear || camera.zfar !== selected.zfar) continue;
    if (camera.type === "perspective" ? camera.yfov !== selected.yfov || camera.aspectRatio !== selected.aspectRatio : camera.xmag !== selected.xmag || camera.ymag !== selected.ymag) continue;
    if (!sameCameraPath(previous, next, selected.node, camera.node)) continue;
    if (match) return undefined;
    match = camera;
  }
  return match;
}

/** 🪪️ Follows a camera through index changes when its name, projection and node path identify it uniquely. */
export function reconcileRigCamera(previous: RigLane | null, next: RigLane | null, selectedId: string | null): string | null {
  if (!previous || !next || selectedId === null) return null;
  if (selectedId.startsWith("camera-lineage-")) return next.cameras.some(camera => camera.id === selectedId) ? selectedId : null;
  if (previous.nodes.length === next.nodes.length && previous.cameras.length === next.cameras.length &&
    previous.cameras.every((camera, at) => camera.id === next.cameras[at]?.id)) {
    return next.cameras.some(camera => camera.id === selectedId) ? selectedId : null;
  }
  const selected = previous.cameras.find(camera => camera.id === selectedId);
  return selected && uniqueCamera(previous, selected, previous) ? uniqueCamera(previous, selected, next)?.id ?? null : null;
}

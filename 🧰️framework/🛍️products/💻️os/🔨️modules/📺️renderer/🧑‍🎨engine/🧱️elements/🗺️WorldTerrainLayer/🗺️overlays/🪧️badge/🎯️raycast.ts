/** 🎯️ Picking order for badges drawn over the surface: what is seen on top is hit first. */
import type { Object3D } from "@semio-tech/ui-react";

const ON_TOP = 1e-6;

/** 🥇️ An `Object3D.raycast` that keeps the object's own hit test but sorts its hits before the surface behind or below them. */
export function raycastOnTop(this: Object3D, raycaster: Parameters<Object3D["raycast"]>[0], hits: Parameters<Object3D["raycast"]>[1]): void {
  const before = hits.length;
  (Object.getPrototypeOf(this) as Object3D).raycast.call(this, raycaster, hits);
  for (let at = before; at < hits.length; at += 1) hits[at]!.distance *= ON_TOP;
}

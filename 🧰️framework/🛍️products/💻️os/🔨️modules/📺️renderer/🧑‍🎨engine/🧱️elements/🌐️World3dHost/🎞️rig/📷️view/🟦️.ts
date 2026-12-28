/** 📷️ The frustum of a glTF camera in a viewport of a given aspect: the whole authored picture stays visible, and a
 * camera without far plane gets a distant one.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; compared with three.js in `🧪️tests/🎭️stage`.
 */
import { type RigCamera } from "../🧬️lane/🟦️.ts";

export type RigFrustum = { readonly orthographic: boolean; readonly left: number; readonly right: number; readonly top: number; readonly bottom: number; readonly near: number; readonly far: number };

export function rigFrustum(camera: RigCamera, aspect: number): RigFrustum {
  const view = aspect > 0 && Number.isFinite(aspect) ? aspect : 1;
  const orthographic = camera.type === "orthographic";
  let height = orthographic ? Math.abs(camera.ymag) : camera.znear * Math.tan(camera.yfov / 2);
  const authored = orthographic ? Math.abs(camera.xmag / camera.ymag) : camera.aspectRatio;
  if (authored !== null && authored > view) height *= authored / view;
  const width = height * view;
  return { orthographic, left: -width, right: width, top: height, bottom: -height, near: camera.znear, far: camera.zfar ?? Math.max(camera.znear * 1e5, 1e4) };
}

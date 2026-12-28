/** 🛤️ Projects the authored movement curve as a read-only 3D overlay.
 * @see ../../🚶️movement/🟦️.ts */
import { rayOf, type CameraState } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import type { FlowProjection } from "../../../🌊️flow/🖌️overlay/🟦️.ts";
import { routeVertices, type Route } from "../../🚶️movement/🟦️.ts";

/** 📍️ Project the sampled route, starting a new path after a point behind the camera. */
export function routeOverlayPath(route: Route, projection: Pick<FlowProjection, "project">): string {
  if ((route.path?.length ?? 0) === 0) return "";
  const out: [number, number] = [0, 0];
  const segments: string[] = [];
  let visible = false;
  for (const { point } of routeVertices(route)) {
    if (!projection.project({ x: point.xM, y: 0, z: point.zM }, out)) { visible = false; continue; }
    segments.push(`${visible ? "L" : "M"}${Math.round(out[0] * 100) / 100},${Math.round(out[1] * 100) / 100}`);
    visible = true;
  }
  return segments.join("");
}

/** 🌐️ Intersects a viewer ray with the ground, converting renderer axes to staffage coordinates. */
export function groundPoint(ray: { readonly origin: readonly number[]; readonly direction: readonly number[] }): { readonly xM: number; readonly zM: number } | null {
  const [x, y, z] = ray.origin, [dx, dy, dz] = ray.direction;
  if (![x, y, z, dx, dy, dz].every(Number.isFinite) || Math.abs(dy!) < 1e-8) return null;
  const distance = -y! / dy!;
  if (!Number.isFinite(distance) || distance < 0) return null;
  return { xM: z! + distance * dz!, zM: x! + distance * dx! };
}

/** 🌍️ Intersects a viewport-relative pointer with the ground through the current camera. */
export function groundAtClient(camera: CameraState, rect: { readonly left: number; readonly top: number; readonly width: number; readonly height: number }, clientX: number, clientY: number): { readonly xM: number; readonly zM: number } | null {
  if (!(rect.width > 0) || !(rect.height > 0)) return null;
  return groundPoint(rayOf(camera, rect.width / rect.height, 2 * (clientX - rect.left) / rect.width - 1, 1 - 2 * (clientY - rect.top) / rect.height));
}

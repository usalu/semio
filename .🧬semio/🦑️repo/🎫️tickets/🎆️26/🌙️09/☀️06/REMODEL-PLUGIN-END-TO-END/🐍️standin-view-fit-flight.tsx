/** 🎥️ Stand-in for `World3dHost/🔍️view-fit`: Shift+1 frames everything and Shift+2 the selection, with a short camera flight. */
import { useEffect, useRef, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { Box3, Vector3, type Group } from "@semio-tech/ui-react";
import { type WorldCameraState } from "@semio-tech/framework/infinite/world/r3f";
import { canvasFitKeyScopeV1 } from "../../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import { useFrame, useThree } from "../🎨️mesh-render/🟦️.tsx";
import { fitCameraFromBounds, world3dBoundsRadius, WORLD3D_FRAME_BOUNDS_MARGIN, type WorldInstanceRecord, type WorldMeshData, type WorldParsedCameraState } from "../🔭️scene-schema/🟦️.ts";

export const WORLD_VIEW_FLIGHT_MS = 300;

type Point = readonly [number, number, number];
export type WorldViewBounds = Readonly<{ minimum: Point; maximum: Point }>;

/** 🔄️ Rotates a point by a unit quaternion `[x, y, z, w]`. */
function rotated([px, py, pz]: Point, [x, y, z, w]: readonly [number, number, number, number]): Point {
  const tx = 2 * (y * pz - z * py), ty = 2 * (z * px - x * pz), tz = 2 * (x * py - y * px);
  return [px + w * tx + (y * tz - z * ty), py + w * ty + (z * tx - x * tz), pz + w * tz + (x * ty - y * tx)];
}

/** 📦️ The box around the selected instances' placed meshes; `null` while none of them is selected. */
export function worldSelectionBounds(instances: readonly WorldInstanceRecord[], meshes: readonly (WorldMeshData & { readonly id?: string })[], selectedIds: readonly string[]): WorldViewBounds | null {
  const selected = new Set(selectedIds);
  const minimum: [number, number, number] = [Infinity, Infinity, Infinity];
  const maximum: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const instance of instances) {
    if (!instance.selected && !selected.has(instance.id)) continue;
    const origin = instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0];
    const positions = meshes.find((mesh) => mesh.id === instance.meshId)?.positions ?? [];
    for (let at = 0; at < Math.max(positions.length, 3); at += 3) {
      const scaled: Point = [0, 1, 2].map((axis) => (positions[at + axis] ?? 0) * (instance.scale?.[axis] ?? 1)) as unknown as Point;
      const local = instance.rotation ? rotated(scaled, instance.rotation) : scaled;
      for (const axis of [0, 1, 2] as const) {
        minimum[axis] = Math.min(minimum[axis], origin[axis] + local[axis]);
        maximum[axis] = Math.max(maximum[axis], origin[axis] + local[axis]);
      }
    }
  }
  return Number.isFinite(minimum[0]) ? { minimum, maximum } : null;
}

export function WorldViewFit({ hostRef, groupRef, instances, meshes, selectedIds, camera, onFitted }: {
  readonly hostRef: RefObject<HTMLElement | null>;
  readonly groupRef: RefObject<Group | null>;
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshes: readonly (WorldMeshData & { readonly id?: string })[];
  readonly selectedIds: readonly string[];
  readonly camera: WorldParsedCameraState;
  readonly onFitted: (state: WorldCameraState) => void;
}): null {
  const { camera: sceneCamera, controls, invalidate, size } = useThree();
  const flight = useRef<{ started: number; from: [Vector3, Vector3]; to: [Vector3, Vector3]; fitted: WorldCameraState } | null>(null);
  const latest = useRef({ instances, meshes, selectedIds, camera });
  latest.current = { instances, meshes, selectedIds, camera };
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const scope = canvasFitKeyScopeV1(event, hostRef.current);
      const { instances, meshes, selectedIds, camera } = latest.current;
      const group = groupRef.current;
      if (!scope || !group) return;
      const box = scope === "all" ? new Box3().setFromObject(group) : null;
      const bounds = box ? (box.isEmpty() ? null : { minimum: box.min.toArray(), maximum: box.max.toArray() }) : worldSelectionBounds(instances, meshes, selectedIds);
      if (!bounds) return;
      event.preventDefault();
      const center: Point = [0, 1, 2].map((axis) => (bounds.minimum[axis]! + bounds.maximum[axis]!) / 2) as unknown as Point;
      const fit = fitCameraFromBounds(center, Math.max(world3dBoundsRadius(bounds.minimum, bounds.maximum), 0.5), camera, WORLD3D_FRAME_BOUNDS_MARGIN, size.width / Math.max(size.height, 1));
      const orbit = controls as { target: Vector3 } | null;
      const still = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
      flight.current = {
        started: performance.now() - (still ? WORLD_VIEW_FLIGHT_MS : 0),
        from: [sceneCamera.position.clone(), orbit?.target.clone() ?? new Vector3(...camera.target)],
        to: [new Vector3(...fit.position), new Vector3(...fit.target)],
        fitted: { ...camera, position: fit.position, target: fit.target, zoom: fit.zoom },
      };
      invalidate();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [hostRef, groupRef, sceneCamera, controls, invalidate, size]);
  useFrame(() => {
    const current = flight.current;
    if (!current) return;
    const linear = Math.min(1, (performance.now() - current.started) / WORLD_VIEW_FLIGHT_MS);
    const eased = linear * linear * (3 - 2 * linear);
    const orbit = controls as { target: Vector3; update?: () => void } | null;
    const target = current.from[1].clone().lerp(current.to[1], eased);
    sceneCamera.position.copy(current.from[0]).lerp(current.to[0], eased);
    orbit?.target.copy(target);
    if (orbit) orbit.update?.();
    else sceneCamera.lookAt(target);
    if (linear === 1) {
      flight.current = null;
      onFitted(current.fitted);
    }
    invalidate();
  });
  return null;
}

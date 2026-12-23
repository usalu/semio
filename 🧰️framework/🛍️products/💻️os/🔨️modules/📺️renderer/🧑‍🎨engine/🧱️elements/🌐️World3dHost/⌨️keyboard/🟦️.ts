import type { WorldInstanceRecord } from "../🔭️scene-schema/🟦️.ts";

/** 🎯️ The visible, distinct targets in authored instance order. */
export function gridTargets(instances: readonly WorldInstanceRecord[], granularity: string) {
  const seen = new Set<string>();
  return instances.flatMap((instance) => {
    const id = instance.interactionId || instance.id;
    const kind = instance.interactionGranularityId || granularity;
    const key = JSON.stringify([kind, id]);
    if (!id || instance.disabled || instance.provisional || seen.has(key)) return [];
    seen.add(key);
    return [{ id, granularity: kind, label: instance.label || id }];
  });
}

/** ⌨️ Moves the focus cursor within the authored list. */
export function gridKeyIndex(index: number, count: number, key: string): number | null {
  if (count === 0) return null;
  const current = Math.max(0, Math.min(index, count - 1));
  switch (key) {
    case "Home": return 0;
    case "End": return count - 1;
    case "ArrowLeft": case "ArrowUp": return Math.max(0, current - 1);
    case "ArrowRight": case "ArrowDown": return Math.min(count - 1, current + 1);
    default: return null;
  }
}

export type WorldKeyboardCameraV1 = { readonly position: readonly [number, number, number]; readonly target: readonly [number, number, number]; readonly up?: readonly [number, number, number] };

/** 🧭️ What one key of a focused world surface does to the camera, in the drag pixels of the wgpu twin `world3d_keyboard_navigation`: arrows orbit by 15°, Shift and arrows pan by a tenth of the distance, `+` and `-` zoom by 1.2. */
export function worldKeyboardNavigationV1(key: string, shift: boolean): { readonly orbit: readonly [number, number] } | { readonly pan: readonly [number, number] } | { readonly zoom: number } | null {
  if (key === "+" || key === "=") return { zoom: 1 / 1.2 };
  if (key === "-") return { zoom: 1.2 };
  const side = key === "ArrowLeft" ? -1 : key === "ArrowRight" ? 1 : 0;
  const lift = key === "ArrowUp" ? 1 : key === "ArrowDown" ? -1 : 0;
  if (side === 0 && lift === 0) return null;
  return shift ? { pan: [side / 10, lift / 10] } : { orbit: [-side * (Math.PI / 12), lift * (Math.PI / 12)] };
}

/** 🎥️ The camera after one navigation key, orbiting about the target with Z up; `null` when the key is not one. */
export function worldKeyboardCameraV1(camera: WorldKeyboardCameraV1, key: string, shift: boolean): { readonly position: [number, number, number]; readonly target: [number, number, number] } | null {
  const step = worldKeyboardNavigationV1(key, shift);
  if (!step) return null;
  const offset = [0, 1, 2].map((at) => camera.position[at]! - camera.target[at]!) as [number, number, number];
  const distance = Math.hypot(...offset) || 1;
  let yaw = Math.atan2(offset[1], offset[0]);
  let pitch = Math.asin(Math.max(-1, Math.min(1, offset[2] / distance)));
  let reach = distance;
  const target: [number, number, number] = [...camera.target];
  if ("orbit" in step) {
    yaw += step.orbit[0];
    pitch = Math.max(-1.5, Math.min(1.5, pitch + step.orbit[1]));
  } else if ("zoom" in step) reach = Math.max(0.5, Math.min(500, distance * step.zoom));
  const at = (): [number, number, number] => [target[0] + reach * Math.cos(pitch) * Math.cos(yaw), target[1] + reach * Math.cos(pitch) * Math.sin(yaw), target[2] + reach * Math.sin(pitch)];
  if ("pan" in step) {
    const right: [number, number, number] = [-Math.sin(yaw), Math.cos(yaw), 0];
    const up: [number, number, number] = [-Math.sin(pitch) * Math.cos(yaw), -Math.sin(pitch) * Math.sin(yaw), Math.cos(pitch)];
    for (const axis of [0, 1, 2] as const) target[axis] += (right[axis] * step.pan[0] + up[axis] * step.pan[1]) * distance;
  }
  return { position: at(), target };
}

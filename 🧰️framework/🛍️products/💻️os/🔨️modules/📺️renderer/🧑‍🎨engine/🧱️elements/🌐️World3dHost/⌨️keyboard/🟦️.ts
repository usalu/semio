import { keybindingControlIdV1 } from "../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { keyboardEventMatchesChord, type KeyboardEventLike } from "../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import type { AppArgumentKeybindingV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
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

/** 🔗️ Whether the editor binds the pressed chord, the person's overrides applied: then the key is the editor's and no view control takes it. */
export function editorBindsKeyV1(event: KeyboardEventLike, bindings: readonly AppArgumentKeybindingV1[], overrides: ReadonlyMap<string, string>): boolean {
  return bindings.some((binding) => (overrides.get(keybindingControlIdV1(binding.action.action, binding.action.args)) ?? binding.keys).split(",").some((chord) => keyboardEventMatchesChord(event, chord.trim().toLowerCase())));
}

/** 🎹️ Localized keyboard navigation help for the focusable world viewport. */
export const WORLD_CAMERA_KEYBOARD_HINT_V1 = {
  en: "Alt+arrow keys orbit. Alt+Shift+arrow keys pan. Plus and minus zoom.",
  de: "Alt+Pfeiltasten drehen die Ansicht. Alt+Umschalt+Pfeiltasten verschieben sie. Plus und Minus zoomen.",
};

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

/** ⏱️ A run of arrow keys ends, and becomes one edit, this long after the last key. */
export const NUDGE_BURST_MS = 300;

/** 📏️ The step of one arrow key where the app names none; Shift takes ten of them. */
export const NUDGE_STEP_V1 = 1;

/** 🐾️ How far an arrow key moves the selection: left and right along X, up and down along Y. */
export function worldNudgeDeltaV1(key: string, shift: boolean, step: number = NUDGE_STEP_V1): readonly [number, number, number] | null {
  const far = shift ? step * 10 : step;
  if (key === "ArrowLeft") return [-far, 0, 0];
  if (key === "ArrowRight") return [far, 0, 0];
  if (key === "ArrowUp") return [0, far, 0];
  return key === "ArrowDown" ? [0, -far, 0] : null;
}

/** 🎛️ Leaves owned and composition keys with their existing editor handler. */
export function worldKeyboardEligibleV1(input: { readonly bound: boolean; readonly prevented: boolean; readonly composing: boolean }): boolean {
  return !input.bound && !input.prevented && !input.composing;
}

type WorldViewportKeyRouteV1 =
  | { readonly kind: "none" | "editor" | "camera" }
  | { readonly kind: "nudge"; readonly delta: readonly [number, number, number] };

/** 🎹️ Resolves the focused viewport's keyboard edit or camera gesture. */
export function routeWorldViewportKeyV1(event: KeyboardEvent, viewport: HTMLElement, canvas: HTMLCanvasElement | null, bound: boolean, selectionMovable: boolean, step?: number): WorldViewportKeyRouteV1 {
  if (bound) return { kind: "editor" };
  const onViewport = event.target === viewport || (canvas !== null && viewport.contains(canvas) && (event.target === canvas || event.target === canvas.parentElement));
  if (!onViewport || event.ctrlKey || event.metaKey || !worldKeyboardEligibleV1({ bound, prevented: event.defaultPrevented, composing: event.isComposing })) return { kind: "none" };
  if (selectionMovable && !event.altKey) {
    const delta = worldNudgeDeltaV1(event.key, event.shiftKey, step);
    if (delta) return { kind: "nudge", delta };
  }
  if ((!event.altKey || event.key.startsWith("Arrow")) && worldKeyboardNavigationV1(event.key, event.shiftKey)) return { kind: "camera" };
  return { kind: "none" };
}

/** 🚶️ Collects a run of arrow keys and hands the whole move over once, so that it is one step to undo. */
export function createNudgeBurstV1<Target>(send: (target: Target, delta: readonly [number, number, number]) => void, owns: () => boolean = () => true, ms: number = NUDGE_BURST_MS) {
  let pending: { readonly target: Target; readonly delta: [number, number, number] } | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const cancel = (): void => {
    clearTimeout(timer);
    pending = null;
  };
  const flush = (): void => {
    const due = pending;
    cancel();
    if (due !== null && owns() && due.delta.some((value) => value !== 0)) send(due.target, due.delta);
  };
  return {
    canContinue: () => pending !== null && owns(),
    flush,
    cancel,
    add: (target: Target, delta: readonly [number, number, number]): void => {
      if (pending !== null && JSON.stringify(pending.target) !== JSON.stringify(target)) flush();
      const before = pending?.delta ?? [0, 0, 0];
      pending = { target, delta: [before[0] + delta[0], before[1] + delta[1], before[2] + delta[2]] };
      clearTimeout(timer);
      timer = setTimeout(flush, ms);
    },
  };
}

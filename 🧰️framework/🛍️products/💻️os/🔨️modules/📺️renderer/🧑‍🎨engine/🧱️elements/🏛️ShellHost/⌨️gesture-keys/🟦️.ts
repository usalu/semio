/** ⌨️ Keys of a canvas: what Escape, Backspace, Delete, Tab and Space do while a gesture runs or Tab has a target. Twin fixture: `🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json`. */

import { editorInputOwner } from "../../⌨️editor-input/🟦️.ts";

/** 🔎️ What a canvas holds right now: a running gesture, and whether Tab has a target on it. */
export type GestureProbeV1 = () => { readonly running: boolean; readonly cycle: boolean };

const probesByShell = new WeakMap<object, Map<string, Set<GestureProbeV1>>>();

/** 📡️ Registers one canvas of `windowId` and returns its removal. */
export function registerGestureProbeV1(windowId: string, probe: GestureProbeV1, shell: object): () => void {
  const probes = probesByShell.get(shell) ?? new Map<string, Set<GestureProbeV1>>();
  probesByShell.set(shell, probes);
  const owners = probes.get(windowId) ?? new Set<GestureProbeV1>();
  probes.set(windowId, owners.add(probe));
  return () => {
    owners.delete(probe);
    if (owners.size === 0 && probes.get(windowId) === owners) probes.delete(windowId);
  };
}

/** 🎯️ Only the addressed window can report a running gesture. */
export function windowGestureRunningV1(windowId: string | null | undefined, shell: object): boolean {
  if (!windowId) return false;
  for (const probe of probesByShell.get(shell)?.get(windowId) ?? []) if (probe().running) return true;
  return false;
}

/** 🧭️ Selects the first addressed window whose canvas holds a running gesture. */
export function gestureWindowV1(windowIds: readonly (string | null | undefined)[], shell: object): string | null {
  return windowIds.find(id => windowGestureRunningV1(id, shell)) ?? null;
}

/** 🔁️ Whether Tab has a target on the canvas of `windowId`. */
export function cycleWindowV1(windowId: string | null, shell: object): boolean {
  return windowId !== null && [...(probesByShell.get(shell)?.get(windowId) ?? [])].some((probe) => probe().cycle);
}

/** 🖼️ The window of the drawing surface `target` is focused in, `null` off any drawing surface. */
export function drawingSurfaceWindowV1(target: EventTarget | null): string | null {
  return target && "closest" in target ? ((target as Element).closest("[data-drawing-surface]")?.getAttribute("data-window-instance-id") ?? null) : null;
}

/** 🎯️ The mounted window addressed by a typed entry, drawing surface or keyboard focus. */
export function gestureInputWindowV1(mounted: readonly string[], focused: string | null | undefined, entry: string | null, surface: string | null): string | null {
  const windowId = entry ?? surface ?? focused ?? null;
  return windowId !== null && mounted.includes(windowId) ? windowId : null;
}

/** 🪛️ Whether Escape has a tool to leave: any armed utility but `select`, which is the resting one, so Escape under it reaches the app's own binding. */
export function escapeLeavesUtilityV1(utility: string | null | undefined): boolean {
  return !!utility && utility !== "select";
}

/** 🛡️ Whether a canvas uses Escape itself, ahead of every open pane and panel: a gesture runs, or the focused drawing surface has a tool to leave. */
export function canvasKeepsEscapeV1(state: Readonly<{ running: boolean; surface: boolean; utility: string }>): boolean {
  return state.running || (state.surface && escapeLeavesUtilityV1(state.utility));
}

export type GestureKeyStateV1 = {
  readonly key: string;
  readonly modified: boolean;
  readonly running: boolean;
  /** 🪛️ The armed utility of the addressed window, empty when none. */
  readonly utility: string;
  /** ✏️ A text field has the focus. */
  readonly editable: boolean;
  /** ⌨️ That text field is the window's own typed entry line. */
  readonly entry: boolean;
  /** 🔑️ The gesture action the pressed chord is bound to, `null` when none. */
  readonly bound: string | null;
  readonly declaresEscape: boolean;
  readonly declaresBack: boolean;
  /** 🖼️ A drawing surface has the focus. */
  readonly surface: boolean;
  /** 🔁️ That canvas says Tab has a target. */
  readonly cycle: boolean;
  /** ↩️ The entry line has a value before this one to go back to. */
  readonly previous: boolean;
};

/** 🧭️ `continue` is ordinary shortcut handling, `native` leaves the key to the browser, `tap` fires `bound` on release unless the pointer was used meanwhile, `swallow` drops the key. */
export type GestureKeyDecisionV1 =
  | { readonly kind: "continue" }
  | { readonly kind: "native" }
  | { readonly kind: "swallow" }
  | { readonly kind: "dispatch" | "tap"; readonly actionId: string }
  | { readonly kind: "cancel-then-disarm"; readonly actionId: string };

/** 🔢️ A key that starts or continues a typed value. */
const ENTRY_VALUE_KEY = /^[\d.,-]$/u;

/** 🧭️ Routes one keydown by the gesture state. Escape cancels through `canvasEscape`, or through the gesture action a window binds to it. While a gesture runs, a digit, point, comma or minus is its typed value, not a shortcut. */
export function resolveGestureKeyV1(state: GestureKeyStateV1): GestureKeyDecisionV1 {
  const { key, running, bound } = state;
  if (state.editable) {
    if (state.entry && key === "Tab" && (running || state.cycle)) {
      if (state.modified) return running && state.previous ? { kind: "dispatch", actionId: "gesturePrevious" } : { kind: "native" };
      return bound !== null ? { kind: "dispatch", actionId: bound } : { kind: "native" };
    }
    if (!(running && state.entry && key === "Escape")) return { kind: "native" };
  }
  if (running && !state.modified && ENTRY_VALUE_KEY.test(key)) return { kind: "native" };
  const cancel = key !== "Escape" || state.modified ? null : state.declaresEscape ? "canvasEscape" : bound;
  if (cancel !== null) {
    if (running) return { kind: "dispatch", actionId: cancel };
    if (state.utility !== "" && state.utility !== "select") return { kind: "cancel-then-disarm", actionId: cancel };
    if (state.cycle) return { kind: "dispatch", actionId: cancel };
  }
  if (running && !state.modified && (key === "Backspace" || key === "Delete")) return key === "Backspace" && state.declaresBack ? { kind: "dispatch", actionId: "gestureBack" } : { kind: "swallow" };
  if (key === "Tab" && state.surface && state.modified) return { kind: "native" };
  if (key === "Tab" && bound !== null) return state.surface && state.cycle ? { kind: "dispatch", actionId: bound } : { kind: "native" };
  if (key === " " && !state.modified && bound !== null) return { kind: "tap", actionId: bound };
  return { kind: "continue" };
}

/** ⏯️ A Space gesture can finish once, in the shell and mounted window that received the press. */
export function createGestureTapV1() {
  let pending: { windowId: string; kind: string; run: () => void } | undefined;
  return {
    hold(windowId: string, kind: string, run: () => void) {
      pending = { windowId, kind, run };
    },
    cancel() {
      pending = undefined;
    },
    release(ownsInput: boolean, windowId: string | null, kind: string | undefined): boolean {
      const tap = pending;
      pending = undefined;
      if (!ownsInput || !tap || tap.windowId !== windowId || tap.kind !== kind) return false;
      tap.run();
      return true;
    },
  };
}

/** 🖼️ Focuses a pressed drawing surface while preserving an active entry in the same window. */
export function focusDrawingSurfaceV1(surface: HTMLElement): void {
  const entry = surface.ownerDocument.activeElement?.closest(`${GESTURE_ENTRY_SELECTOR}, [data-text-edit]`);
  if (entry) {
    if (surface.contains(entry)) return;
    const owner = surface.closest('[data-slot="window"]') ?? editorInputOwner(surface);
    const entryOwner = entry.closest('[data-slot="window"]') ?? editorInputOwner(entry);
    if (owner !== null && owner === entryOwner) return;
  }
  surface.focus({ preventScroll: true });
}

/** 🧾️ The typed entry line of a window. */
export const GESTURE_ENTRY_SELECTOR = '[data-slot="search"]';

/** 🪟️ The window whose entry line `target` is in, read from the drawing surface beside it, `null` elsewhere. */
export function entryWindowV1(target: EventTarget | null): string | null {
  if (!target || !("closest" in target) || !(target as Element).closest(GESTURE_ENTRY_SELECTOR)) return null;
  return (target as Element).closest('[data-slot="window-body"]')?.querySelector("[data-drawing-surface]")?.getAttribute("data-window-instance-id") ?? null;
}

/** 👣️ How many values each window's entry line has stepped past, so Shift+Tab goes back only while there is one. */
export function createEntryStepsV1() {
  const depth = new Map<string, number>();
  return {
    previous: (windowId: string | null): boolean => (depth.get(windowId ?? "") ?? 0) > 0,
    step: (windowId: string, by: 1 | -1): void => void depth.set(windowId, Math.max(0, (depth.get(windowId) ?? 0) + by)),
    reset: (windowId?: string): void => (windowId === undefined ? depth.clear() : void depth.delete(windowId)),
  };
}

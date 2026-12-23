/** ⌨️ Stand-in for `ShellHost/⌨️gesture-keys`: which window a gesture key belongs to and what the key does there. */

export type GestureProbeStateV1 = Readonly<{ running: boolean; cycle: boolean }>;

const probes = new Map<string, Set<() => GestureProbeStateV1>>();

/** 📡️ Registers who knows whether window `windowId` runs a gesture or offers Tab targets; returns its removal. */
export function registerGestureProbeV1(windowId: string, probe: () => GestureProbeStateV1): () => void {
  const set = probes.get(windowId) ?? new Set();
  probes.set(windowId, set.add(probe));
  return () => {
    set.delete(probe);
    if (set.size === 0 && probes.get(windowId) === set) probes.delete(windowId);
  };
}

const probed = (windowId: string | null | undefined, key: keyof GestureProbeStateV1): boolean => [...(probes.get(windowId ?? "") ?? [])].some((probe) => probe()[key]);

/** 🏃️ The first candidate window that runs a gesture. */
export function gestureWindowV1(candidates: readonly (string | null | undefined)[]): string | null {
  return candidates.find((id): id is string => probed(id, "running")) ?? null;
}

/** 🔁️ Whether Tab has a target to cycle through in `windowId`. */
export function cycleWindowV1(windowId: string | null | undefined): boolean {
  return probed(windowId, "cycle");
}

const elementOf = (target: EventTarget | null): Element | null => (typeof (target as Partial<Element> | null)?.closest === "function" ? (target as Element) : null);

/** 🖼️ The window whose drawing surface holds the event target. */
export function drawingSurfaceWindowV1(target: EventTarget | null): string | null {
  return elementOf(target)?.closest("[data-drawing-surface]")?.getAttribute("data-window-instance-id") || null;
}

/** ✍️ The window whose own command line holds the event target. */
export function entryWindowV1(target: EventTarget | null): string | null {
  return elementOf(target)?.closest('[data-slot="search"]')?.closest('[data-slot="window"]')?.querySelector("[data-drawing-surface]")?.getAttribute("data-window-instance-id") || null;
}

/** 🎯️ Gives a pressed drawing surface the keyboard without scrolling to it. */
export function focusDrawingSurfaceV1(surface: HTMLElement): void {
  if (!surface.contains(surface.ownerDocument.activeElement)) surface.focus({ preventScroll: true });
}

/** 🔢️ Counts the entry fields a window's command line has stepped past, so Shift+Tab knows whether a previous one exists. */
export function createEntryStepsV1() {
  const steps = new Map<string, number>();
  return {
    reset: (windowId: string | null): void => void (windowId === null ? steps.clear() : steps.delete(windowId)),
    previous: (windowId: string | null): boolean => (steps.get(windowId ?? "") ?? 0) > 0,
    step: (windowId: string, direction: 1 | -1): void => void steps.set(windowId, Math.max(0, (steps.get(windowId) ?? 0) + direction)),
  };
}

export type GestureKeyFactsV1 = Readonly<{ key: string; modified: boolean; running: boolean; utility: string; editable: boolean; entry: boolean; bound: string | null; declaresEscape: boolean; declaresBack: boolean; surface: boolean; cycle: boolean; previous: boolean }>;

/** 🧭️ `native`: the browser keeps the key; `continue`: the ordinary shortcut route decides; `swallow`: nothing else may act; `tap`: fire on release; `dispatch`: fire now. */
export type GestureKeyDecisionV1 = Readonly<{ kind: "native" | "continue" | "swallow" }> | Readonly<{ kind: "tap" | "dispatch"; actionId: string }>;

/** ⚖️ Decides one key press against the gesture state of its window. */
export function resolveGestureKeyV1(facts: GestureKeyFactsV1): GestureKeyDecisionV1 {
  const { key, running, bound, entry } = facts;
  const dispatch = (actionId: string): GestureKeyDecisionV1 => ({ kind: "dispatch", actionId });
  if (facts.editable && !entry) return { kind: "continue" };
  if (key === "Escape") return running && facts.declaresEscape ? dispatch("canvasEscape") : entry ? { kind: "native" } : { kind: "continue" };
  if (key === "Tab") {
    if (entry && facts.modified && facts.previous) return dispatch("gesturePrevious");
    if (bound !== null && (running || facts.cycle) && (facts.surface || entry)) return dispatch(bound);
    return { kind: entry || facts.surface ? "native" : "continue" };
  }
  if (entry) return { kind: "native" };
  if (key === " " && bound !== null && !facts.modified && (facts.surface || running)) return { kind: "tap", actionId: bound };
  if (running && (key === "Backspace" || key === "Delete")) return facts.declaresBack ? dispatch("gestureBack") : { kind: "swallow" };
  if (running && bound !== null) return dispatch(bound);
  return { kind: "continue" };
}

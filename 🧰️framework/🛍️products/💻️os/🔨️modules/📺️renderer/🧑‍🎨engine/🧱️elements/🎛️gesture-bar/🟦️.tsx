/** 🎛️ The on-screen keys of a canvas gesture for touch: what Escape, Backspace, Tab, Space, Enter and Shift do with a keyboard. */
import { SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import { useEffect, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";

export type GestureCommandIdV1 = "cancel" | "back" | "next" | "mirror" | "done";
export type GestureCommandV1 = Readonly<{ id: GestureCommandIdV1; actionId: string; label: string }>;

/** 🗝️ The gesture commands a window's app declares, in bar order: cancel, back, next and mirror by their action ids, done as whatever Enter is bound to. */
export function gestureCommandsOfActionsV1(app: Readonly<{ keybindings: readonly Readonly<{ keys: string; action: Readonly<{ action: string }> }>[]; actions: readonly Readonly<{ id: string; label: string }>[] }>): readonly GestureCommandV1[] {
  const done = app.keybindings.find((binding) => binding.keys === "enter")?.action.action;
  return ([["cancel", "canvasEscape"], ["back", "gestureBack"], ["next", "gestureNext"], ["mirror", "gestureMirror"], ["done", done]] as const).flatMap(([id, actionId]) => {
    const action = actionId === undefined ? undefined : app.actions.find((entry) => entry.id === actionId);
    return action ? [{ id, actionId: action.id, label: action.label }] : [];
  });
}

export type GestureCommandSourceV1 = (windowId: string) => readonly (GestureCommandV1 & Readonly<{ run: () => void }>)[];

const sources = new Set<GestureCommandSourceV1>();
const listeners = new Set<() => void>();
const additive = new Set<string>();
let touchY: number | null = null;
const changed = (): void => listeners.forEach((listener) => listener());

/** 📡️ Registers who knows a window's gesture commands (the shell) and returns its removal. */
export function registerGestureCommandSourceV1(source: GestureCommandSourceV1): () => void {
  sources.add(source);
  changed();
  return () => {
    sources.delete(source);
    changed();
  };
}

/** ➕️ Whether a touch in `windowId` adds to the selection, the bar's stand-in for Shift. */
export function touchAddsToSelectionV1(windowId: string | null | undefined): boolean {
  return additive.has(windowId ?? "");
}

function setAdditive(windowId: string, value: boolean): void {
  if (additive.has(windowId) === value) return;
  if (value) additive.add(windowId);
  else additive.delete(windowId);
  changed();
}

/** 👆️ Remembers where the last touch was, `null` once a mouse or pen is used; presses on a bar do not move it. */
function notePointer(event: PointerEvent): void {
  if ((event.target as Element | null)?.closest?.("[data-gesture-bar]")) return;
  const next = event.pointerType === "touch" ? event.clientY : null;
  if (next === touchY) return;
  touchY = next;
  changed();
}

if (typeof window !== "undefined") {
  window.addEventListener("pointerdown", notePointer, true);
  window.addEventListener("pointermove", notePointer, true);
}

const subscribe = (listener: () => void): (() => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

/** ➕️ {@link touchAddsToSelectionV1} as reactive state. */
export function useTouchAddsToSelectionV1(windowId: string | null | undefined): boolean {
  return useSyncExternalStore(subscribe, () => touchAddsToSelectionV1(windowId), () => touchAddsToSelectionV1(windowId));
}

/** 🎛️ The bar, after touch input only, on the half of the surface the finger is not on: the gesture keys while a gesture runs or Tab has a target,
 * else "add to selection" and "clear selection" while the select tool shows a selection (`clear` given). */
export function GestureBarV1({ windowId, running, cycle, clear, surface }: Readonly<{ windowId: string | null | undefined; running: boolean; cycle: boolean; clear?: () => void; surface: { readonly current: Element | null } }>) {
  const y = useSyncExternalStore(subscribe, () => touchY, () => touchY);
  const adds = useTouchAddsToSelectionV1(windowId);
  useSyncExternalStore(subscribe, () => sources.size, () => sources.size);
  const title = useLabel("ui.host.gestureBar");
  const addLabel = useLabel("ui.host.gestureAdd");
  const clearLabel = useLabel("ui.host.gestureClear");
  const gesture = running || cycle;
  const shown = Boolean(windowId) && (gesture || clear !== undefined) && y !== null;
  useEffect(() => {
    if (!shown && windowId) setAdditive(windowId, false);
  }, [shown, windowId]);
  if (!shown) return null;
  const rect = surface.current?.getBoundingClientRect();
  const top = rect !== undefined && y > rect.top + rect.height / 2;
  const commands = gesture ? [...sources].flatMap((source) => source(windowId!)).filter((command) => running || (command.id !== "back" && command.id !== "done")) : [];
  const cell = { type: "button", "data-slot": "shared-border-row-cell", "data-shared-border-cell": "", className: "flex min-h-11 min-w-11 items-center px-3 py-1 text-sm aria-pressed:font-semibold aria-pressed:underline" } as const;
  return (
    <div className="pointer-events-none absolute inset-x-0 z-50 flex justify-center px-2" style={top ? { top: "calc(var(--window-frame-top-clearance, 0px) + var(--spacing-single))" } : { bottom: "calc(var(--window-frame-bottom-clearance, 0px) + var(--spacing-single))" }}>
      <SharedBorderRow overlay="chip" role="toolbar" aria-label={title} data-gesture-bar={top ? "top" : "bottom"} className="pointer-events-auto max-w-full flex-wrap select-none" onPointerDown={(event) => event.stopPropagation()} onPointerMove={(event) => event.stopPropagation()} onPointerUp={(event) => event.stopPropagation()} onContextMenu={(event) => { event.preventDefault(); event.stopPropagation(); }}>
        {commands.map((command) => (
          <button key={command.id} {...cell} data-gesture-command={command.id} onClick={command.run}>
            {command.label}
          </button>
        ))}
        <button {...cell} data-gesture-command="add" aria-pressed={adds} onClick={() => setAdditive(windowId!, !adds)}>
          {addLabel}
        </button>
        {!gesture && (
          <button {...cell} data-gesture-command="clear" onClick={clear}>
            {clearLabel}
          </button>
        )}
      </SharedBorderRow>
    </div>
  );
}

/** 🎛️ The on-screen keys of a canvas gesture for touch: what Escape, Backspace, Tab, Space, Enter and Shift do with a keyboard. */
import { SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import { useEffect, useState, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";

export type GestureCommandIdV1 = "cancel" | "back" | "next" | "mirror" | "done";
export type GestureCommandV1 = Readonly<{ id: GestureCommandIdV1; actionId: string; label: string }>;

/** ⌨️ An effective shortcut may offer Enter alongside other chords. */
export function gestureEnterV1(keys: string): boolean {
  return keys.split(",").some(key => key.trim().toLowerCase() === "enter");
}

const gestureBackspaceV1 = (keys: string): boolean => keys.split(",").some(key => key.trim().toLowerCase() === "backspace");

/** 🧷️ Keeps the action and arguments associated with the gesture key. */
export function gestureCommandBindingV1<T extends Readonly<{ keys: string; action: Readonly<{ action: string }> }>>(bindings: readonly T[], command: GestureCommandV1): T | undefined {
  const matches = bindings.filter(binding => binding.action.action === command.actionId);
  return command.id === "done" ? matches.find(binding => gestureEnterV1(binding.keys)) ?? matches[0] : command.id === "back" ? matches.find(binding => gestureBackspaceV1(binding.keys)) ?? matches[0] : matches[0];
}

/** 🗝️ The gesture commands a window's app declares, in bar order: cancel, next and mirror by their action ids, back and done by their declared gesture actions, otherwise by Backspace and Enter. */
export function gestureCommandsOfActionsV1(app: Readonly<{ keybindings: readonly Readonly<{ keys: string; action: Readonly<{ action: string }> }>[]; actions: readonly Readonly<{ id: string; label: string }>[] }>): readonly GestureCommandV1[] {
  const done = app.actions.find(action => action.id === "canvasCommitDraft")?.id ?? app.keybindings.find((binding) => gestureEnterV1(binding.keys) && app.actions.some(action => action.id === binding.action.action))?.action.action;
  const back = ["gestureBack", "canvasDraftBackspace"].find(id => app.actions.some(action => action.id === id)) ?? app.keybindings.find((binding) => gestureBackspaceV1(binding.keys) && app.actions.some(action => action.id === binding.action.action))?.action.action;
  return ([["cancel", "canvasEscape"], ["back", back], ["next", "gestureNext"], ["mirror", "gestureMirror"], ["done", done]] as const).flatMap(([id, actionId]) => {
    const action = actionId === undefined ? undefined : app.actions.find((entry) => entry.id === actionId);
    return action ? [{ id, actionId: action.id, label: action.label }] : [];
  });
}

export type GestureCommandSourceV1 = (windowId: string) => readonly (GestureCommandV1 & Readonly<{ run: () => void }>)[];

function createGestureStore() {
  const listeners = new Set<() => void>();
  return {
    source: undefined as GestureCommandSourceV1 | undefined,
    additive: new Set<string>(),
    changed: () => listeners.forEach(listener => listener()),
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
}

const stores = new WeakMap<object, ReturnType<typeof createGestureStore>>();

function gestureStore(owner: object) {
  let store = stores.get(owner);
  if (!store) {
    store = createGestureStore();
    stores.set(owner, store);
  }
  return store;
}

/** 📡️ The mounted shell supplies the commands for its own windows. */
export function registerGestureCommandSourceV1(source: GestureCommandSourceV1, owner: object): () => void {
  const store = gestureStore(owner);
  store.source = source;
  store.changed();
  return () => {
    if (store.source !== source) return;
    store.source = undefined;
    store.changed();
  };
}

/** ➕️ Reports the local touch equivalent of Shift for a window. */
export function touchAddsToSelectionV1(windowId: string | null | undefined, owner: object): boolean {
  return !!windowId && gestureStore(owner).additive.has(windowId);
}

function setAdditive(owner: object, windowId: string, value: boolean): void {
  const store = gestureStore(owner);
  if (store.additive.has(windowId) === value) return;
  if (value) store.additive.add(windowId);
  else store.additive.delete(windowId);
  store.changed();
}

/** 🪟️ Observes selection mode within this shell and window. */
export function useTouchAddsToSelectionV1(windowId: string | null | undefined, owner: object): boolean {
  return useSyncExternalStore(gestureStore(owner).subscribe, () => touchAddsToSelectionV1(windowId, owner), () => false);
}

/** 🎛️ The bar, after touch input only, on the half of the surface the finger is not on: the gesture keys while a gesture runs or Tab has a target,
 * else "add to selection" and "clear selection" while the select tool shows a selection (`clear` given). */
export function GestureBarV1({ owner, windowId, running, cycle, clear, surface }: Readonly<{ owner: object; windowId: string | null | undefined; running: boolean; cycle: boolean; clear?: () => void; surface: { readonly current: Element | null } }>) {
  const [side, setSide] = useState<"top" | "bottom" | null>(null);
  useEffect(() => setSide(null), [owner, windowId]);
  const store = gestureStore(owner);
  const source = useSyncExternalStore(store.subscribe, () => store.source, () => undefined);
  const adds = useTouchAddsToSelectionV1(windowId, owner);
  useEffect(() => {
    const host = surface.current;
    if (!host) return;
    const notePointer = (event: Event) => {
      const { target, pointerType, clientY } = event as PointerEvent;
      if (target instanceof Element && target.closest("[data-gesture-bar], [data-surface-control]")) return;
      if (pointerType !== "touch") return setSide(null);
      const rect = host.getBoundingClientRect();
      setSide(clientY > rect.top + rect.height / 2 ? "top" : "bottom");
    };
    host.addEventListener("pointerdown", notePointer, true);
    host.addEventListener("pointermove", notePointer, true);
    return () => {
      host.removeEventListener("pointerdown", notePointer, true);
      host.removeEventListener("pointermove", notePointer, true);
    };
  }, [surface, owner, windowId]);
  const title = useLabel("ui.host.gestureBar");
  const addLabel = useLabel("ui.host.gestureAdd");
  const clearLabel = useLabel("ui.host.gestureClear");
  const gesture = running || cycle;
  const shown = Boolean(windowId) && (gesture || clear !== undefined) && side !== null;
  useEffect(() => {
    if (!shown || !windowId) return;
    return () => setAdditive(owner, windowId, false);
  }, [shown, owner, windowId]);
  if (!shown || !windowId) return null;
  const top = side === "top";
  const commands = gesture && source ? source(windowId).filter(command => running || (command.id !== "back" && command.id !== "done")) : [];
  const cell = { type: "button", "data-slot": "shared-border-row-cell", "data-shared-border-cell": "", className: "flex min-h-11 min-w-11 max-w-full items-center justify-center [overflow-wrap:anywhere] px-3 py-1 text-sm aria-pressed:font-semibold aria-pressed:underline" } as const;
  return (
    <div className="pointer-events-none absolute inset-x-0 z-50 flex max-h-[calc(100%_-_var(--window-frame-top-clearance,0px)_-_var(--window-frame-bottom-clearance,0px))] justify-center" style={top ? { top: "var(--window-frame-top-clearance, 0px)" } : { bottom: "var(--window-frame-bottom-clearance, 0px)" }}>
      <SharedBorderRow wrap scrollable overlay="chip" role="toolbar" aria-label={title} data-gesture-bar={top ? "top" : "bottom"} className="pointer-events-auto select-none" onPointerDown={(event) => event.stopPropagation()} onPointerMove={(event) => event.stopPropagation()} onPointerUp={(event) => event.stopPropagation()} onContextMenu={(event) => { event.preventDefault(); event.stopPropagation(); }}>
        {commands.map((command) => (
          <button key={command.id} {...cell} data-gesture-command={command.id} onClick={command.run}>
            {command.label}
          </button>
        ))}
        <button {...cell} data-gesture-command="add" aria-pressed={adds} onClick={() => setAdditive(owner, windowId, !adds)}>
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

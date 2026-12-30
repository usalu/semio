/** 🌳️ Owns the panel ghost and interaction command contexts that drag surfaces, trees and layouts share. */
import { selectionToggleModifierV1 } from "../../🔨️modules/🔤️keybinding-text-interpretation/🟦️.ts";
import * as React from "react";
import { shellOwnsInputV1, useShellScopeOptional } from "../🐚️ShellScope/🟦️.tsx";
import { shellInputRootV1 } from "../../🔨️modules/🐚️shell-input/🟦️.ts";
import { type MergeMode } from "@semio-tech/framework-interaction";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { createDOMEventBinding } from "../../🔨️modules/👂️dom-event-binding/🟦️.ts";
import { useLevel } from "../🌈️Surface/🟦️.tsx";
import { markGhostTreeInteraction, resolveHoverRow } from "../🌳️Tree/🧭️hover-path/🟦️.ts";

/**
 * 🎯️ The ONE modifier→merge policy for `🕹️interaction`'s `nextSelection`/`nextHover` picks — every
 * surface (Tree rows, the Shell, canvas/world hosts) routes its raw pointer/keyboard modifiers through
 * this single mapping instead of hand-rolling shift/ctrl/alt checks per surface: shift → `"range"`,
 * mod/ctrl/cmd → `"invertive"`, alt → `"subtractive"`, no modifier → `"replace"`. Priority is shift, then
 * ctrl/meta, then alt — a chord that holds more than one of these picks the first that matches, so shift
 * always wins a range pick even with ctrl also held. Shares its `MergeMode` vocabulary with
 * `marqueeModeFromModifiers` above (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM W3a
 * collapsed the old, differently-prioritized `SelectionMergeMode` duplicate into this one) — the two
 * functions differ only in priority/never-range, matching their different gestures (marquee drag vs.
 * click-select).
 */
export function interactionMergeFromModifiers(modifiers: { readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean; readonly altKey?: boolean }): MergeMode {
  if (modifiers.shiftKey === true) return "range";
  if (selectionToggleModifierV1(modifiers)) return "invertive";
  if (modifiers.altKey === true) return "subtractive";
  return "replace";
}

// Global ghost mode hides open panel/pane chrome during interactions; navbar/footer panel toggles stay visible.

const PANEL_GHOST_MOVE_THRESHOLD_PX = 4;

/** 👻️ Global ghost session API (begin/end while dragging or editing). The value never changes identity: `active` is read live, and only the regions that dim ({@link GhostRegionShell}) subscribe to it through {@link usePanelGhostActive}, so a drag that starts or ends a session re-renders those shells and no consumer of begin/end (every tree, ring and dock). */
export interface PanelGhostValue {
  readonly active: boolean;
  readonly begin: (target: EventTarget | null) => void;
  readonly end: () => void;
}

/** 🔔️ The one place the ghost flag lives: a store the dimming regions subscribe to, never React state of the provider. */
export interface PanelGhostStore {
  active: boolean;
  readonly listeners: Set<() => void>;
}

export const createPanelGhostStore = (): PanelGhostStore => ({ active: false, listeners: new Set() });

/** 📣️ Sets the flag and tells the subscribers once, only when it changed. */
export function setPanelGhostActive(store: PanelGhostStore, active: boolean): void {
  if (store.active === active) return;
  store.active = active;
  for (const listener of [...store.listeners]) listener();
}

type PanelGhostContextValue = PanelGhostValue & { readonly store: PanelGhostStore };

const PanelGhostContext = reactHostPort.createContext<PanelGhostContextValue | undefined>(undefined);

/** 🪝️ Returns the enclosing ghost controller when inside {@link GhostProvider}. */
export const usePanelGhost = (): PanelGhostValue | undefined => reactHostPort.useContext(PanelGhostContext);

/** 👁️ Whether a ghost session runs; re-renders only the component that asks. */
export function usePanelGhostActive(): boolean {
  const store = reactHostPort.useContext(PanelGhostContext)?.store;
  return reactHostPort.useSyncExternalStore(
    (listener) => {
      store?.listeners.add(listener);
      return () => void store?.listeners.delete(listener);
    },
    () => store?.active ?? false,
    () => false,
  );
}

export interface InteractionCommands {
  setActiveInteraction: (elementId?: string, interactionId?: string) => void;
}

export const InteractionContext = reactHostPort.createContext<InteractionCommands | undefined>(undefined);

export const ActiveInteractionContext = reactHostPort.createContext<string | undefined>(undefined);

export const useInteractionCommands = () => reactHostPort.useContext(InteractionContext);

type GhostController = PanelGhostContextValue & {
  readonly commands: InteractionCommands;
  readonly activeInteraction?: string;
};

function findGhostRegionAncestor(target: Element): Element | null {
  let node: Element | null = target;
  while (node) {
    if (node.hasAttribute("data-ghost-region")) return node;
    node = node.parentElement;
  }
  return null;
}

/** 📐️ Pane/panel/mode edge resize is layout chrome, not a canvas ghost interaction. */
function isChromeResizeHandleTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  const slotted = target.closest("[data-slot]");
  if (!slotted) return false;
  const slot = slotted.getAttribute("data-slot") ?? "";
  return slot === "pane-resize-handle" || slot === "panel-resize-handle" || slot === "resizable-handle" || slot === "resizable-corner" || slot.startsWith("window-measures-resize");
}

/** 🪄️ Keeps automatic ghosting on interaction surfaces and direct tree rows, not nested UI controls. */
export function shouldBeginAutomaticGhostInteraction(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (isChromeResizeHandleTarget(target)) return false;
  const region = findGhostRegionAncestor(target);
  const dimmed = target.closest("[data-dim]");
  if (!dimmed || (region && !region.contains(dimmed))) return true;
  if (!region) return false;
  return resolveHoverRow(target as HTMLElement, region as HTMLElement) === dimmed;
}

function useGhostController(): GhostController {
  const root = useShellScopeOptional()?.rootRef;
  const store = reactHostPort.useMemo(createPanelGhostStore, []);
  const [activeInteraction, setActiveInteractionState] = reactHostPort.useState<string | undefined>(undefined);
  const activeMarkedRefs = reactHostPort.useRef<HTMLElement[]>([]);
  const retireAutomatic = reactHostPort.useRef<(() => void) | null>(null);

  const clearActiveMarks = reactHostPort.useCallback(() => {
    for (const el of activeMarkedRefs.current) {
      el.removeAttribute("data-active-interaction");
      el.removeAttribute("data-active-ancestor");
    }
    activeMarkedRefs.current = [];
  }, []);

  const startSession = reactHostPort.useCallback(
    (target: EventTarget | null) => {
      clearActiveMarks();
      setPanelGhostActive(store, true);
      if (!target || !(target instanceof Element)) return;
      const region = findGhostRegionAncestor(target);
      if (!region) return;
      activeMarkedRefs.current = markGhostTreeInteraction(target, region);
    },
    [clearActiveMarks, store],
  );

  const finishSession = reactHostPort.useCallback(() => {
    clearActiveMarks();
    setPanelGhostActive(store, false);
    setActiveInteractionState(undefined);
  }, [clearActiveMarks, store]);

  const begin = reactHostPort.useCallback((target: EventTarget | null) => {
    retireAutomatic.current?.();
    startSession(target);
  }, [startSession]);

  const end = reactHostPort.useCallback(() => {
    retireAutomatic.current?.();
    finishSession();
  }, [finishSession]);

  const setActiveInteraction = reactHostPort.useCallback(
    (elementId?: string, interactionId?: string) => {
      if (interactionId) {
        setActiveInteractionState(interactionId);
        const el = elementId ? document.getElementById(elementId) : null;
        begin(el);
        return;
      }
      end();
    },
    [begin, end],
  );

  const commands = reactHostPort.useMemo<InteractionCommands>(() => ({ setActiveInteraction }), [setActiveInteraction]);

  reactHostPort.useEffect(() => {
    const bindings = createDOMEventBinding();
    let pointer: { id: number; x: number; y: number; target: EventTarget | null; dragging: boolean } | null = null;
    let frame: number | null = null;
    let automatic = false;
    const retire = () => {
      if (frame !== null) cancelAnimationFrame(frame);
      pointer = null;
      frame = null;
      automatic = false;
    };
    retireAutomatic.current = retire;
    const flush = () => {
      frame = null;
      if (pointer?.dragging) {
        automatic = true;
        startSession(pointer.target);
      } else if (automatic) {
        automatic = false;
        finishSession();
      }
    };
    const schedule = () => {
      if (frame !== null) return;
      if (document.hidden || typeof requestAnimationFrame !== "function") return flush();
      frame = requestAnimationFrame(flush);
    };
    const release = (event: Event) => {
      if (!pointer || (event.type !== "blur" && (event as PointerEvent).pointerId !== pointer.id)) return;
      pointer = null;
      if (automatic) schedule();
    };
    const onDown = (event: Event) => {
      const { pointerId, button, clientX, clientY, target } = event as PointerEvent;
      if (root ? !shellOwnsInputV1(root.current, target) : shellInputRootV1(target) !== null) return;
      if (button !== 0 || (pointer && pointer.id !== pointerId) || (store.active && !automatic)) return;
      pointer = { id: pointerId, x: clientX, y: clientY, target, dragging: false };
      if (automatic) schedule();
    };
    const onMove = (event: Event) => {
      const { pointerId, buttons, clientX, clientY } = event as PointerEvent;
      if (!pointer || pointer.id !== pointerId) return;
      if (buttons === 0) return release(event);
      if (pointer.dragging) return;
      const dx = clientX - pointer.x;
      const dy = clientY - pointer.y;
      if (dx * dx + dy * dy < PANEL_GHOST_MOVE_THRESHOLD_PX * PANEL_GHOST_MOVE_THRESHOLD_PX) return;
      if (!shouldBeginAutomaticGhostInteraction(pointer.target)) return release(event);
      pointer.dragging = true;
      schedule();
    };
    bindings.listen(document, "pointerdown", onDown, true);
    bindings.listen(document, "pointermove", onMove, true);
    bindings.listen(document, "pointerup", release, true);
    bindings.listen(document, "pointercancel", release, true);
    bindings.listen(window, "blur", release, true);
    return () => {
      retireAutomatic.current = null;
      retire();
      bindings.dispose();
    };
  }, [startSession, finishSession, store, root]);

  return reactHostPort.useMemo(() => ({ get active() { return store.active; }, store, begin, end, commands, activeInteraction }), [activeInteraction, begin, commands, end, store]);
}

/** 🌐️ Mounts shell-local ghost detection and interaction context for layout + panels. */
export const GhostProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const ghost = useGhostController();
  const panelGhostValue = reactHostPort.useMemo<PanelGhostContextValue>(() => ({ get active() { return ghost.store.active; }, store: ghost.store, begin: ghost.begin, end: ghost.end }), [ghost.store, ghost.begin, ghost.end]);
  return (
    <PanelGhostContext.Provider value={panelGhostValue}>
      <InteractionContext.Provider value={ghost.commands}>
        <ActiveInteractionContext.Provider value={ghost.activeInteraction}>{children}</ActiveInteractionContext.Provider>
      </InteractionContext.Provider>
    </PanelGhostContext.Provider>
  );
};

interface GhostRegionShellProps extends React.HTMLAttributes<HTMLDivElement> {
  children?: React.ReactNode;
  /** 🫳️ When true, the region root is click-through while ghosted (panels over canvas). */
  clickThroughWhenGhost?: boolean;
  /** 🌫️ When false, this region stays undimmed during a global ghost session (navbar/footer panel toggles). Default true — open panels/panes hide. */
  sessionGhost?: boolean;
}

/** 🔅️ Ghost region shell: dims {@link data-dim} children when {@link GhostProvider} is active and {@link sessionGhost} is true. */
export const GhostRegionShell = reactHostPort.forwardRef<HTMLDivElement, GhostRegionShellProps>(function GhostRegionShell({ children, className, style, clickThroughWhenGhost = false, sessionGhost = true, ...props }, ref) {
  const ghostActive = usePanelGhostActive() && sessionGhost;
  const mergedStyle = reactHostPort.useMemo(
    () => ({
      ...(style as React.CSSProperties | undefined),
      pointerEvents: clickThroughWhenGhost && ghostActive ? ("none" as const) : undefined,
    }),
    [clickThroughWhenGhost, ghostActive, style],
  );
  return (
    <div ref={ref} data-ghost-region data-ghost={ghostActive ? "true" : undefined} className={className} style={mergedStyle} {...props}>
      {children}
    </div>
  );
});

interface PanelGhostRootProps extends React.HTMLAttributes<HTMLDivElement> {
  children: React.ReactNode;
}

/** 🏠️ Panel shell marked as a ghost region; dims when {@link GhostProvider} session is active. */
export const PanelGhostRoot = reactHostPort.forwardRef<HTMLDivElement, PanelGhostRootProps>(function PanelGhostRoot({ children, className, style, ...props }, ref) {
  const level = useLevel();
  return (
    <GhostRegionShell ref={ref} clickThroughWhenGhost data-level={level} data-elevation-root="" className={className} style={style} {...props}>
      {children}
    </GhostRegionShell>
  );
});

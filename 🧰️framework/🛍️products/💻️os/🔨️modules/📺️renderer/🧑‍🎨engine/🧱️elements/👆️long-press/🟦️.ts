import { captureEditorSurfaceOwner, isEditorControlTarget, isEditorElement } from "../⌨️editor-input/🟦️.ts";

/** 📱️ The shared editor context-menu hold and movement tolerance, also exercised against the native gesture vectors. */
export const EDITOR_TOUCH_MENU_PRESS_V1 = { holdMs: 500, slopPx: 10 } as const;

/** 👆️ A long press: holding one pointer still for `holdMs` fires once; moving beyond `slopPx`, releasing early or cancelling disarms it. */
export type LongPressV1 = Readonly<{ down: (x: number, y: number) => void; move: (x: number, y: number) => void; up: () => void; cancel: () => void }>;

export function createLongPressV1(options: Readonly<{ holdMs: number; slopPx: number; setTimer: (callback: () => void, milliseconds: number) => () => void; onLongPress: (x: number, y: number) => void }>): LongPressV1 {
  let origin: { x: number; y: number } | null = null;
  let disarm: (() => void) | null = null;
  const clear = (): void => {
    disarm?.();
    disarm = null;
    origin = null;
  };
  return {
    down: (x, y) => {
      clear();
      origin = { x, y };
      disarm = options.setTimer(() => {
        const at = origin;
        clear();
        if (at !== null) options.onLongPress(at.x, at.y);
      }, options.holdMs);
    },
    move: (x, y) => {
      if (origin !== null && Math.hypot(x - origin.x, y - origin.y) > options.slopPx) clear();
    },
    up: clear,
    cancel: clear,
  };
}

/** 📱️ Opens a surface's context menu on a held touch, through the same `contextmenu` event a mouse raises. `claim`
 * may take the press for something else; `held` runs once the press has become a menu, so its release must not draw,
 * select or click. A browser that raises its own `contextmenu` on a long press (Android) does not open a second menu. */
export function attachTouchContextMenuV1(surface: HTMLElement, options: Readonly<{ holdMs: number; slopPx: number; claim?: (x: number, y: number) => boolean; held?: () => void }>): () => void {
  const touches = new Set<number>();
  let target: Element = surface;
  let current: ReturnType<typeof captureEditorSurfaceOwner> | null = null;
  let opened = false;
  let raising = false;
  const press = createLongPressV1({
    holdMs: options.holdMs,
    slopPx: options.slopPx,
    setTimer: (callback, milliseconds) => { const handle = setTimeout(callback, milliseconds); return () => clearTimeout(handle); },
    onLongPress: (x, y) => {
      const original = current;
      if (!original?.()) return;
      opened = true;
      options.held?.();
      if (current !== original || !original() || options.claim?.(x, y)) return;
      if (current !== original || !original()) return;
      raising = true;
      target.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: x, clientY: y }));
      raising = false;
    },
  });
  const eligible = (target: EventTarget | null): target is Element => isEditorElement(target) && !isEditorControlTarget(target, surface) && !target.closest("[data-gesture-bar], [data-text-edit], [data-canvas-outline], [data-shell-fault-boundary]");
  const down = (event: PointerEvent): void => {
    if (event.pointerType !== "touch") return;
    touches.add(event.pointerId);
    if (touches.size > 1) {
      current = null;
      return press.cancel();
    }
    opened = false;
    if (!eligible(event.target)) return;
    target = event.target;
    current = captureEditorSurfaceOwner(surface, target);
    press.down(event.clientX, event.clientY);
  };
  const move = (event: PointerEvent): void => {
    if (event.pointerType === "touch" && touches.size === 1 && touches.has(event.pointerId)) press.move(event.clientX, event.clientY);
  };
  const end = (event: PointerEvent): void => {
    if (!touches.delete(event.pointerId)) return;
    press.up();
    current = null;
    target = surface;
  };
  const menu = (event: MouseEvent): void => {
    if (raising || touches.size === 0 || !isEditorElement(event.target)) return;
    const original = current;
    const destination = event.target;
    const allowed = eligible(destination);
    if (!allowed && original === null && !opened) return;
    if (!opened && allowed && original?.(destination)) {
      press.cancel();
      opened = true;
      options.held?.();
      if (current === original && original(destination)) return;
    }
    event.preventDefault();
    event.stopImmediatePropagation();
  };
  const listeners = [["pointerdown", down], ["pointermove", move], ["pointerup", end], ["pointercancel", end], ["contextmenu", menu]] as const;
  for (const [kind, listener] of listeners) surface.addEventListener(kind, listener as EventListener, true);
  const document = surface.ownerDocument;
  const view = document.defaultView;
  const reset = (): void => {
    touches.clear();
    current = null;
    target = surface;
    opened = false;
    press.cancel();
  };
  const visibility = (): void => {
    if (document.visibilityState === "hidden") reset();
  };
  const releases = ["pointerup", "pointercancel"] as const;
  for (const kind of releases) view?.addEventListener(kind, end, true);
  view?.addEventListener("blur", reset);
  document.addEventListener("visibilitychange", visibility);
  return () => {
    reset();
    for (const [kind, listener] of listeners) surface.removeEventListener(kind, listener as EventListener, true);
    for (const kind of releases) view?.removeEventListener(kind, end, true);
    view?.removeEventListener("blur", reset);
    document.removeEventListener("visibilitychange", visibility);
  };
}

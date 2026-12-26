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
  let target: EventTarget = surface;
  let opened = false;
  let raising = false;
  const press = createLongPressV1({
    holdMs: options.holdMs,
    slopPx: options.slopPx,
    setTimer: (callback, milliseconds) => { const handle = setTimeout(callback, milliseconds); return () => clearTimeout(handle); },
    onLongPress: (x, y) => {
      opened = true;
      options.held?.();
      if (options.claim?.(x, y)) return;
      raising = true;
      target.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: x, clientY: y }));
      raising = false;
    },
  });
  const down = (event: PointerEvent): void => {
    if (event.pointerType !== "touch" || (event.target as Element | null)?.closest?.("[data-gesture-bar], [data-text-edit], [data-canvas-outline], [data-shell-fault-boundary]")) return;
    touches.add(event.pointerId);
    opened = false;
    target = event.target ?? surface;
    if (touches.size > 1) press.cancel();
    else press.down(event.clientX, event.clientY);
  };
  const move = (event: PointerEvent): void => {
    if (event.pointerType === "touch" && touches.size === 1) press.move(event.clientX, event.clientY);
  };
  const end = (event: PointerEvent): void => {
    if (!touches.delete(event.pointerId)) return;
    press.up();
  };
  const menu = (event: MouseEvent): void => {
    if (raising || touches.size === 0) return;
    if (opened) {
      event.preventDefault();
      event.stopImmediatePropagation();
      return;
    }
    press.cancel();
    opened = true;
    options.held?.();
  };
  const listeners = [["pointerdown", down], ["pointermove", move], ["pointerup", end], ["pointercancel", end], ["contextmenu", menu]] as const;
  for (const [kind, listener] of listeners) surface.addEventListener(kind, listener as EventListener, true);
  return () => {
    press.cancel();
    for (const [kind, listener] of listeners) surface.removeEventListener(kind, listener as EventListener, true);
  };
}

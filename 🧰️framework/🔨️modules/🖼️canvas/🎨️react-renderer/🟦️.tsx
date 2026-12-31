// #region 🧲️Header
/** 🖼️ `@semio-tech/canvas-react-renderer` — React host for tile-based infinite canvases (WASM bridge supplied by leaf bundles). */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { ContextMenuController, decodeIcon, encodeIcon, reactHostPort, useCanvasAppearanceSync, type ContextMenuItem, type Icon, type IconSelectorMode } from "@semio-tech/ui-react";
import React from "react";
import { GestureRecognizer, PalmGuard, type PinchStep } from "@semio-tech/framework";
import { watchCanvasPixelRatio } from "../📏️pixel-ratio/🟦️.ts";
// #endregion 🔌️Adapters

export {
  ContextMenuController,
  decodeIcon,
  encodeIcon,
  reactHostPort,
  type ContextMenuItem,
  type Icon,
  type IconSelectorMode,
  React,
};

// #region 🔖️EventBinding
export type CanvasListenerTarget = Pick<EventTarget, "addEventListener" | "removeEventListener">;

/** 🎧️ Tracks DOM listeners for deterministic teardown on canvas unmount. */
export class CanvasEventBindingController {
  private readonly cleanups: Array<() => void> = [];

  listen(target: CanvasListenerTarget | null | undefined, kind: string, listener: EventListenerOrEventListenerObject, options?: boolean | AddEventListenerOptions): void {
    if (!target) return;
    target.addEventListener(kind, listener, options);
    this.cleanups.push(() => target.removeEventListener(kind, listener, options));
  }

  dispose(): void {
    while (this.cleanups.length > 0) {
      this.cleanups.pop()?.();
    }
  }
}
// #endregion 🔖️EventBinding

// #region 🔖️CanvasWasmBridge
/** 🌐️ Leaf bundles (e.g. puzzle/2d) implement this against their `cdylib` session type. */
export interface CanvasWasmBridge<Session> {
  ensureLoaded(): Promise<void>;
  createSession(): Session;
}
// #endregion 🔖️CanvasWasmBridge

// #region 🔖️WasmCanvas
/** ⌨️ Modifier keys held during a pointer gesture (shift/ctrl/meta/alt). */
export type CanvasInputModifiers = {
  readonly shift: boolean;
  readonly ctrl: boolean;
  readonly meta: boolean;
  readonly alt: boolean;
  /** ✋️ Space held during a drag; absent otherwise. */
  readonly space?: boolean;
  /** 🖊️ Pen pressure in `0..=1`; absent for every other pointer. */
  readonly pressure?: number;
  /** 👆️ The kind of a pointer that is not a mouse; touch widens what a press can hit. */
  readonly pointerType?: "pen" | "touch";
};

/** 🖊️ One hardware position expressed in logical pixels relative to the canvas. */
export type CanvasInputSampleV1 = Readonly<{ x: number; y: number; modifiers: CanvasInputModifiers }>;

/** ⏳️ How long {@link WasmCanvas} waits for a container that never reports a real layout
 * size before attaching the GPU surface at whatever degenerate size it does report. */
export const DEGENERATE_LAYOUT_ATTACH_MS = 2000;

/** 👆️ A touch press stays unsent until the finger travels this far or lifts, so a pinch, a two-finger pan or a long press never draws. */
export const CANVAS_TOUCH_SLOP_PX = 8;

/** 👆️ Two taps within this time and distance are a double tap. */
export const CANVAS_DOUBLE_TAP = { windowMs: 350, slopPx: 24 } as const;

/** 🙈️ Frame period used while no animation clock is running. */
export const HIDDEN_DEMAND_FRAME_MS = 32;

/** 🐢️ How long a visible page may owe an animation frame before the timer clock runs it. */
export const STALLED_DEMAND_FRAME_MS = 100;

/** 🎞️ Schedules one canvas frame. A hidden/background tab — and any DOM host without an
 * animation clock, e.g. a jsdom test — never runs a frame callback, so an `requestAnimationFrame`-only
 * loop silently stops repainting there; that is the class of defect a blank node-graph window in a
 * hidden tab reduces to. Falls back to the timer clock, which keeps ticking while hidden; a page that
 * reports itself visible but is served a frame only about once a second (a covered or embedded pane)
 * is caught by the same clock. Shared by
 * every wasm surface loop so the fallback lives in exactly one place. */
export function scheduleDemandFrame(tick: () => void): { readonly cancel: () => void } {
  if (globalThis.document?.hidden === true || typeof globalThis.requestAnimationFrame !== "function") {
    const timer = setTimeout(tick, HIDDEN_DEMAND_FRAME_MS);
    return { cancel: () => clearTimeout(timer) };
  }
  let frame = 0;
  const timer = setTimeout(() => {
    cancelAnimationFrame(frame);
    tick();
  }, STALLED_DEMAND_FRAME_MS);
  frame = requestAnimationFrame(() => {
    clearTimeout(timer);
    tick();
  });
  return {
    cancel: () => {
      clearTimeout(timer);
      cancelAnimationFrame(frame);
    },
  };
}

/** ⏱️ A render-on-demand frame clock for one canvas. `invalidate` marks the canvas dirty and paints it at the next
 * frame (any number of invalidations before that frame coalesce into ONE paint); `paintNow` paints synchronously and
 * satisfies every invalidation that preceded it, so a pending frame paints nothing twice; `beginContinuous`/
 * `endContinuous` bracket genuinely continuous work (a gesture whose moves do not invalidate one by one). */
export type DemandFrameSchedulerV1 = {
  invalidate(): void;
  paintNow(): void;
  beginContinuous(reason: string): void;
  endContinuous(reason: string): void;
  dispose(): void;
};

/** 🌗️ The trailing window of a surface whose wasm session eases its own state after an input (a flow graph's or a
 * tiled map's camera settling): it keeps painting this long after its last invalidation. */
export const EASED_SURFACE_TRAILING_WINDOW_MS = 250;

/** 🎚️ Options of {@link createDemandFrameScheduler}. `trailingWindowMs` is an EXPLICIT, bounded animation window:
 * a surface whose wasm session eases state on its own (a camera settling after a gesture) keeps painting that long after
 * its last invalidation. A surface without self-animating state declares none and paints exactly once per demand. */
export type DemandFrameSchedulerOptionsV1 = {
  readonly trailingWindowMs?: number;
};

/** 🪶️ The one render-on-demand scheduler of every wasm canvas surface (flow node-graph, tiled-map,
 * {@link WasmCanvas}); each of them used to run an unconditional animation-frame loop that held the tab at 60 fps
 * fully idle (REDUCE-DEMONSTRATOR-IDLE-MEMORY-FOOTPRINT; ticket 26/09/23 S15 for {@link WasmCanvas}). A frame paints
 * only when the canvas is dirty, a continuous reason is held, or an explicit trailing window runs; a synchronous
 * `paintNow` clears the dirt, so an owner that paints on its own never gets the same frame painted again by the clock
 * (ticket 26/09/23 F1: a typed character cost 2–3 paints of ~90 ms each in the trinity query editor, and a node-graph
 * drag painted every frame twice — once by its own clock, once by the canvas's). */
export function createDemandFrameScheduler(render: () => void, opts?: DemandFrameSchedulerOptionsV1): DemandFrameSchedulerV1 {
  const trailingWindowMs = opts?.trailingWindowMs ?? 0;
  const continuousReasons = new Set<string>();
  let handle: { readonly cancel: () => void } | null = null;
  let trailingUntil = 0;
  let dirty = false;
  let disposed = false;

  const animating = () => continuousReasons.size > 0 || Date.now() < trailingUntil;
  const tick = () => {
    handle = null;
    if (disposed) return;
    if (dirty || animating()) {
      dirty = false;
      render();
    }
    if (animating()) schedule();
  };
  const schedule = () => {
    handle = scheduleDemandFrame(tick);
  };
  const ensureScheduled = () => {
    if (disposed || handle !== null) return;
    schedule();
  };

  return {
    invalidate() {
      dirty = true;
      if (trailingWindowMs > 0) trailingUntil = Date.now() + trailingWindowMs;
      ensureScheduled();
    },
    paintNow() {
      if (disposed) return;
      dirty = false;
      render();
    },
    beginContinuous(reason: string) {
      continuousReasons.add(reason);
      ensureScheduled();
    },
    endContinuous(reason: string) {
      continuousReasons.delete(reason);
      if (continuousReasons.size > 0) return;
      dirty = true;
      if (trailingWindowMs > 0) trailingUntil = Date.now() + trailingWindowMs;
      ensureScheduled();
    },
    dispose() {
      disposed = true;
      continuousReasons.clear();
      handle?.cancel();
      handle = null;
    },
  };
}

/** 🎯️ The owner's handle on a canvas session: every call except `renderFrame` invalidates the canvas (painted once
 * at the next frame, coalesced with every other call before it), and `renderFrame` paints at once and satisfies those
 * invalidations. So a canvas repaints exactly when its owner changed something (a scene sync, a caret, a theme, a camera),
 * never twice for one change, and an idle canvas paints nothing. It replaces an unconditional per-frame repaint that held
 * the main thread at 100 % for every node-graph and text-editor window (measured ticket 26/09/23 S15: an idle trinity jack
 * editor painted its query text at ~98 ms per frame, so every host continuation waited a frame and one retained patch
 * intake took 20 s). */
export function frameDemandingSessionV1<Session extends object>(session: Session, scheduler: Pick<DemandFrameSchedulerV1, "invalidate" | "paintNow">): Session {
  return new Proxy(session, {
    get(target, key) {
      const value: unknown = Reflect.get(target, key, target);
      if (typeof value !== "function") return value;
      const method = value as (...args: unknown[]) => unknown;
      if (key === "renderFrame") return () => scheduler.paintNow();
      return (...args: unknown[]) => {
        scheduler.invalidate();
        return method.apply(target, args);
      };
    },
  });
}

/** 🕸️ Minimal WASM canvas session surface (attach, resize, RAF, optional pointer). */
export interface WasmCanvasSession {
  attachCanvas(canvas: HTMLCanvasElement, logicalW: number, logicalH: number, dpr: number): Promise<unknown>;
  setSize(width: number, height: number, dpr: number): void;
  renderFrame(): void;
  detachGpu?(): void;
  pointerDown?(x: number, y: number, button: number, extend: boolean, modifiers?: CanvasInputModifiers, pointerId?: number): void;
  pointerMove?(x: number, y: number, modifiers?: CanvasInputModifiers, pointerId?: number): void;
  /** 🧵️ Accepts coalesced motion for the active path. Declining it leaves the parent move available. */
  pointerMoveBatch?(samples: readonly CanvasInputSampleV1[]): boolean;
  pointerUp?(x: number, y: number, modifiers?: CanvasInputModifiers, pointerId?: number): void;
  /** 🖱️ Clears hover feedback without ending a gesture held by another input. */
  pointerHoverLeave?(pointerId?: number): void;
  /** 🚫️ The pointer left the canvas, the browser took the pointer (`pointercancel`) or capture was lost
   * mid-gesture. This is a CANCEL, never a release: {@link WasmCanvas} used to map `pointerleave` to
   * `pointerUp`, which forged a `canvasPointerUp` for a gesture the user never ended (and a second one
   * after every real release outside the canvas). A session without a gesture treats it as a no-op. */
  pointerCancel?(pointerId?: number): void;
  /** ✋️ The system, not the person, ended the gesture (`pointercancel`, lost capture, the window left); a session without it gets {@link pointerCancel}. */
  pointerInterrupted?(pointerId?: number): void;
  doubleClick?(x: number, y: number): void;
  /** 🛞️ Distinguishes a wheel notch, a trackpad scroll and a pinch. Returns false when the input makes no visual change. */
  wheel?(x: number, y: number, deltaY: number, input?: { readonly deltaX: number; readonly deltaY: number; readonly deltaMode: number; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly shiftKey: boolean }): boolean | void;
  /** 🤏️ One two-finger step from the shared `👆️gesture` recognizer (surface pixels). A session without it
   * still gets the recognizer's suppression: its single-pointer lane never sees a pinch's contacts. */
  pinch?(step: PinchStep): void;
}

/** 📏️ The live CSS extent and display scale of one mounted canvas. */
export interface WasmCanvasViewport {
  readonly width: number;
  readonly height: number;
  readonly dpr: number;
}

export interface WasmCanvasProps {
  readonly className?: string;
  readonly sessionFactory: () => WasmCanvasSession;
  /** 📸️ The owner's session handle ({@link frameDemandingSessionV1}): calls through it repaint the canvas on demand. */
  readonly onSessionReady?: (session: WasmCanvasSession) => void;
  readonly enablePointer?: boolean;
  readonly onAttachFailure?: (error: unknown) => void;
  /** 📐️ Called after the session took a canvas size and painted it, so the owner repaints what it draws beside the canvas. */
  readonly onResize?: (viewport: WasmCanvasViewport) => void;
  /** 🫥️ The canvas lost its context; whether its physical pointer was already interrupted. */
  readonly onContextLost?: (physicalInterrupted: boolean) => void;
  /** 🖱️ Physical input is about to take this canvas session. */
  readonly onPointerStart?: () => void;
  /** 🫳️ Observes a completed single-touch tap in client coordinates. */
  readonly onTouchTap?: (clientX: number, clientY: number) => void;
  /** ✋️ Whether this canvas has any accepted physical contacts. */
  readonly onPhysicalContactChange?: (held: boolean) => void;
}

export function WasmCanvas({ className, sessionFactory, onSessionReady, onAttachFailure, onResize, onContextLost: onContextLostCallback, onPointerStart, onTouchTap, onPhysicalContactChange, enablePointer = true }: WasmCanvasProps): React.JSX.Element {
  const containerRef = React.useRef<HTMLDivElement>(null);
  const canvasRef = React.useRef<HTMLCanvasElement>(null);
  const sessionRef = React.useRef<WasmCanvasSession | null>(null);
  const schedulerRef = React.useRef<DemandFrameSchedulerV1 | null>(null);
  useCanvasAppearanceSync(() => schedulerRef.current?.invalidate(), true);
  const resizeRef = React.useRef(onResize);
  resizeRef.current = onResize;
  const contextLostRef = React.useRef(onContextLostCallback);
  contextLostRef.current = onContextLostCallback;
  const pointerStartRef = React.useRef(onPointerStart);
  pointerStartRef.current = onPointerStart;
  const touchTapRef = React.useRef(onTouchTap);
  touchTapRef.current = onTouchTap;
  const physicalContactRef = React.useRef(onPhysicalContactChange);
  physicalContactRef.current = onPhysicalContactChange;

  const renderFrame = React.useCallback(() => {
    try {
      sessionRef.current?.renderFrame();
    } catch {}
  }, []);

  React.useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container) return;
    const view = canvas.ownerDocument.defaultView;
    const pixelRatio = () => view?.devicePixelRatio || 1;
    let stopPixelRatioWatch: (() => void) | undefined;
    let torndown = false;
    let localRo: ResizeObserver | null = null;
    let layoutRo: ResizeObserver | null = null;
    let degenerateTimer: ReturnType<typeof setTimeout> | null = null;
    const session = sessionFactory();
    sessionRef.current = session;
    const scheduler = createDemandFrameScheduler(renderFrame);
    schedulerRef.current = scheduler;
    onSessionReady?.(frameDemandingSessionV1(session, scheduler));
    const modifiersOf = (ev: PointerEvent | MouseEvent): CanvasInputModifiers => ({
      shift: ev.shiftKey,
      ctrl: ev.ctrlKey,
      meta: ev.metaKey,
      alt: ev.altKey,
      ...("pointerType" in ev && ev.pointerType === "pen" ? { pressure: ev.pressure } : {}),
      ...("pointerType" in ev && (ev.pointerType === "pen" || ev.pointerType === "touch") ? { pointerType: ev.pointerType } : {}),
    });
    let gestures = new GestureRecognizer();
    let physicalContact = false;
    const syncPhysicalContact = () => {
      const next = gestures.pointers.length > 0;
      if (next === physicalContact) return;
      physicalContact = next;
      physicalContactRef.current?.(next);
    };
    const palm = new PalmGuard();
    let aborted: number | null = null;
    const gesturePoint = (ev: PointerEvent) => {
      const rect = canvas.getBoundingClientRect();
      return { pointerId: ev.pointerId, x: ev.clientX - rect.left, y: ev.clientY - rect.top };
    };
    let touched = false;
    let tap: { readonly x: number; readonly y: number; readonly at: number } | null = null;
    let held: { readonly x: number; readonly y: number; readonly extend: boolean; readonly modifiers: CanvasInputModifiers; readonly pointerId: number } | null = null;
    let pressed: number | null = null;
    const foreign = (ev: PointerEvent) => pressed !== null && ev.pointerId !== pressed;
    let swallowed = false;
    const pressHeld = () => {
      if (!held) return;
      const { x, y, extend, modifiers, pointerId } = held;
      held = null;
      pointerStartRef.current?.();
      session.pointerDown?.(x, y, 0, extend, modifiers, pointerId);
    };
    const onContextMenu = () => {
      if (!held) return;
      held = null;
      swallowed = true;
    };
    const interrupt = (pointerId: number) => (session.pointerInterrupted ? session.pointerInterrupted(pointerId) : session.pointerCancel?.(pointerId));
    const abort = (cause?: unknown) => {
      const pointerId = pressed;
      tap = null;
      held = null;
      pressed = null;
      aborted = pointerId;
      gestures = new GestureRecognizer();
      syncPhysicalContact();
      if (cause !== "palm") palm.reset();
      if (pointerId === null) return;
      if (canvas.hasPointerCapture(pointerId)) canvas.releasePointerCapture(pointerId);
      if (cause === "palm") session.pointerCancel?.(pointerId);
      else interrupt(pointerId);
      scheduler.paintNow();
    };
    const onContextLost = () => {
      const physicalInterrupted = enablePointer && pressed !== null;
      if (enablePointer) abort();
      contextLostRef.current?.(physicalInterrupted);
    };
    const onContextRestored = () => scheduler.paintNow();
    const onVisibilityChange = () => {
      if (document.visibilityState === "hidden") abort();
    };
    const onPointerDown = (ev: PointerEvent) => {
      const contact = palm.read("down", ev.pointerType, ev.pointerId, ev.timeStamp);
      if (contact === "reject") return;
      if (contact === "preempt") abort("palm");
      aborted = null;
      if (pressed === ev.pointerId) {
        tap = null;
        pressed = null;
        held = null;
        session.pointerCancel?.(ev.pointerId);
      }
      if (enablePointer) {
        try {
          canvas.setPointerCapture(ev.pointerId);
        } catch (error) {
          if (ev.isTrusted || !(error instanceof DOMException) || error.name !== "NotFoundError") throw error;
        }
      }
      const verdict = gestures.down(gesturePoint(ev));
      syncPhysicalContact();
      if (verdict.kind === "pinchBegin") {
        tap = null;
        if (held) pointerStartRef.current?.();
        held = null;
        session.pointerCancel?.(pressed ?? ev.pointerId);
        pressed = null;
        scheduler.paintNow();
        return;
      }
      if (verdict.kind !== "single") return;
      const rect = canvas.getBoundingClientRect();
      swallowed = false;
      pressed = ev.pointerId;
      touched = ev.pointerType === "touch";
      if (ev.pointerType === "touch") {
        held = { x: ev.clientX - rect.left, y: ev.clientY - rect.top, extend: ev.shiftKey, modifiers: modifiersOf(ev), pointerId: ev.pointerId };
        return;
      }
      pointerStartRef.current?.();
      session.pointerDown?.(ev.clientX - rect.left, ev.clientY - rect.top, ev.button, ev.shiftKey, modifiersOf(ev), ev.pointerId);
      scheduler.paintNow();
    };
    const onPointerMove = (ev: PointerEvent) => {
      if (palm.read("move", ev.pointerType, ev.pointerId, ev.timeStamp) === "reject") return;
      if (aborted === ev.pointerId) {
        if (ev.buttons !== 0) return;
        aborted = null;
      }
      const verdict = gestures.move(gesturePoint(ev));
      if (verdict.kind === "pinch") {
        session.pinch?.(verdict.step);
        scheduler.paintNow();
        return;
      }
      if (verdict.kind !== "single" || swallowed || foreign(ev) || (pressed === null && ev.buttons !== 0)) return;
      const rect = canvas.getBoundingClientRect();
      if (held) {
        if (Math.hypot(ev.clientX - rect.left - held.x, ev.clientY - rect.top - held.y) < CANVAS_TOUCH_SLOP_PX) return;
        pressHeld();
      }
      const modifiers = modifiersOf(ev);
      const points = pressed === ev.pointerId && session.pointerMoveBatch ? ev.getCoalescedEvents?.() : undefined;
      const handled = points?.length && points.every(point => point.pointerId === ev.pointerId) && session.pointerMoveBatch?.(points.map(point => ({
        x: point.clientX - rect.left,
        y: point.clientY - rect.top,
        modifiers: ev.pointerType === "pen" ? { ...modifiers, pressure: point.pressure } : modifiers,
      })));
      if (!handled) session.pointerMove?.(ev.clientX - rect.left, ev.clientY - rect.top, modifiers, ev.pointerId);
      scheduler.invalidate();
    };
    const onPointerUp = (ev: PointerEvent) => {
      if (canvas.hasPointerCapture(ev.pointerId)) canvas.releasePointerCapture(ev.pointerId);
      if (palm.read("up", ev.pointerType, ev.pointerId, ev.timeStamp) === "reject") return;
      if (aborted === ev.pointerId) {
        aborted = null;
        return;
      }
      const verdict = gestures.up(ev.pointerId);
      if (verdict.kind !== "single" || pressed !== ev.pointerId) { syncPhysicalContact(); return; }
      pressed = null;
      if (swallowed) { syncPhysicalContact(); return; }
      const rect = canvas.getBoundingClientRect();
      const x = ev.clientX - rect.left;
      const y = ev.clientY - rect.top;
      const travelled = held !== null && Math.hypot(x - held.x, y - held.y) >= CANVAS_TOUCH_SLOP_PX;
      const tapped = held !== null && !travelled;
      pressHeld();
      if (travelled) session.pointerMove?.(x, y, modifiersOf(ev), ev.pointerId);
      session.pointerUp?.(x, y, modifiersOf(ev), ev.pointerId);
      syncPhysicalContact();
      if (tapped) {
        touchTapRef.current?.(ev.clientX, ev.clientY);
        const second = tap !== null && ev.timeStamp - tap.at <= CANVAS_DOUBLE_TAP.windowMs && Math.hypot(x - tap.x, y - tap.y) <= CANVAS_DOUBLE_TAP.slopPx;
        tap = second ? null : { x, y, at: ev.timeStamp };
        if (second) session.doubleClick?.(x, y);
      } else tap = null;
      scheduler.paintNow();
    };
    const onPointerCancel = (ev: PointerEvent) => {
      if (ev.type !== "lostpointercapture" && canvas.hasPointerCapture(ev.pointerId)) canvas.releasePointerCapture(ev.pointerId);
      if (palm.read(ev.type === "pointerleave" ? "move" : "up", ev.pointerType, ev.pointerId, ev.timeStamp) === "reject") return;
      if (ev.type === "pointerleave" && pressed === ev.pointerId) return;
      if (ev.type !== "pointerleave") {
        const verdict = gestures.up(ev.pointerId);
        syncPhysicalContact();
        if (verdict.kind !== "single") return;
      }
      if (gestures.latched || foreign(ev)) return;
      if (ev.type === "pointerleave") { gestures.up(ev.pointerId); syncPhysicalContact(); }
      if (pressed === null) {
        if (ev.type === "pointerleave") {
          if (session.pointerHoverLeave) session.pointerHoverLeave(ev.pointerId); else interrupt(ev.pointerId);
          scheduler.paintNow();
        }
        return;
      }
      tap = null;
      if (held?.pointerId === ev.pointerId) held = null;
      pressed = null;
      interrupt(ev.pointerId);
      scheduler.paintNow();
    };
    const onStrayPointerUp = (ev: PointerEvent) => {
      if (ev.target === canvas) return;
      if (pressed === ev.pointerId) onPointerUp(ev);
      else if (ev.pointerType === "touch") palm.read("up", ev.pointerType, ev.pointerId, ev.timeStamp);
    };
    const onDoubleClick = (ev: MouseEvent) => {
      if (touched) return;
      const rect = canvas.getBoundingClientRect();
      session.doubleClick?.(ev.clientX - rect.left, ev.clientY - rect.top);
      scheduler.invalidate();
    };
    const onWheel = (ev: WheelEvent) => {
      ev.preventDefault();
      const rect = canvas.getBoundingClientRect();
      if (session.wheel?.(ev.clientX - rect.left, ev.clientY - rect.top, ev.deltaY, ev) !== false) scheduler.invalidate();
    };
    const attach = (initW: number, initH: number, dpr: number) => {
      canvas.width = Math.max(1, Math.round(initW * dpr));
      canvas.height = Math.max(1, Math.round(initH * dpr));
      canvas.style.width = `${initW}px`;
      canvas.style.height = `${initH}px`;
      const attachSession = async () => session.attachCanvas?.(canvas, initW, initH, dpr);
      void attachSession().then(() => {
        if (torndown) return;
        const resize = () => {
          if (torndown) return;
          const rect = container.getBoundingClientRect();
          const dpr = pixelRatio();
          const w = Math.max(1, Math.round(rect.width));
          const h = Math.max(1, Math.round(rect.height));
          const pixelWidth = Math.max(1, Math.round(w * dpr));
          const pixelHeight = Math.max(1, Math.round(h * dpr));
          if (canvas.width !== pixelWidth) canvas.width = pixelWidth;
          if (canvas.height !== pixelHeight) canvas.height = pixelHeight;
          canvas.style.width = `${w}px`;
          canvas.style.height = `${h}px`;
          session.setSize(w, h, dpr);
          scheduler.paintNow();
          resizeRef.current?.({ width: rect.width, height: rect.height, dpr });
        };
        resize();
        localRo = new ResizeObserver(resize);
        localRo.observe(container);
        if (view) stopPixelRatioWatch = watchCanvasPixelRatio(view, resize);
        canvas.addEventListener("contextlost", onContextLost);
        canvas.addEventListener("contextrestored", onContextRestored);
        if (enablePointer) {
          canvas.addEventListener("pointerdown", onPointerDown);
          canvas.addEventListener("pointermove", onPointerMove);
          canvas.addEventListener("pointerup", onPointerUp);
          canvas.addEventListener("pointerleave", onPointerCancel);
          canvas.addEventListener("pointercancel", onPointerCancel);
          canvas.addEventListener("lostpointercapture", onPointerCancel);
          canvas.addEventListener("dblclick", onDoubleClick);
          canvas.addEventListener("wheel", onWheel, { passive: false });
          canvas.addEventListener("contextmenu", onContextMenu);
          window.addEventListener("blur", abort);
          window.addEventListener("pointerup", onStrayPointerUp);
          document.addEventListener("visibilitychange", onVisibilityChange);
        }
      }, error => {
        if (torndown) return;
        if (onAttachFailure) onAttachFailure(error);
        else console.warn("Canvas attachment failed", error);
      });
    };
    const attachWhenLaidOut = (): boolean => {
      if (torndown) return true;
      const rect = container.getBoundingClientRect();
      if (rect.width < 8 || rect.height < 8) return false;
      attach(Math.round(rect.width), Math.round(rect.height), pixelRatio());
      return true;
    };
    if (!attachWhenLaidOut()) {
      layoutRo = new ResizeObserver(() => {
        if (!attachWhenLaidOut()) return;
        layoutRo?.disconnect();
        layoutRo = null;
      });
      layoutRo.observe(container);
      degenerateTimer = setTimeout(() => {
        if (torndown || layoutRo === null) return;
        layoutRo.disconnect();
        layoutRo = null;
        const rect = container.getBoundingClientRect();
        attach(Math.max(1, Math.round(rect.width)), Math.max(1, Math.round(rect.height)), pixelRatio());
      }, DEGENERATE_LAYOUT_ATTACH_MS);
    }
    return () => {
      torndown = true;
      if (degenerateTimer != null) clearTimeout(degenerateTimer);
      layoutRo?.disconnect();
      localRo?.disconnect();
      stopPixelRatioWatch?.();
      canvas.removeEventListener("contextlost", onContextLost);
      canvas.removeEventListener("contextrestored", onContextRestored);
      if (enablePointer) {
        canvas.removeEventListener("pointerdown", onPointerDown);
        canvas.removeEventListener("pointermove", onPointerMove);
        canvas.removeEventListener("pointerup", onPointerUp);
        canvas.removeEventListener("pointerleave", onPointerCancel);
        canvas.removeEventListener("pointercancel", onPointerCancel);
        canvas.removeEventListener("lostpointercapture", onPointerCancel);
        canvas.removeEventListener("dblclick", onDoubleClick);
        canvas.removeEventListener("wheel", onWheel);
        canvas.removeEventListener("contextmenu", onContextMenu);
        window.removeEventListener("blur", abort);
        window.removeEventListener("pointerup", onStrayPointerUp);
        document.removeEventListener("visibilitychange", onVisibilityChange);
        abort();
      }
      scheduler.dispose();
      if (schedulerRef.current === scheduler) schedulerRef.current = null;
      sessionRef.current?.detachGpu?.();
      sessionRef.current = null;
    };
  }, [enablePointer, onAttachFailure, onSessionReady, renderFrame, sessionFactory]);

  return (
    <div ref={containerRef} className={className ?? "relative h-full w-full min-h-0 min-w-0"}>
      <canvas ref={canvasRef} className="block h-full w-full touch-none" />
    </div>
  );
}
// #endregion 🔖️WasmCanvas

// #region 🔖️ReconcilerReexports
export type RenderMode = "main-thread" | "worker-offscreen" | "headless-test";
// #endregion 🔖️ReconcilerReexports

// #region 🔖️Vitest
if (import.meta.vitest) {
  const { registerTests1 } = await import("./🧪️tests/🧪️canvaseventbindingcontroller/🟦️.tsx");
  await registerTests1(import.meta.vitest, { CanvasEventBindingController }, { directory: import.meta.dirname, url: import.meta.url });
  const { registerTests2 } = await import("./🧪️tests/🪶️demand-frames/🟦️.tsx");
  await registerTests2(import.meta.vitest, { WasmCanvas, React, createDemandFrameScheduler }, { directory: import.meta.dirname, url: import.meta.url });
}
// #endregion 🔖️Vitest

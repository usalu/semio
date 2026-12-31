/** 🎯️ A keyboard cursor over a canvas: arrows move it, Enter and Space press it, Tab visits targets, Escape ends; the presses run through
 * the same pointer lane as a mouse, so no tool of the app needs one. The app asks for it with `keyboardCursor` on its meta layer. */
import { useEffect, useRef, useState, useSyncExternalStore, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";
import { announceV1 } from "../../📢️announce/🟦️.ts";
import type { CanvasCamera, ObservedCameraRefV1 } from "../📷️camera-math/🟦️.ts";
import { yieldCanvasSpaceV1 } from "../🧭️navigation/🟦️.ts";
import { canvasInteractionV1, canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import type { CanvasInputModifiers } from "@semio-tech/framework/canvas/react-renderer";

export type CanvasKeyboardCursorTargetV1 = { readonly id: string; readonly x: number; readonly y: number };

/** 📨️ What an app declares on its meta layer; positions and `step.minimum` are world units, `announcement` is already localized. */
export type CanvasKeyboardCursorMetaV1 = {
  readonly mode: "click" | "drag";
  readonly finish: string | null;
  readonly step?: { readonly minimum: number };
  readonly space?: "press" | "app";
  readonly escape?: "finish" | "app";
  readonly targets?: readonly CanvasKeyboardCursorTargetV1[];
  readonly announcement?: string;
};

/** 🧾️ The declaration with the meta layer's gesture flags: `drafting` is `gesture`, `cycles` is `gestureCycle`. */
export type CanvasKeyboardCursorRecordV1 = CanvasKeyboardCursorMetaV1 & { readonly drafting: boolean; readonly cycles: boolean; readonly utility: string };

export type CanvasKeyboardCursorV1 = {
  readonly x: number;
  readonly y: number;
  readonly down: boolean;
  readonly clicked: readonly [number, number] | null;
  readonly cycle: { readonly targets: readonly CanvasKeyboardCursorTargetV1[]; readonly index: number } | null;
};
export type CanvasKeyboardKeyV1 = { readonly key: string; readonly shift: boolean; readonly alt: boolean; readonly repeat: boolean };
export type CanvasKeyboardViewV1 = { readonly camera: CanvasCamera; readonly size: readonly [number, number] };
export type CanvasKeyboardCursorCallV1 = readonly ["down" | "move" | "up", number, number, boolean, boolean];
export type CanvasKeyboardCursorStepV1 = {
  readonly cursor: CanvasKeyboardCursorV1 | null;
  readonly calls: readonly CanvasKeyboardCursorCallV1[];
  readonly finish: string | null;
  readonly camera: { readonly x: number; readonly y: number } | null;
};

export const CANVAS_KEYBOARD_STEP_PX = 8;
export const CANVAS_KEYBOARD_LARGE_STEP_PX = 40;
export const CANVAS_KEYBOARD_ANNOUNCE_INTERVAL_MS = 700;

const DIRECTIONS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

/** 🔎️ What the meta layer asks for, `null` when the active tool wants no keyboard cursor. */
export function canvasKeyboardCursorRecordV1(layersJson: string | undefined, activeUtility?: string): CanvasKeyboardCursorRecordV1 | null {
  const declared = canvasMetaValueV1<CanvasKeyboardCursorMetaV1>(layersJson, "keyboardCursor");
  if (declared?.mode !== "click" && declared?.mode !== "drag") return null;
  const gesture = canvasInteractionV1(layersJson);
  if (activeUtility !== undefined && gesture.utility !== undefined && gesture.utility !== activeUtility) return null;
  return {
    mode: declared.mode,
    finish: declared.finish ?? null,
    ...(declared.step && declared.step.minimum > 0 ? { step: declared.step } : {}),
    space: declared.space ?? "press",
    escape: declared.escape ?? "finish",
    targets: (declared.targets ?? []).filter((target) => Number.isFinite(target.x) && Number.isFinite(target.y)),
    ...(typeof declared.announcement === "string" ? { announcement: declared.announcement } : {}),
    drafting: gesture.running,
    cycles: gesture.cycle,
    utility: activeUtility ?? gesture.utility ?? "",
  };
}

type Stride = readonly [digit: number, power: number];

const decimal = (digits: number, power: number) => (power < 0 ? digits / 10 ** -power : digits * 10 ** power);

/** 📐️ The smallest 1, 2 or 5 × 10ⁿ that is at least `value`. */
function strideAtLeast(value: number): Stride {
  const power = Math.floor(Math.log10(value));
  const digit = [1, 2, 5, 10].find((candidate) => decimal(candidate, power) >= value * (1 - 1e-9)) ?? 10;
  return digit === 10 ? [1, power + 1] : [digit, power];
}

/** 🪜️ The world step of one arrow: at least 8 px, never below `minimum`; Shift takes ten of them, Alt a tenth. */
function latticeStride(zoom: number, minimum: number, shift: boolean, alt: boolean): Stride {
  const [digit, power] = strideAtLeast(Math.max(CANVAS_KEYBOARD_STEP_PX / zoom, minimum));
  if (shift) return [digit, power + 1];
  if (!alt) return [digit, power];
  return decimal(digit, power - 1) >= minimum * (1 - 1e-9) ? [digit, power - 1] : strideAtLeast(minimum);
}

/** 🧮️ The next multiple of the stride from the world origin in the direction of `sign`. */
function nextLatticeLine(value: number, sign: number, [digit, power]: Stride): number {
  const index = value / decimal(digit, power);
  const line = sign > 0 ? Math.floor(index + 1e-6) + 1 : Math.ceil(index - 1e-6) - 1;
  return decimal(line * digit, power) + 0;
}

/** 🎥️ The camera that keeps a world coordinate inside `length` pixels, unchanged when it already is. */
function panned(value: number, camera: number, zoom: number, length: number): number {
  const screen = (value - camera) * zoom + length / 2;
  const outside = screen < -1e-6 ? screen : screen > length + 1e-6 ? screen - length : 0;
  return outside === 0 ? camera : camera + outside / zoom;
}

const clamped = (value: number, camera: number, zoom: number, length: number) => Math.min(Math.max(value, camera - length / 2 / zoom), camera + length / 2 / zoom);

const samePlace = (left: number, right: number) => Math.abs(left - right) <= 1e-9 * Math.max(1, Math.abs(left));

/** ⌨️ One key over a canvas, `null` for keys the cursor leaves to the app. The cursor lives in world units and appears on the first
 * arrow; calls are canvas pixels under the returned camera. With `step` it walks the lattice and pans, without it moves pixels and stops at the edge. */
export function canvasKeyboardCursorStepV1(meta: CanvasKeyboardCursorMetaV1 & { readonly drafting: boolean; readonly cycles?: boolean }, state: CanvasKeyboardCursorV1 | null, key: CanvasKeyboardKeyV1, view: CanvasKeyboardViewV1): CanvasKeyboardCursorStepV1 | null {
  const { camera, size } = view;
  const zoom = camera.zoom || 1;
  const answer = (cursor: CanvasKeyboardCursorV1 | null, phases: readonly ("down" | "move" | "up")[], pan = meta.step !== undefined, finish: string | null = null): CanvasKeyboardCursorStepV1 => {
    if (!cursor) return { cursor, calls: [], finish, camera: null };
    const x = pan ? cursor.x : clamped(cursor.x, camera.x, zoom, size[0]);
    const y = pan ? cursor.y : clamped(cursor.y, camera.y, zoom, size[1]);
    const next = { x: panned(x, camera.x, zoom, size[0]), y: panned(y, camera.y, zoom, size[1]) };
    const px = (x - next.x) * zoom + size[0] / 2;
    const py = (y - next.y) * zoom + size[1] / 2;
    return { cursor: { ...cursor, x, y }, calls: phases.map((phase) => [phase, px, py, key.shift, key.alt] as const), finish, camera: next.x === camera.x && next.y === camera.y ? null : next };
  };
  const handled = (): CanvasKeyboardCursorStepV1 | null => {
    const direction = DIRECTIONS[key.key];
    if (direction) {
      if (key.alt && (!state || !meta.step)) return null;
      if (!state) return answer({ x: camera.x, y: camera.y, down: false, clicked: null, cycle: null }, ["move"]);
      const [dx, dy] = direction;
      let { x, y } = state;
      if (meta.step) {
        const stride = latticeStride(zoom, meta.step.minimum, key.shift, key.alt);
        if (dx) x = nextLatticeLine(x, dx, stride);
        if (dy) y = nextLatticeLine(y, dy, stride);
      } else {
        const stride = (key.shift ? CANVAS_KEYBOARD_LARGE_STEP_PX : CANVAS_KEYBOARD_STEP_PX) / zoom;
        x += dx * stride;
        y += dy * stride;
      }
      return answer({ ...state, x, y, cycle: null }, ["move"]);
    }
    if (!state || (key.alt && !(state.down && meta.mode === "drag" && key.key === "Enter"))) return null;
    if (key.key === "Enter") {
      if (state.down) return answer({ ...state, down: false }, ["up"]);
      if (meta.mode === "drag") return answer({ ...state, down: true }, ["down"]);
      if (meta.drafting && meta.finish !== null && state.clicked && samePlace(state.clicked[0], state.x) && samePlace(state.clicked[1], state.y)) return answer({ ...state, clicked: null }, [], undefined, meta.finish);
      return answer({ ...state, clicked: [state.x, state.y] }, ["down", "up"]);
    }
    if (key.key === " ") return meta.space === "app" ? null : answer({ ...state, down: !state.down }, [state.down ? "up" : "down"]);
    if (key.key === "Escape") {
      if (meta.drafting && meta.escape === "app") return null;
      if (state.down) return answer({ ...state, down: false }, ["up"]);
      return meta.drafting && meta.finish !== null ? answer({ ...state, clicked: null }, [], undefined, meta.finish) : answer(null, []);
    }
    if (key.key === "Tab" && !key.shift && !meta.cycles) {
      const targets = state.cycle?.targets ?? meta.targets ?? [];
      if (targets.length === 0) return null;
      const index = state.cycle ? (state.cycle.index + 1) % targets.length : 0;
      return answer({ ...state, x: targets[index]!.x, y: targets[index]!.y, cycle: { targets, index } }, ["move"], true);
    }
    return null;
  };
  const step = handled();
  return step && key.repeat && !DIRECTIONS[key.key] ? { cursor: state, calls: [], finish: null, camera: null } : step;
}

/** 🗣️ The cursor's speech: the latest text, at most one per 700 ms, at once after `hurry`, never the same text twice in a row. */
export function createCanvasKeyboardAnnouncerV1(speak: (text: string) => void) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let waiting = "";
  let spoken = "";
  let urgent = false;
  const drop = () => {
    clearTimeout(timer);
    timer = undefined;
    waiting = "";
  };
  const flush = () => {
    const text = waiting;
    drop();
    if (!text) return;
    spoken = text;
    speak(text);
  };
  return {
    say(text: string) {
      if (!text || text === spoken) {
        drop();
        if (!text) spoken = "";
        return;
      }
      waiting = text;
      if (urgent) {
        urgent = false;
        flush();
      } else timer ??= setTimeout(flush, CANVAS_KEYBOARD_ANNOUNCE_INTERVAL_MS);
    },
    hurry: () => void (urgent = true),
    calm: () => void (urgent = false),
    stop() {
      drop();
      spoken = "";
      urgent = false;
    },
  };
}

export type CanvasKeyboardPointerV1 = {
  pointerDown(x: number, y: number, button: number, extend: boolean, modifiers?: CanvasInputModifiers): void;
  pointerMove(x: number, y: number, modifiers?: CanvasInputModifiers): void;
  pointerUp(x: number, y: number, modifiers?: CanvasInputModifiers): void;
  pointerInterrupted(): void;
  moveCamera(camera: CanvasCamera): void;
};

/** ✛️ The crosshair at the cursor's world point, redrawn whenever the camera moves. */
function CanvasKeyboardCrosshair({ cursor, camera }: Readonly<{ cursor: CanvasKeyboardCursorV1; camera: ObservedCameraRefV1 }>) {
  const view = useSyncExternalStore(camera.subscribe, () => camera.current);
  const at = (offset: number) => {
    const pixels = Math.round(offset * (view.zoom || 1) * 1000) / 1000;
    return `calc(50% ${pixels < 0 ? "-" : "+"} ${Math.abs(pixels)}px)`;
  };
  return (
    <div aria-hidden="true" className="pointer-events-none absolute inset-0 z-40 overflow-hidden">
      <div data-canvas-keyboard-cursor={cursor.down ? "down" : "up"} className="absolute" style={{ left: at(cursor.x - view.x), top: at(cursor.y - view.y) }}>
        <span className="absolute -left-3 -top-px h-0.5 w-6 bg-foreground forced-colors:bg-[CanvasText]" />
        <span className="absolute -left-px -top-3 h-6 w-0.5 bg-foreground forced-colors:bg-[CanvasText]" />
        {cursor.down ? <span className="absolute -left-1.5 -top-1.5 h-3 w-3 rounded-full border-2 border-foreground forced-colors:border-[Highlight]" /> : null}
      </div>
    </div>
  );
}

/** 🪝️ Binds the cursor to a canvas: the key handler of its surface, the crosshair to draw and its speech. */
export function useCanvasKeyboardCursorV1(props: Readonly<{ layersJson: string | undefined; readUtility?: () => string; camera: ObservedCameraRefV1; pointer(): CanvasKeyboardPointerV1 | null; pointerBlocked?(): boolean; onFinish(action: string): void; onRelease?(key: string): void }>) {
  const record = canvasKeyboardCursorRecordV1(props.layersJson, props.readUtility?.());
  const [cursor, setCursor] = useState<CanvasKeyboardCursorV1 | null>(null);
  const held = useRef<CanvasKeyboardCursorV1 | null>(null);
  const readPointer = useRef(props.pointer);
  readPointer.current = props.pointer;
  const [announcer] = useState(() => createCanvasKeyboardAnnouncerV1(announceV1));
  const hold = (next: CanvasKeyboardCursorV1 | null) => {
    held.current = next;
    setCursor(next);
  };
  const cancelHeld = () => { if (held.current) hold({ ...held.current, down: false, clicked: null, cycle: null }); };
  const interruptHeld = (alreadyInterrupted = false) => {
    if (!held.current?.down) return;
    try { if (!alreadyInterrupted) readPointer.current()?.pointerInterrupted(); } finally { cancelHeld(); }
  };
  useEffect(() => {
    const interrupt = () => interruptHeld();
    const hidden = () => { if (document.visibilityState === "hidden") interrupt(); };
    window.addEventListener("blur", interrupt);
    document.addEventListener("visibilitychange", hidden);
    return () => { window.removeEventListener("blur", interrupt); document.removeEventListener("visibilitychange", hidden); };
  }, []);
  const utility = record?.utility;
  useEffect(() => {
    interruptHeld();
    if (held.current) hold({ ...held.current, down: false, clicked: null, cycle: null });
  }, [utility]);
  const speech = record && cursor ? record.announcement ?? `x ${Math.round(cursor.x)}, y ${Math.round(cursor.y)}` : null;
  useEffect(() => {
    if (speech === null) announcer.stop();
    else announcer.say(speech);
  }, [speech, announcer]);
  useEffect(() => () => announcer.stop(), [announcer]);
  const onKeyDown = (event: KeyboardEvent<HTMLElement>): boolean => {
    if (!record || (props.readUtility && props.readUtility() !== record.utility) || event.nativeEvent.isComposing || event.target !== event.currentTarget || event.ctrlKey || event.metaKey || event.defaultPrevented) return false;
    if (props.pointerBlocked?.() && (DIRECTIONS[event.key] || event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === " ") yieldCanvasSpaceV1(event.currentTarget);
      return true;
    }
    const pointer = props.pointer();
    const box = event.currentTarget.getBoundingClientRect();
    const camera = props.camera.current;
    const step = pointer && canvasKeyboardCursorStepV1(record, held.current, { key: event.key, shift: event.shiftKey, alt: event.altKey, repeat: event.repeat }, { camera, size: [box.width, box.height] });
    if (!step) {
      if (event.key === "Escape" && held.current?.down) hold({ ...held.current, down: false });
      return false;
    }
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Enter" || event.key === "Tab") announcer.hurry();
    else announcer.calm();
    if (event.key === " ") yieldCanvasSpaceV1(event.currentTarget);
    hold(step.cursor);
    if (step.camera) pointer.moveCamera({ ...camera, ...step.camera });
    for (const [phase, x, y, shift, alt] of step.calls) {
      const modifiers = { shift, alt, ctrl: false, meta: false };
      if (phase === "down") pointer.pointerDown(x, y, 0, shift, modifiers);
      else if (phase === "up") { pointer.pointerUp(x, y, modifiers); props.onRelease?.(event.key); }
      else pointer.pointerMove(x, y, modifiers);
    }
    if (step.finish !== null) props.onFinish(step.finish);
    return true;
  };
  const crosshair = record && cursor ? <CanvasKeyboardCrosshair cursor={cursor} camera={props.camera} /> : null;
  return { onKeyDown, crosshair, utility, cancelHeld, interruptHeld };
}

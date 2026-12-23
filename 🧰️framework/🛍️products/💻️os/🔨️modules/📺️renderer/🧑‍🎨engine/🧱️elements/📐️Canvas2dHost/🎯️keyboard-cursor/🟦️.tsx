/** 🎯️ A keyboard cursor over a canvas: arrows move it, Enter and Space press it, Escape ends; the presses run through the same pointer
 * lane as a mouse, so no tool of the app needs one. The app asks for it with `keyboardCursor` on its meta layer. */
import { useEffect, useRef, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";

export type CanvasKeyboardCursorModeV1 = { readonly mode: "click" | "drag"; readonly finish: string | null; readonly drafting: boolean; readonly utility: string };
export type CanvasKeyboardCursorV1 = { readonly x: number; readonly y: number; readonly down: boolean };
export type CanvasKeyboardCursorCallV1 = readonly ["down" | "move" | "up", number, number];
export type CanvasKeyboardCursorStepV1 = { readonly cursor: CanvasKeyboardCursorV1 | null; readonly calls: readonly CanvasKeyboardCursorCallV1[]; readonly finish: string | null };

export const CANVAS_KEYBOARD_STEP_PX = 8;
export const CANVAS_KEYBOARD_LARGE_STEP_PX = 40;

const DIRECTIONS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

/** 🔎️ What the meta layer asks for, `null` when the active tool wants no keyboard cursor. */
export function canvasKeyboardCursorModeV1(layersJson: string | undefined): CanvasKeyboardCursorModeV1 | null {
  if (!layersJson?.includes('"keyboardCursor"')) return null;
  try {
    const records = JSON.parse(layersJson) as readonly { readonly role?: string; readonly utility?: string; readonly gesture?: boolean; readonly keyboardCursor?: { readonly mode?: string; readonly finish?: string } }[];
    const meta = records.find((record) => record.role === "meta" && record.keyboardCursor);
    const mode = meta?.keyboardCursor?.mode;
    return mode === "click" || mode === "drag" ? { mode, finish: meta!.keyboardCursor!.finish ?? null, drafting: meta!.gesture === true, utility: meta!.utility ?? "" } : null;
  } catch {
    return null;
  }
}

/** ⌨️ One key over a canvas of `size`, `null` for keys the cursor leaves to the app. The cursor appears on the first arrow, so
 * until then Enter and Escape keep their app meaning. */
export function canvasKeyboardCursorStepV1(mode: CanvasKeyboardCursorModeV1, cursor: CanvasKeyboardCursorV1 | null, key: string, shiftKey: boolean, size: readonly [number, number]): CanvasKeyboardCursorStepV1 | null {
  const direction = DIRECTIONS[key];
  if (direction) {
    const from = cursor ?? { x: size[0] / 2, y: size[1] / 2, down: false };
    const stride = cursor === null ? 0 : shiftKey ? CANVAS_KEYBOARD_LARGE_STEP_PX : CANVAS_KEYBOARD_STEP_PX;
    const x = Math.min(Math.max(from.x + direction[0] * stride, 0), size[0]);
    const y = Math.min(Math.max(from.y + direction[1] * stride, 0), size[1]);
    return { cursor: { x, y, down: from.down }, calls: [["move", x, y]], finish: null };
  }
  if (cursor === null) return null;
  const { x, y, down } = cursor;
  const lifted: CanvasKeyboardCursorStepV1 = { cursor: { x, y, down: false }, calls: [["up", x, y]], finish: null };
  const pressed: CanvasKeyboardCursorStepV1 = { cursor: { x, y, down: true }, calls: [["down", x, y]], finish: null };
  if (key === "Enter") {
    if (down) return lifted;
    return mode.mode === "drag" ? pressed : { cursor, calls: [["down", x, y], ["up", x, y]], finish: null };
  }
  if (key === " ") return down ? lifted : pressed;
  if (key === "Escape") {
    if (down) return lifted;
    return mode.drafting && mode.finish !== null ? { cursor, calls: [], finish: mode.finish } : { cursor: null, calls: [], finish: null };
  }
  return null;
}

export type CanvasKeyboardPointerV1 = {
  pointerDown(x: number, y: number, button: number, extend: boolean): void;
  pointerMove(x: number, y: number): void;
  pointerUp(x: number, y: number): void;
};

/** 🪝️ Binds the cursor to a canvas: the key handler of its surface and the crosshair to draw. */
export function useCanvasKeyboardCursorV1(props: Readonly<{ layersJson: string | undefined; pointer(): CanvasKeyboardPointerV1 | null; onFinish(action: string): void; onMoved(cursor: CanvasKeyboardCursorV1): void }>) {
  const mode = canvasKeyboardCursorModeV1(props.layersJson);
  const [cursor, setCursor] = useState<CanvasKeyboardCursorV1 | null>(null);
  const held = useRef<CanvasKeyboardCursorV1 | null>(null);
  const utility = mode?.utility ?? null;
  useEffect(() => {
    held.current = null;
    setCursor(null);
  }, [utility]);
  const onKeyDown = (event: KeyboardEvent<HTMLElement>): boolean => {
    if (!mode || event.target !== event.currentTarget || event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented) return false;
    const pointer = props.pointer();
    const box = event.currentTarget.getBoundingClientRect();
    const step = pointer && canvasKeyboardCursorStepV1(mode, held.current, event.key, event.shiftKey, [box.width, box.height]);
    if (!step) return false;
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat && !DIRECTIONS[event.key]) return true;
    held.current = step.cursor;
    setCursor(step.cursor);
    for (const [phase, x, y] of step.calls) {
      if (phase === "down") pointer.pointerDown(x, y, 0, false);
      else if (phase === "up") pointer.pointerUp(x, y);
      else pointer.pointerMove(x, y);
    }
    if (step.finish !== null) props.onFinish(step.finish);
    if (step.cursor) props.onMoved(step.cursor);
    return true;
  };
  const crosshair = mode && cursor ? (
    <div aria-hidden="true" data-canvas-keyboard-cursor={cursor.down ? "down" : "up"} className="pointer-events-none absolute z-40" style={{ left: cursor.x, top: cursor.y }}>
      <span className="absolute -left-3 -top-px h-0.5 w-6 bg-foreground forced-colors:bg-[CanvasText]" />
      <span className="absolute -left-px -top-3 h-6 w-0.5 bg-foreground forced-colors:bg-[CanvasText]" />
      {cursor.down ? <span className="absolute -left-1.5 -top-1.5 h-3 w-3 rounded-full border-2 border-foreground forced-colors:border-[Highlight]" /> : null}
    </div>
  ) : null;
  return { onKeyDown, crosshair };
}

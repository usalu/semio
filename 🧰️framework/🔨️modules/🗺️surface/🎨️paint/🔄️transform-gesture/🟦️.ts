/** 🔄️ Pointer and keyboard math of the move, free transform and crop tools, the TypeScript twin of `🦀️.rs`. A free transform is a
 * `delta` matrix in the box's parent space over the box's original `placement`; the pivot is a point of the box's local space. */
import { compose, invert, sinCosDegrees, type MatrixV1, type TransformControlsV1 } from "../../../🔲️pixels/🔁️resample/🟦️.ts";

export type Point = readonly [number, number];
export type Matrix = MatrixV1;
export type Frame = Readonly<{ x: number; y: number; width: number; height: number; placement: Matrix }>;
export type FreeState = Readonly<{ delta: Matrix; pivot: Point }>;
export type Modifiers = Readonly<{ shift?: boolean; ctrl?: boolean; alt?: boolean }>;
export type Handle = Readonly<{ kind: "move" | "rotate" | "pivot" } | { kind: "scale" | "skew"; index: number }>;
export type Snap = (point: Point) => Point;
export type CropRect = Readonly<{ x: number; y: number; width: number; height: number }>;
export type CropHandle = Readonly<{ kind: "move" | "new" } | { kind: "resize"; index: number }>;

export const IDENTITY: Matrix = [1, 0, 0, 1, 0, 0];
export const HANDLE_RADIUS = 8;
export const EDGE_RADIUS = 6;
export const ROTATE_RADIUS = 28;
export const FOCUS_COUNT = 10;
export const PIVOT_FOCUS = 9;
const UNITS: readonly Point[] = [[0, 0], [0.5, 0], [1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1], [0, 0.5]];
const keep: Snap = point => point;

export function multiply(a: Matrix, b: Matrix): Matrix {
  return [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
}
export const apply = (m: Matrix, p: Point): Point => [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
const about = (m: Matrix, at: Point): Matrix => multiply(multiply([1, 0, 0, 1, at[0], at[1]], m), [1, 0, 0, 1, -at[0], -at[1]]);
const degrees = (y: number, x: number) => Math.atan2(y, x) * (180 / Math.PI);
const snapWhole = (value: number) => (Math.abs(value - Math.round(value)) < 1e-9 ? Math.round(value) + 0 : value + 0);

export const initialState = (frame: Frame): FreeState => ({ delta: IDENTITY, pivot: [frame.x + frame.width / 2, frame.y + frame.height / 2] });
export const handleLocal = (frame: Frame, index: number): Point => [frame.x + UNITS[index]![0] * frame.width, frame.y + UNITS[index]![1] * frame.height];
export const presetLocal = (frame: Frame, preset: number): Point => [frame.x + (preset % 3) * 0.5 * frame.width, frame.y + Math.floor(preset / 3) * 0.5 * frame.height];
export const boxMatrix = (frame: Frame, state: FreeState): Matrix => multiply(state.delta, frame.placement);
export const corners = (frame: Frame, matrix: Matrix): Point[] => [0, 2, 4, 6].map(index => apply(matrix, handleLocal(frame, index)));
export const isIdentity = (state: FreeState) => state.delta.every((value, index) => Math.abs(value - IDENTITY[index]!) < 1e-9);

/** 🎛️ The numeric controls whose `compose` is `delta`, about the pivot in the parent space; `null` outside the control limits. */
export function controls(frame: Frame, state: FreeState): TransformControlsV1 | null {
  const [a, b, c, d, e, f] = state.delta;
  const sx = Math.hypot(a, b);
  if (!(sx > 1e-9)) return null;
  const cos = a / sx, sin = b / sx, u = cos * c + sin * d, v = cos * d - sin * c;
  const [px, py] = apply(boxMatrix(frame, state), state.pivot);
  const result: TransformControlsV1 = {
    pivotX: snapWhole(px), pivotY: snapWhole(py),
    translateX: snapWhole(e - px + a * px + c * py), translateY: snapWhole(f - py + b * px + d * py),
    scaleX: snapWhole(sx), scaleY: snapWhole(v), rotationDegrees: snapWhole(degrees(b, a)),
    skewXDegrees: snapWhole(Math.atan(u / v) * (180 / Math.PI)), skewYDegrees: 0,
    flipHorizontal: false, flipVertical: false, constrainProportions: false,
  };
  try { compose(result); } catch { return null; }
  return result;
}

const checked = (frame: Frame, state: FreeState): FreeState | null => (controls(frame, state) ? state : null);

function local(frame: Frame, start: FreeState, change: Matrix): FreeState | null {
  const delta = multiply(multiply(boxMatrix(frame, start), change), invert(frame.placement));
  return checked(frame, { delta, pivot: start.pivot });
}

const clampScale = (value: number) => (Math.abs(value) < 1e-3 ? (value < 0 ? -1e-3 : 1e-3) : value);

/** 🖱️ The state after dragging `handle` from `from` to `to` (both in the parent space), starting at `start`; `null` when the box would degenerate. */
export function drag(frame: Frame, start: FreeState, handle: Handle, from: Point, to: Point, modifiers: Modifiers = {}, snap: Snap = keep): FreeState | null {
  const box = boxMatrix(frame, start);
  const step: Point = [to[0] - from[0], to[1] - from[1]];
  if (handle.kind === "move") {
    let [dx, dy] = step;
    if (modifiers.shift) { if (Math.abs(dx) >= Math.abs(dy)) dy = 0; else dx = 0; }
    const points = corners(frame, box);
    const corner: Point = [Math.min(...points.map(p => p[0])), Math.min(...points.map(p => p[1]))];
    const snapped = snap([corner[0] + dx, corner[1] + dy]);
    return checked(frame, { delta: multiply([1, 0, 0, 1, snapped[0] - corner[0], snapped[1] - corner[1]], start.delta), pivot: start.pivot });
  }
  if (handle.kind === "pivot") {
    const at = apply(box, start.pivot);
    return { delta: start.delta, pivot: apply(invert(box), snap([at[0] + step[0], at[1] + step[1]])) };
  }
  if (handle.kind === "rotate") {
    const centre = apply(box, start.pivot);
    let angle = degrees(to[1] - centre[1], to[0] - centre[0]) - degrees(from[1] - centre[1], from[0] - centre[0]);
    if (modifiers.shift) {
      const before = controls(frame, start)?.rotationDegrees ?? 0;
      angle = Math.round((before + angle) / 15) * 15 - before;
    }
    const [s, c] = sinCosDegrees(angle);
    return checked(frame, { delta: multiply(about([c, s, -s, c, 0, 0], centre), start.delta), pivot: start.pivot });
  }
  if (handle.kind !== "scale" && handle.kind !== "skew") return null;
  const index = handle.index;
  const grabbed = handleLocal(frame, index);
  const at = apply(box, grabbed);
  const target = apply(invert(box), snap([at[0] + step[0], at[1] + step[1]]));
  const anchor = modifiers.alt ? start.pivot : handleLocal(frame, (index + 4) % 8);
  if (handle.kind === "skew") {
    if (index === 1 || index === 5) {
      const k = (target[0] - grabbed[0]) / (grabbed[1] - anchor[1]);
      return local(frame, start, [1, 0, k, 1, -k * anchor[1], 0]);
    }
    const k = (target[1] - grabbed[1]) / (grabbed[0] - anchor[0]);
    return local(frame, start, [1, k, 0, 1, 0, -k * anchor[0]]);
  }
  const wide = index !== 1 && index !== 5, high = index !== 3 && index !== 7;
  let sx = wide ? (target[0] - anchor[0]) / (grabbed[0] - anchor[0]) : 1;
  let sy = high ? (target[1] - anchor[1]) / (grabbed[1] - anchor[1]) : 1;
  if (!Number.isFinite(sx) || !Number.isFinite(sy)) return null;
  if (modifiers.shift) {
    if (wide && high) {
      const dx = grabbed[0] - anchor[0], dy = grabbed[1] - anchor[1];
      sx = sy = ((target[0] - anchor[0]) * dx + (target[1] - anchor[1]) * dy) / (dx * dx + dy * dy);
    } else if (wide) sy = Math.abs(sx);
    else sx = Math.abs(sy);
  }
  sx = clampScale(sx);
  sy = clampScale(sy);
  return local(frame, start, [sx, 0, 0, sy, anchor[0] * (1 - sx), anchor[1] * (1 - sy)]);
}

const distance = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1]);
function segmentDistance(p: Point, a: Point, b: Point): number {
  const dx = b[0] - a[0], dy = b[1] - a[1];
  const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1)));
  return distance(p, [a[0] + t * dx, a[1] + t * dy]);
}
const within = (frame: Frame, p: Point) => p[0] >= frame.x && p[0] <= frame.x + frame.width && p[1] >= frame.y && p[1] <= frame.y + frame.height;

/** 🎯️ What the screen point grabs; `view` maps the parent space to screen pixels. */
export function hitTest(frame: Frame, state: FreeState, view: Matrix, screen: Point, ctrl = false): Handle | null {
  const full = multiply(view, boxMatrix(frame, state));
  if (distance(apply(full, state.pivot), screen) <= HANDLE_RADIUS) return { kind: "pivot" };
  for (let index = 0; index < 8; index++) {
    if (distance(apply(full, handleLocal(frame, index)), screen) <= HANDLE_RADIUS) return { kind: ctrl && index % 2 === 1 ? "skew" : "scale", index };
  }
  const points = corners(frame, full);
  if (ctrl) {
    for (let edge = 0; edge < 4; edge++) {
      if (segmentDistance(screen, points[edge]!, points[(edge + 1) % 4]!) <= EDGE_RADIUS) return { kind: "skew", index: edge * 2 + 1 };
    }
  }
  if (within(frame, apply(invert(full), screen))) return { kind: "move" };
  return points.some(corner => distance(corner, screen) <= ROTATE_RADIUS) ? { kind: "rotate" } : null;
}

const arrow = (key: string): Point | null => (key === "ArrowLeft" ? [-1, 0] : key === "ArrowRight" ? [1, 0] : key === "ArrowUp" ? [0, -1] : key === "ArrowDown" ? [0, 1] : null);

export const cycleFocus = (focus: number, backwards: boolean) => (focus + (backwards ? FOCUS_COUNT - 1 : 1)) % FOCUS_COUNT;

/** ⌨️ One key of the design's table; `focus` is 0 for the box, 1 to 8 for a handle and 9 for the pivot. `null` when the key changes nothing. */
export function keyStep(frame: Frame, state: FreeState, focus: number, key: string, modifiers: Modifiers = {}): FreeState | null {
  const step = arrow(key);
  if (step && modifiers.alt) {
    const amount = modifiers.shift ? 0.1 : 0.01;
    const sx = 1 + step[0] * amount, sy = 1 - step[1] * amount;
    return local(frame, state, about([sx, 0, 0, sy, 0, 0], state.pivot));
  }
  if (step) {
    const amount = modifiers.shift ? 10 : 1;
    const handle: Handle = focus === 0 ? { kind: "move" } : focus === PIVOT_FOCUS ? { kind: "pivot" } : { kind: "scale", index: focus - 1 };
    return drag(frame, state, handle, [0, 0], [step[0] * amount, step[1] * amount]);
  }
  const turn = key === "," || key === "<" ? -1 : key === "." || key === ">" ? 1 : 0;
  if (turn && modifiers.alt) {
    const [s, c] = sinCosDegrees(turn);
    return local(frame, state, about([1, 0, s / c, 1, 0, 0], state.pivot));
  }
  if (turn) {
    const [s, c] = sinCosDegrees(turn * (modifiers.shift || key === "<" || key === ">" ? 15 : 1));
    const centre = apply(boxMatrix(frame, state), state.pivot);
    return checked(frame, { delta: multiply(about([c, s, -s, c, 0, 0], centre), state.delta), pivot: state.pivot });
  }
  if (key === "h" || key === "H") return local(frame, state, about([-1, 0, 0, 1, 0, 0], state.pivot));
  if (key === "v" || key === "V") return local(frame, state, about([1, 0, 0, -1, 0, 0], state.pivot));
  if (focus === PIVOT_FOCUS && key.length === 1 && key >= "1" && key <= "9") return { delta: state.delta, pivot: presetLocal(frame, Number(key) - 1) };
  return null;
}

const FOCUS_NAMES: Readonly<Record<"en" | "de", readonly string[]>> = {
  en: ["Box", "Top left handle", "Top handle", "Top right handle", "Right handle", "Bottom right handle", "Bottom handle", "Bottom left handle", "Left handle", "Pivot"],
  de: ["Rahmen", "Anfasser oben links", "Anfasser oben", "Anfasser oben rechts", "Anfasser rechts", "Anfasser unten rechts", "Anfasser unten", "Anfasser unten links", "Anfasser links", "Drehpunkt"],
};
export const focusName = (language: "en" | "de", focus: number) => FOCUS_NAMES[language][focus]!;

/** 📣️ The live-region text of the box: size in the parent space and rotation. */
export function describe(language: "en" | "de", frame: Frame, state: FreeState): string {
  const m = boxMatrix(frame, state);
  const width = Math.round(Math.hypot(m[0], m[1]) * frame.width), height = Math.round(Math.hypot(m[2], m[3]) * frame.height);
  const angle = Math.round(controls(frame, state)?.rotationDegrees ?? 0) + 0;
  return language === "de" ? `Breite ${width}, Höhe ${height}, Drehung ${angle} Grad` : `Width ${width}, height ${height}, rotation ${angle} degrees`;
}

/** ↔️ The whole-pixel offset of a move drag; Shift keeps the larger axis, `origin` is the moved content's corner that snaps. */
export function moveDelta(from: Point, to: Point, shift = false, origin: Point = [0, 0], snap: Snap = keep): Point {
  let dx = to[0] - from[0], dy = to[1] - from[1];
  if (shift) { if (Math.abs(dx) >= Math.abs(dy)) dy = 0; else dx = 0; }
  const at = snap([origin[0] + dx, origin[1] + dy]);
  return [Math.round(at[0] - origin[0]) + 0, Math.round(at[1] - origin[1]) + 0];
}

export const translation = (dx: number, dy: number, pivot: Point = [0, 0]): TransformControlsV1 => ({
  pivotX: pivot[0], pivotY: pivot[1], translateX: dx, translateY: dy, scaleX: 1, scaleY: 1, rotationDegrees: 0, skewXDegrees: 0, skewYDegrees: 0,
  flipHorizontal: false, flipVertical: false, constrainProportions: false,
});

const cropFrame = (rect: CropRect): Frame => ({ ...rect, placement: IDENTITY });
const wholeRect = (left: number, top: number, right: number, bottom: number): CropRect => {
  const x = Math.round(Math.min(left, right)) + 0, y = Math.round(Math.min(top, bottom)) + 0;
  return { x, y, width: Math.min(16384, Math.max(1, Math.round(Math.max(left, right)) - x)), height: Math.min(16384, Math.max(1, Math.round(Math.max(top, bottom)) - y)) };
};

export function cropHit(rect: CropRect, view: Matrix, screen: Point): CropHandle {
  const frame = cropFrame(rect);
  for (let index = 0; index < 8; index++) {
    if (distance(apply(view, handleLocal(frame, index)), screen) <= HANDLE_RADIUS) return { kind: "resize", index };
  }
  return within(frame, apply(invert(view), screen)) ? { kind: "move" } : { kind: "new" };
}

/** ✂️ The crop rectangle after a drag from `from` to `to` in canvas pixels; Shift keeps the proportions of `start`, and squares a new one. */
export function cropDrag(start: CropRect, handle: CropHandle, from: Point, to: Point, shift = false, snap: Snap = keep): CropRect {
  const dx = to[0] - from[0], dy = to[1] - from[1];
  if (handle.kind === "move") {
    const at = snap([start.x + dx, start.y + dy]);
    return { x: Math.round(at[0]) + 0, y: Math.round(at[1]) + 0, width: start.width, height: start.height };
  }
  if (handle.kind !== "resize") {
    const a = snap(from);
    let [bx, by] = snap(to);
    if (shift) {
      const side = Math.max(Math.abs(bx - a[0]), Math.abs(by - a[1]));
      bx = a[0] + (bx < a[0] ? -side : side);
      by = a[1] + (by < a[1] ? -side : side);
    }
    return wholeRect(a[0], a[1], bx, by);
  }
  const index = handle.index;
  const grabbed = handleLocal(cropFrame(start), index);
  const target = snap([grabbed[0] + dx, grabbed[1] + dy]);
  let left = start.x, top = start.y, right = start.x + start.width, bottom = start.y + start.height;
  const wide = index !== 1 && index !== 5, high = index !== 3 && index !== 7;
  if (index === 0 || index === 6 || index === 7) left = target[0];
  if (index >= 2 && index <= 4) right = target[0];
  if (index <= 2) top = target[1];
  if (index >= 4 && index <= 6) bottom = target[1];
  if (shift) {
    const ratio = start.height / start.width;
    if (wide) {
      const height = Math.abs(right - left) * ratio;
      if (high && index <= 2) top = bottom - height; else bottom = top + height;
    } else right = left + Math.abs(bottom - top) / ratio;
  }
  return wholeRect(left, top, right, bottom);
}

/** ⌨️ Arrows move the crop rectangle 1 px (Shift 10); with Alt they change its width or height. */
export function cropKeyStep(rect: CropRect, key: string, modifiers: Modifiers = {}): CropRect | null {
  const step = arrow(key);
  if (!step) return null;
  const amount = modifiers.shift ? 10 : 1;
  return modifiers.alt
    ? { ...rect, width: Math.min(16384, Math.max(1, rect.width + step[0] * amount)), height: Math.min(16384, Math.max(1, rect.height - step[1] * amount)) }
    : { ...rect, x: rect.x + step[0] * amount, y: rect.y + step[1] * amount };
}

/** 🔲️ The four rectangles `[x0, y0, x1, y1]` (top, bottom, left, right) that cover a viewport of `size` outside `inner`. */
export function surround(inner: readonly [number, number, number, number], size: readonly [number, number]): [number, number, number, number][] {
  const clamp = (value: number, limit: number) => Math.min(Math.max(value, 0), limit);
  const left = clamp(inner[0], size[0]), right = clamp(inner[2], size[0]), top = clamp(inner[1], size[1]), bottom = clamp(inner[3], size[1]);
  return [[0, 0, size[0], top], [0, bottom, size[0], size[1]], [0, top, left, bottom], [right, top, size[0], bottom]];
}

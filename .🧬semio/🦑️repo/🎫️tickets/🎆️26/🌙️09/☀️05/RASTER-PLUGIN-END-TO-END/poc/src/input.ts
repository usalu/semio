/** 🖱️ Pointer, touch and keyboard operation of the canvas. */
import type { Layer, Rect, Snapshot } from "./doc.ts";
import { compose } from "./compose.ts";
import { Stroke } from "./paint.ts";
import { PROGRESS, busy, place, stage, task } from "./tasks.ts";
import type { Buffer } from "./ops.ts";
import { t, type Key } from "./i18n.ts";
import { PAINT, announce, bufferOf, canvas, doc, h, hex, rgb, size, state, status, view, $, type Tool } from "./state.ts";
import { draw, nodes, zoomAt } from "./render.ts";
import { addShape, bucket, cropTo, deselect, editable, select, shiftVector, textDialog } from "./commands.ts";
import { gradientFill } from "./effects.ts";
import { adjust, applyTransform, free, grab } from "./transform.ts";
import { setColor, updateOptions } from "./panels.ts";

export type Drag = { kind: Tool | "pan"; x0: number; y0: number; x1: number; y1: number; sx: number; sy: number; dx: number; dy: number; points: [number, number][]; mode: "replace" | "add" | "subtract"; stroke?: Stroke; state?: Snapshot; float?: HTMLCanvasElement; lifted?: Rect };
export type Press = { x: number; y: number; sx: number; sy: number; shift: boolean; alt: boolean; button: number; pressure: number; pen: boolean };
export let drag: Drag | null = null;
export let cloneSource: { x: number; y: number } | null = null;
let cloneOffset: { dx: number; dy: number } | null = null;
export let preview: { layer: Layer; canvas: HTMLCanvasElement } | null = null;
export const setPreview = (next: typeof preview) => (preview = next);
export const keyboard = { active: false, down: false, x: 0, y: 0, hover: null as { x: number; y: number } | null, crop: null as Rect | null, space: false };

function pick(x: number, y: number): void {
  const make = () => {
    const paint = h("canvas", { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true })!;
    paint.translate(-Math.floor(x), -Math.floor(y));
    return paint;
  };
  const target = make();
  compose(target, nodes(), make);
  const [r, g, b, a] = target.getImageData(0, 0, 1, 1).data;
  if (a) setColor(hex(r!, g!, b!));
}

export function begin(press: Press): void {
  if (busy || drag) return;
  const { x, y, sx, sy } = press;
  const kind = press.button === 1 || keyboard.space || state.tool === "hand" ? "pan" : press.button === 0 ? state.tool : null;
  if (!kind) return;
  const mode = press.shift ? "add" : press.alt ? "subtract" : state.mode;
  drag = { kind, x0: x, y0: y, x1: x, y1: y, sx, sy, dx: 0, dy: 0, points: [[x, y]], mode };
  if (PAINT.includes(kind as Tool)) {
    if (kind === "clone") {
      if (press.alt || state.settingSource) {
        cloneSource = { x: Math.round(x), y: Math.round(y) };
        cloneOffset = null;
        state.settingSource = false;
        drag = null;
        announce(t("setSource"));
        updateOptions();
        return draw(false);
      }
      if (!cloneSource) return void (status(t("cloneHint")), (drag = null));
      cloneOffset ??= { dx: cloneSource.x - Math.round(x), dy: cloneSource.y - Math.round(y) };
    }
    const target = state.target === "mask" && doc.layer.mask && kind !== "clone" ? "mask" : "pixels";
    if (target === "pixels" && !editable()) return void (drag = null);
    drag.state = doc.snapshot();
    drag.stroke = new Stroke(doc.layer, { size: state.size, hardness: kind === "pencil" ? 1 : state.hardness, opacity: state.opacity, color: rgb(state.fg), erase: kind === "eraser", target, clone: kind === "clone" ? cloneOffset! : undefined }, doc.selection, state.pressure && press.pen, size());
    drag.stroke.add(x, y, press.pressure || 1);
  } else if (kind === "eyedropper") pick(x, y);
  else if (kind === "bucket" || kind === "wand") {
    drag = null;
    const px = Math.floor(x), py = Math.floor(y);
    if (px < 0 || py < 0 || px >= doc.width || py >= doc.height) return;
    if (kind === "bucket") void bucket(px, py);
    else if (doc.layer.width) void select("wand", { kind: "wand", layer: bufferOf(doc.layer), x: px, y: py, tolerance: state.tolerance }, mode);
  } else if (kind === "text") {
    drag = null;
    const hit = [...doc.layers].reverse().find(l => l.kind === "text" && l.visible && l.text && Math.floor(x) >= 0 && Math.floor(y) >= 0 && Math.floor(x) < l.width && Math.floor(y) < l.height && l.data[(Math.floor(y) * l.width + Math.floor(x)) * 4 + 3]! > 0);
    if (hit) doc.active = doc.layers.indexOf(hit);
    textDialog(x, y, hit ?? null);
  } else if (kind === "move") drag.state = doc.snapshot();
  else if (kind === "transform") grab(x, y);
  draw(false);
}

export function move(press: Pick<Press, "x" | "y" | "sx" | "sy" | "shift" | "pressure">): void {
  const current = drag;
  if (!current) return;
  const { x, y, sx, sy } = press;
  if (current.kind === "pan") {
    view.x += sx - current.sx;
    view.y += sy - current.sy;
  } else if (current.stroke) current.stroke.add(x, y, press.pressure || 1);
  else if (current.kind === "eyedropper") pick(x, y);
  else if (current.kind === "transform") adjust(x, y, press.shift);
  else if (current.kind === "move") {
    current.dx = Math.round(x - current.x0);
    current.dy = Math.round(y - current.y0);
  } else {
    let nx = x, ny = y;
    if (press.shift && current.mode === "replace" && current.kind !== "gradient" && current.kind !== "lasso") {
      const side = Math.max(Math.abs(x - current.x0), Math.abs(y - current.y0));
      nx = current.x0 + Math.sign(x - current.x0) * side;
      ny = current.y0 + Math.sign(y - current.y0) * side;
    }
    current.x1 = nx;
    current.y1 = ny;
    const last = current.points.at(-1)!;
    if (Math.hypot(x - last[0], y - last[1]) * view.zoom > 2) current.points.push([x, y]);
    if (current.kind === "crop") keyboard.crop = { x: Math.round(Math.min(current.x0, nx)), y: Math.round(Math.min(current.y0, ny)), w: Math.round(Math.abs(nx - current.x0)), h: Math.round(Math.abs(ny - current.y0)) };
  }
  current.sx = sx;
  current.sy = sy;
  draw(current.kind === "move" || current.kind === "eyedropper" || current.kind === "transform");
}

async function finishMove(current: Drag): Promise<void> {
  const layer = doc.layer, { dx, dy } = current, before = current.state!;
  if (!dx && !dy) return draw();
  const family = doc.family(layer);
  if (!family.some(l => l.width)) return draw();
  await task("move", async run => {
    if (doc.selection && layer.kind === "pixels") {
      const moved = await run<{ layer: Buffer; selection: typeof doc.selection }>("moveSelection", [bufferOf(layer), size(), doc.selection, dx, dy, PROGRESS]);
      place(await stage(layer, moved.layer));
      doc.selection = moved.selection;
    } else {
      const grown = [];
      for (const part of family.filter(l => l.kind === "pixels" && l.width)) {
        const buffer = { ...bufferOf(part), x: part.x + dx, y: part.y + dy };
        const covers = buffer.x <= 0 && buffer.y <= 0 && buffer.x + buffer.width >= doc.width && buffer.y + buffer.height >= doc.height;
        grown.push(await stage(part, covers ? buffer : await run<Buffer>("extend", [buffer, size()])));
      }
      grown.forEach(place);
      for (const part of family) if (part.text || part.shape) shiftVector(part, dx, dy);
    }
    doc.record("move", before);
  });
  draw();
}

export function end(): void {
  const current = drag;
  if (!current) return;
  drag = null;
  const { kind, x0, y0, x1, y1, mode } = current;
  if (current.stroke) doc.record(kind as Key, current.state!, current.stroke.finish());
  else if (kind === "move") {
    drag = current;
    const settle = () => (drag = null);
    void finishMove(current).finally(settle);
  } else if (kind === "rect" || kind === "ellipse") {
    const rect = { x: Math.round(Math.min(x0, x1)), y: Math.round(Math.min(y0, y1)), w: Math.round(Math.abs(x1 - x0)), h: Math.round(Math.abs(y1 - y0)) };
    if (!rect.w || !rect.h) mode === "replace" && deselect();
    else void select(kind, { kind, rect }, mode);
  } else if (kind === "lasso") {
    if (current.points.length < 3) mode === "replace" && deselect();
    else void select("lasso", { kind: "polygon", points: current.points }, mode);
  } else if (kind === "transform") updateOptions();
  else if (kind === "gradient") gradientFill(x0, y0, x1, y1);
  else if (kind === "shape") addShape(x0, y0, x1, y1);
  else if (kind === "crop") updateOptions();
  draw(false);
}

export function abort(): void {
  const current = drag;
  if (!current) return;
  drag = null;
  current.stroke?.abort();
  if (current.kind === "crop") keyboard.crop = null;
  draw();
}

const fromEvent = (event: PointerEvent | WheelEvent) => {
  const box = canvas.getBoundingClientRect();
  const sx = event.clientX - box.left, sy = event.clientY - box.top;
  return { sx, sy, x: (sx - view.x) / view.zoom, y: (sy - view.y) / view.zoom };
};
const pressOf = (event: PointerEvent): Press => ({ ...fromEvent(event), shift: event.shiftKey, alt: event.altKey, button: event.button, pressure: event.pressure, pen: event.pointerType === "pen" });
const position = (x: number, y: number) => ($("position").textContent = `${Math.floor(x)}, ${Math.floor(y)}`);

const touches = new Map<number, { x: number; y: number }>();
let pinching = false;
function gesture(event: PointerEvent): boolean {
  if (event.pointerType !== "touch") return false;
  const before = [...touches.values()];
  touches.set(event.pointerId, { x: event.clientX, y: event.clientY });
  if (touches.size < 2) return pinching;
  if (!pinching) {
    pinching = true;
    keyboard.hover = null;
    abort();
    return true;
  }
  const after = [...touches.values()];
  const middle = (p: { x: number; y: number }[]) => ({ x: (p[0]!.x + p[1]!.x) / 2, y: (p[0]!.y + p[1]!.y) / 2 });
  const span = (p: { x: number; y: number }[]) => Math.max(1, Math.hypot(p[0]!.x - p[1]!.x, p[0]!.y - p[1]!.y));
  const box = canvas.getBoundingClientRect(), from = middle(before), to = middle(after);
  view.x += to.x - from.x;
  view.y += to.y - from.y;
  zoomAt(span(after) / span(before), to.x - box.left, to.y - box.top);
  return true;
}
function lifted(event: PointerEvent): boolean {
  if (event.pointerType !== "touch") return false;
  touches.delete(event.pointerId);
  keyboard.hover = null;
  const was = pinching;
  if (!touches.size) pinching = false;
  return was;
}

const CLICK: readonly Tool[] = ["bucket", "wand", "eyedropper", "text"];
function visible(): void {
  const sx = view.x + keyboard.x * view.zoom, sy = view.y + keyboard.y * view.zoom;
  const margin = 24;
  if (sx < margin) view.x += margin - sx;
  if (sy < margin) view.y += margin - sy;
  if (sx > canvas.clientWidth - margin) view.x -= sx - canvas.clientWidth + margin;
  if (sy > canvas.clientHeight - margin) view.y -= sy - canvas.clientHeight + margin;
}
const where = () => `${Math.floor(keyboard.x)}, ${Math.floor(keyboard.y)}`;
const synthetic = (shift: boolean, alt: boolean): Press => ({ x: keyboard.x, y: keyboard.y, sx: view.x + keyboard.x * view.zoom, sy: view.y + keyboard.y * view.zoom, shift, alt, button: 0, pressure: 1, pen: false });
function key(event: KeyboardEvent): void {
  if (busy || event.ctrlKey || event.metaKey) return;
  const arrows: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
  const arrow = arrows[event.key];
  const consume = () => (event.preventDefault(), event.stopPropagation());
  if (arrow) {
    consume();
    const step = event.shiftKey ? 10 : 1;
    if (!keyboard.active) Object.assign(keyboard, { active: true, x: Math.floor(doc.width / 2) + 0.5, y: Math.floor(doc.height / 2) + 0.5 });
    keyboard.x = Math.max(0.5, Math.min(doc.width - 0.5, keyboard.x + arrow[0] * step));
    keyboard.y = Math.max(0.5, Math.min(doc.height - 0.5, keyboard.y + arrow[1] * step));
    if (keyboard.down) move({ ...synthetic(false, false) });
    visible();
    position(keyboard.x, keyboard.y);
    announce(`${t("cursor")} ${where()}${keyboard.down ? `, ${t("drawing")}` : ""}`);
    draw(false);
  } else if (event.key === "Enter") {
    if (free && !keyboard.down) return (consume(), void applyTransform());
    if (state.tool === "crop" && keyboard.crop && !keyboard.down) return (consume(), cropTo(keyboard.crop), (keyboard.crop = null), updateOptions(), void announce(t("crop")));
    if (!keyboard.active) return;
    consume();
    if (keyboard.down) {
      keyboard.down = false;
      move(synthetic(false, false));
      end();
      announce(`${t(state.tool)}: ${t("finished")} ${where()}`);
    } else {
      begin(synthetic(event.shiftKey, event.altKey));
      if (CLICK.includes(state.tool) || !drag) (end(), announce(`${t(state.tool)} ${where()}`));
      else ((keyboard.down = true), announce(`${t(state.tool)}: ${t("started")} ${where()}`));
    }
  } else if (event.key === "Escape" && keyboard.active) {
    consume();
    if (keyboard.down) (abort(), (keyboard.down = false), announce(t("cancelled")));
    else ((keyboard.active = false), draw(false), announce(t("cursorOff")));
  }
}

export function attach(): void {
  canvas.addEventListener("pointerdown", event => {
    if (gesture(event)) return;
    canvas.focus({ preventScroll: true });
    canvas.setPointerCapture(event.pointerId);
    keyboard.active = keyboard.down = false;
    begin(pressOf(event));
  });
  canvas.addEventListener("pointermove", event => {
    if (gesture(event)) return;
    const press = pressOf(event);
    keyboard.hover = { x: press.x, y: press.y };
    position(press.x, press.y);
    if (keyboard.down) return;
    if (drag?.stroke) {
      const list = event.getCoalescedEvents?.() ?? [];
      for (const each of list.length ? list : [event]) move(pressOf(each));
    } else move(press);
    draw(false);
  });
  for (const type of ["pointerup", "pointercancel"] as const) canvas.addEventListener(type, event => (lifted(event) ? draw(false) : !keyboard.down && end()));
  canvas.addEventListener("pointerleave", () => ((keyboard.hover = null), draw(false)));
  canvas.addEventListener("wheel", event => {
    event.preventDefault();
    const { sx, sy } = fromEvent(event);
    if (event.ctrlKey || event.metaKey || (!event.shiftKey && !event.deltaX && Math.abs(event.deltaY) >= 40)) zoomAt(Math.exp(-event.deltaY * (event.ctrlKey ? 0.01 : 0.0015)), sx, sy);
    else {
      view.x -= event.deltaX;
      view.y -= event.deltaY;
      draw();
    }
  }, { passive: false });
  canvas.addEventListener("keydown", key);
}

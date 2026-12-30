/** 📐️ Free transform session with handles. */
import type { Layer, Pixels, Rect } from "./doc.ts";
import type { Buffer } from "./ops.ts";
import { t, type Key } from "./i18n.ts";
import { PROGRESS, busy, place, stage, task } from "./tasks.ts";
import { editable } from "./commands.ts";
import { draw, outline } from "./render.ts";
import { bufferOf, button, canvasOf, context, doc, field, h, size, state, status, view } from "./state.ts";
import { setTool, updateOptions } from "./panels.ts";

type Session = { layer: Layer; base: Buffer; baseCanvas: HTMLCanvasElement; source: Pixels; float: HTMLCanvasElement; cx: number; cy: number; sx: number; sy: number; angle: number; handle: [number, number] | "move" | "rotate"; from: { x: number; y: number; cx: number; cy: number; angle: number } };
export let free: Session | null = null;
export const dropSession = () => (free = null);
const HANDLES: [number, number][] = [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]];

export async function startTransform(): Promise<void> {
  if (free || !editable()) return;
  const layer = doc.layer, source = bufferOf(layer);
  const prepared = await task("transform", async run => {
    const lifted = await run<{ data: Pixels; rect: Rect } | null>("lift", [source, size(), doc.selection]);
    if (!lifted) return null;
    const base = doc.selection ? await run<Buffer>("clear", [source, size(), doc.selection, PROGRESS]) : { ...source, data: new Uint8ClampedArray(source.data.length) };
    return { lifted, base };
  });
  if (!prepared) return void status(t("emptyLayer"));
  const { lifted, base } = prepared, { rect } = lifted;
  const baseCanvas = await layer.prepare(base.data, base.width, base.height, base.mask);
  if (state.tool !== "transform" || doc.layer !== layer) return;
  free = { layer, base, baseCanvas, source: lifted.data, float: canvasOf(lifted.data, rect.w, rect.h), cx: rect.x + rect.w / 2, cy: rect.y + rect.h / 2, sx: 1, sy: 1, angle: 0, handle: "move", from: { x: 0, y: 0, cx: 0, cy: 0, angle: 0 } };
  updateOptions();
  draw();
}
function world(session: Session, hx: number, hy: number): [number, number] {
  const x = (hx * session.float.width * session.sx) / 2, y = (hy * session.float.height * session.sy) / 2;
  const c = Math.cos(session.angle), s = Math.sin(session.angle);
  return [session.cx + c * x - s * y, session.cy + s * x + c * y];
}
const handles = (session: Session): [number, number][] => {
  const [x, y] = world(session, 0, -1);
  const away = (28 / view.zoom) * Math.sign(session.sy || 1);
  return [...HANDLES.map(([hx, hy]) => world(session, hx, hy)), [x + Math.sin(session.angle) * away, y - Math.cos(session.angle) * away]];
};
export function drawHandles(): void {
  const points = handles(free!).map(([x, y]) => [view.x + x * view.zoom, view.y + y * view.zoom] as const);
  outline(() => {
    [0, 2, 4, 6, 0].forEach((i, n) => (n ? context.lineTo(...points[i]!) : context.moveTo(...points[i]!)));
    context.moveTo(...points[1]!);
    context.lineTo(...points[8]!);
  });
  for (const [x, y] of points) outline(() => context.rect(x - 4, y - 4, 8, 8));
}
export function grab(x: number, y: number): void {
  if (!free) return void startTransform();
  const points = handles(free);
  const hit = points.findIndex(p => Math.hypot(p[0] - x, p[1] - y) * view.zoom < 14);
  const dx = x - free.cx, dy = y - free.cy, c = Math.cos(free.angle), s = Math.sin(free.angle);
  const inside = Math.abs(c * dx + s * dy) <= Math.abs((free.float.width * free.sx) / 2) && Math.abs(-s * dx + c * dy) <= Math.abs((free.float.height * free.sy) / 2);
  free.handle = hit === 8 ? "rotate" : hit >= 0 ? HANDLES[hit]! : inside ? "move" : "rotate";
  free.from = { x, y, cx: free.cx, cy: free.cy, angle: free.angle };
}
export function adjust(x: number, y: number, shift: boolean): void {
  if (!free) return;
  const { handle, from } = free;
  if (handle === "move") {
    free.cx = from.cx + Math.round(x - from.x);
    free.cy = from.cy + Math.round(y - from.y);
  } else if (handle === "rotate") {
    const angle = from.angle + Math.atan2(y - free.cy, x - free.cx) - Math.atan2(from.y - free.cy, from.x - free.cx);
    free.angle = shift ? (Math.round(angle / (Math.PI / 12)) * Math.PI) / 12 : angle;
  } else {
    const [hx, hy] = handle;
    const anchor = world(free, -hx, -hy);
    const c = Math.cos(free.angle), s = Math.sin(free.angle);
    const lx = c * (x - anchor[0]) + s * (y - anchor[1]), ly = -s * (x - anchor[0]) + c * (y - anchor[1]);
    const limit = (v: number) => (Math.abs(v) < 0.01 ? 0.01 : Math.max(-100, Math.min(100, v)));
    let sx = hx ? limit((lx * hx) / free.float.width) : free.sx, sy = hy ? limit((ly * hy) / free.float.height) : free.sy;
    if (shift && hx && hy) sx = sy = Math.max(Math.abs(sx), Math.abs(sy));
    free.sx = sx;
    free.sy = sy;
    const [ax, ay] = world(free, -hx, -hy);
    free.cx += anchor[0] - ax;
    free.cy += anchor[1] - ay;
  }
}
export function transformFields(): Node[] {
  const session = free!;
  const input = (key: Key, value: number, set: (v: number) => void) => {
    const element = h("input", { type: "number", step: "any", value: String(Math.round(value * 100) / 100), onchange: () => (Number.isFinite(element.valueAsNumber) && set(element.valueAsNumber), draw()) });
    return field(key, element);
  };
  const scale = (percent: number) => Math.sign(percent || 1) * Math.max(0.01, Math.min(100, Math.abs(percent) / 100));
  return [input("positionX", session.cx, v => (session.cx = v)), input("positionY", session.cy, v => (session.cy = v)), input("scaleX", session.sx * 100, v => (session.sx = scale(v))), input("scaleY", session.sy * 100, v => (session.sy = scale(v))), input("angle", (session.angle * 180) / Math.PI, v => (session.angle = (v * Math.PI) / 180)), button("apply", () => void applyTransform()), button("cancel", () => setTool("move"))];
}
export async function applyTransform(): Promise<void> {
  const session = free;
  if (!session || busy) return;
  const { layer, sx, sy, angle, cx, cy, float, base } = session;
  const snap = (v: number) => (Math.abs(v - Math.round(v)) < 1e-9 ? Math.round(v) : v);
  const a = snap(Math.cos(angle) * sx), b = snap(Math.sin(angle) * sx), c = snap(-Math.sin(angle) * sy), d = snap(Math.cos(angle) * sy);
  const matrix = [a, b, c, d, cx - (a * float.width + c * float.height) / 2, cy - (b * float.width + d * float.height) / 2] as const;
  const before = doc.snapshot();
  await task("transform", async run => {
    const result = await run<Buffer>("transform", [base, size(), session.source, float.width, float.height, matrix, PROGRESS]);
    place(await stage(layer, result));
    free = null;
    doc.selection = null;
    doc.record("transform", before);
    setTool("move");
  });
}

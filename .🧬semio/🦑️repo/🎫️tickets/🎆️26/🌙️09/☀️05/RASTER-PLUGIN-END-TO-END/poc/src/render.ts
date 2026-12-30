/** 🖼️ Viewport rendering, overlays, marching ants, zoom and compositing on the page. */
import { compose, type Node as Composed } from "./compose.ts";
import type { Layer, Mask, Rect } from "./doc.ts";
import { union } from "./paint.ts";
import { PAINT, canvas, context, doc, h, state, view, $ } from "./state.ts";
import { drag, keyboard, cloneSource, preview } from "./input.ts";
import { free, drawHandles } from "./transform.ts";

export function nodes(layers: readonly Layer[] = doc.layers, override?: (layer: Layer) => Composed["paint"]): Composed[] {
  return layers.map(l => ({ id: l.id, parent: l.parent, kind: l.kind, visible: l.visible, opacity: l.opacity, blend: l.blend, x: l.x, y: l.y, adjust: l.adjust, source: l.width && l.height ? l.canvas : undefined, paint: override?.(l) ?? (l.width && l.height ? undefined : l.kind === "group" ? undefined : () => {}) }));
}
export function flattened(layers: Composed[] = nodes(), parent = 0): HTMLCanvasElement {
  const make = () => h("canvas", { width: doc.width, height: doc.height }).getContext("2d", { willReadFrequently: true })!;
  const target = make();
  compose(target, layers, make, parent);
  return target.canvas;
}

const scene = document.createElement("canvas");
const spare: CanvasRenderingContext2D[] = [];
export const frames: number[] = [];
let shownScene = "";
let scheduled = false;
let stale: Rect | boolean = true;
export function draw(content: Rect | boolean = true): void {
  if (content === true) stale = true;
  else if (content && stale !== true) stale = union(stale || null, content);
  if (scheduled) return;
  scheduled = true;
  requestAnimationFrame(render);
}

function substitute(layer: Layer): Composed["paint"] {
  if (preview?.layer === layer) {
    const shown = preview.canvas;
    return paint => paint.drawImage(shown, layer.x, layer.y, layer.width, layer.height);
  }
  const current = drag;
  if (current?.kind === "move" && doc.layer && doc.family(doc.layer).includes(layer) && layer.width) {
    if (current.float && layer === doc.layer) return paint => (paint.drawImage(layer.canvas, layer.x, layer.y), paint.drawImage(current.float!, current.lifted!.x + current.dx, current.lifted!.y + current.dy));
    if (!current.float) return paint => paint.drawImage(layer.canvas, layer.x + current.dx, layer.y + current.dy);
  }
  const session = free;
  if (session?.layer === layer)
    return paint => {
      paint.drawImage(session.baseCanvas, layer.x, layer.y);
      paint.save();
      paint.translate(session.cx, session.cy);
      paint.rotate(session.angle);
      paint.scale(session.sx, session.sy);
      paint.drawImage(session.float, -session.float.width / 2, -session.float.height / 2);
      paint.restore();
    };
  return undefined;
}

function paintScene(ratio: number, dirty: Rect | null): void {
  const inner = scene.getContext("2d")!;
  inner.save();
  inner.setTransform(ratio * view.zoom, 0, 0, ratio * view.zoom, ratio * view.x, ratio * view.y);
  inner.imageSmoothingEnabled = view.zoom < 2;
  inner.beginPath();
  if (dirty) inner.rect(dirty.x - 1, dirty.y - 1, dirty.w + 2, dirty.h + 2);
  else inner.rect(-view.x / view.zoom, -view.y / view.zoom, scene.width / ratio / view.zoom, scene.height / ratio / view.zoom);
  inner.clip();
  inner.clearRect(-view.x / view.zoom, -view.y / view.zoom, scene.width / ratio / view.zoom, scene.height / ratio / view.zoom);
  inner.beginPath();
  inner.rect(0, 0, doc.width, doc.height);
  inner.clip();
  let used = 0;
  const scratch = () => {
    const target = (spare[used++] ??= document.createElement("canvas").getContext("2d")!);
    target.canvas.width = scene.width;
    target.canvas.height = scene.height;
    return target;
  };
  compose(inner, nodes(doc.layers, substitute), scratch);
  inner.restore();
}

const checker = (() => {
  const tile = h("canvas", { width: 24, height: 24 });
  const paint = tile.getContext("2d")!;
  paint.fillStyle = "#fff";
  paint.fillRect(0, 0, 24, 24);
  paint.fillStyle = "#ccc";
  paint.fillRect(12, 0, 12, 12);
  paint.fillRect(0, 12, 12, 12);
  return context.createPattern(tile, "repeat")!;
})();

function render(): void {
  scheduled = false;
  if (!doc.layers.length) return;
  const started = performance.now();
  const stroking = !!drag?.stroke;
  if (drag?.stroke) {
    const dirty = drag.stroke.advance(8);
    if (dirty && stale !== true) stale = union(stale || null, dirty);
    if (drag.stroke.pending) requestAnimationFrame(() => draw(false));
  }
  const ratio = devicePixelRatio || 1;
  const width = canvas.clientWidth, height = canvas.clientHeight;
  for (const target of [canvas, scene]) if (target.width !== Math.round(width * ratio) || target.height !== Math.round(height * ratio)) (Object.assign(target, { width: Math.round(width * ratio), height: Math.round(height * ratio) }), (stale = true));
  const sceneKey = `${view.zoom},${view.x},${view.y}`;
  if (sceneKey !== shownScene || (stale && doc.layers.some(l => l.kind === "adjustment"))) stale = true;
  if (stale) paintScene(ratio, stale === true ? null : stale);
  stale = false;
  shownScene = sceneKey;

  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  context.clearRect(0, 0, width, height);
  const box = { x: view.x, y: view.y, w: doc.width * view.zoom, h: doc.height * view.zoom };
  context.save();
  context.beginPath();
  context.rect(box.x, box.y, box.w, box.h);
  context.clip();
  context.translate(box.x, box.y);
  context.fillStyle = checker;
  context.fillRect(-box.x, -box.y, width, height);
  context.restore();
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.drawImage(scene, 0, 0);
  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  drawAnts();
  drawOverlay();
  $("zoom").textContent = `${Math.round(view.zoom * 100)} %`;
  $("dimensions").textContent = `${doc.width} × ${doc.height}`;
  if (stroking) frames.push(performance.now() - started);
}

let antsKey = "";
let ants: number[] = [];
let antsSource: Mask | null = null;
function drawAnts(): void {
  const selection = doc.selection;
  if (!selection) return;
  const width = canvas.clientWidth, height = canvas.clientHeight;
  const shift = drag?.kind === "move" ? { x: drag.dx, y: drag.dy } : { x: 0, y: 0 };
  const key = `${view.zoom},${view.x},${view.y},${width},${height},${shift.x},${shift.y}`;
  if (key !== antsKey || antsSource !== selection) {
    antsKey = key;
    antsSource = selection;
    ants = [];
    const { bounds, data } = selection;
    const left = Math.max(0, Math.floor(view.x + (bounds.x + shift.x) * view.zoom) - 2), right = Math.min(width, Math.ceil(view.x + (bounds.x + shift.x + bounds.w) * view.zoom) + 2);
    const top = Math.max(0, Math.floor(view.y + (bounds.y + shift.y) * view.zoom) - 2), bottom = Math.min(height, Math.ceil(view.y + (bounds.y + shift.y + bounds.h) * view.zoom) + 2);
    const at = (sx: number, sy: number) => {
      const x = Math.floor((sx + 0.5 - view.x) / view.zoom) - shift.x, y = Math.floor((sy + 0.5 - view.y) / view.zoom) - shift.y;
      return x >= 0 && y >= 0 && x < doc.width && y < doc.height && data[y * doc.width + x]! >= 128;
    };
    for (let y = top; y < bottom; y++)
      for (let x = left; x < right; x++) if (at(x, y) && !(at(x - 1, y) && at(x + 1, y) && at(x, y - 1) && at(x, y + 1))) ants.push(x, y);
  }
  const phase = Math.floor(performance.now() / 120);
  for (const shade of [0, 1]) {
    context.fillStyle = shade ? "#000" : "#fff";
    for (let i = 0; i < ants.length; i += 2) if (((ants[i]! + ants[i + 1]! + phase) >> 2) % 2 === shade) context.fillRect(ants[i]!, ants[i + 1]!, 1.5, 1.5);
  }
}
setInterval(() => doc.selection && draw(false), 120);

export function outline(path: () => void): void {
  context.beginPath();
  path();
  context.lineWidth = 3;
  context.strokeStyle = "rgba(0,0,0,.6)";
  context.stroke();
  context.lineWidth = 1;
  context.strokeStyle = "#fff";
  context.stroke();
}
function drawOverlay(): void {
  const sx = (x: number) => view.x + x * view.zoom, sy = (y: number) => view.y + y * view.zoom;
  const cross = (x: number, y: number, arm: number) => outline(() => (context.moveTo(sx(x) - arm, sy(y)), context.lineTo(sx(x) + arm, sy(y)), context.moveTo(sx(x), sy(y) - arm), context.lineTo(sx(x), sy(y) + arm)));
  const crop = keyboard.crop;
  if (crop) outline(() => context.rect(sx(crop.x), sy(crop.y), crop.w * view.zoom, crop.h * view.zoom));
  if (drag && (drag.kind === "rect" || drag.kind === "ellipse" || drag.kind === "shape" || drag.kind === "gradient" || drag.kind === "lasso")) {
    const { x0, y0, x1, y1, kind, points } = drag;
    outline(() => {
      if (kind === "lasso") points.forEach(([x, y], i) => (i ? context.lineTo(sx(x), sy(y)) : context.moveTo(sx(x), sy(y))));
      else if (kind === "gradient" || (kind === "shape" && state.shape === "line")) (context.moveTo(sx(x0), sy(y0)), context.lineTo(sx(x1), sy(y1)));
      else if (kind === "ellipse" || (kind === "shape" && state.shape === "ellipse")) context.ellipse(sx((x0 + x1) / 2), sy((y0 + y1) / 2), (Math.abs(x1 - x0) * view.zoom) / 2, (Math.abs(y1 - y0) * view.zoom) / 2, 0, 0, Math.PI * 2);
      else context.rect(sx(x0), sy(y0), (x1 - x0) * view.zoom, (y1 - y0) * view.zoom);
    });
  }
  if (free) drawHandles();
  if (state.tool === "clone" && cloneSource) cross(cloneSource.x, cloneSource.y, 7);
  const pointer = keyboard.active ? keyboard : keyboard.hover;
  if (pointer && PAINT.includes(state.tool)) outline(() => context.arc(sx(pointer.x), sy(pointer.y), Math.max(1, (state.size * view.zoom) / 2), 0, Math.PI * 2));
  if (keyboard.active) cross(keyboard.x, keyboard.y, 14);
}

export function fit(): void {
  const width = canvas.clientWidth, height = canvas.clientHeight;
  view.zoom = Math.min((width - 32) / doc.width, (height - 32) / doc.height);
  if (!(view.zoom > 0)) view.zoom = 1;
  view.x = Math.round((width - doc.width * view.zoom) / 2);
  view.y = Math.round((height - doc.height * view.zoom) / 2);
  draw();
}
export function zoomAt(factor: number, x = canvas.clientWidth / 2, y = canvas.clientHeight / 2): void {
  const zoom = Math.max(0.02, Math.min(64, view.zoom * factor));
  view.x = x - ((x - view.x) * zoom) / view.zoom;
  view.y = y - ((y - view.y) * zoom) / view.zoom;
  view.zoom = zoom;
  draw();
}

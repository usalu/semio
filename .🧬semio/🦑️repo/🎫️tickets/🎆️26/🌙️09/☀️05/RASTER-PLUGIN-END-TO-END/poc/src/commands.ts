/** 🧰️ Layer, selection, pixel, vector and image commands. */
import { Layer, readRect, writeRect, type Bytes, type Mask, type Rect, type ShapeParams, type TextParams } from "./doc.ts";
import type { Buffer, Flat, SelectMode, Shape, Turn } from "./ops.ts";
import { t, type Key } from "./i18n.ts";
import { PROGRESS, busy, place, stage, task, type Placed, type Run } from "./tasks.ts";
import { bufferOf, canvasOf, choice, dialog, doc, everything, field, h, notice, numberInput, rgb, size, state, status } from "./state.ts";
import { fit } from "./render.ts";

export function editable(layer: Layer = doc.layer): boolean {
  if (layer.kind !== "pixels") return (status(t(layer.kind === "text" || layer.kind === "shape" ? "rasterizeFirst" : "notPixels")), false);
  if (!layer.visible) return (status(t("hidden")), false);
  return true;
}
export function insert(layer: Layer): void {
  layer.parent = doc.layer.parent;
  doc.layers = [...doc.layers.slice(0, doc.active + 1), layer, ...doc.layers.slice(doc.active + 1)];
  doc.active++;
}
export const blank = (name: string) => new Layer(name, doc.width, doc.height);
export function placedLayer(name: string, data: Uint8ClampedArray<ArrayBuffer>, rect: Rect): Layer {
  const layer = new Layer(name, rect.w, rect.h, data);
  const left = Math.min(0, rect.x), top = Math.min(0, rect.y), right = Math.max(doc.width, rect.x + rect.w), bottom = Math.max(doc.height, rect.y + rect.h);
  if (left === rect.x && top === rect.y && right - left === rect.w && bottom - top === rect.h) return (Object.assign(layer, { x: left, y: top }), layer);
  const full = new Uint8ClampedArray((right - left) * (bottom - top) * 4);
  for (let y = 0; y < rect.h; y++) full.set(data.subarray(y * rect.w * 4, (y + 1) * rect.w * 4), ((y + rect.y - top) * (right - left) + rect.x - left) * 4);
  layer.replace(full, right - left, bottom - top);
  return Object.assign(layer, { x: left, y: top });
}
export const nextName = () => `${t("layer")} ${doc.layers.length + 1}`;

const siblings = () => doc.children(doc.layer.parent);
const activate = (layer: Layer) => (doc.active = doc.layers.indexOf(layer));
function without(family: Layer[]): void {
  const index = doc.active;
  doc.layers = doc.layers.filter(l => !family.includes(l));
  doc.active = Math.max(0, Math.min(index, doc.layers.length - 1));
}
function cloneFamily(layer: Layer, parent: number): Layer[] {
  const copy = new Layer(layer.name, 0, 0);
  Object.assign(copy, layer.props(), { parent });
  if (layer.width) copy.replace(layer.data.slice(), layer.width, layer.height, layer.mask?.slice() ?? null);
  return [...doc.children(layer.id).flatMap(child => cloneFamily(child, copy.id)), copy];
}
function reorder(step: number): void {
  const list = siblings(), other = list[list.indexOf(doc.layer) + step];
  if (!other) return;
  doc.run(step > 0 ? "up" : "down", () => {
    const layer = doc.layer, layers = [...doc.layers];
    const a = layers.indexOf(layer), b = layers.indexOf(other);
    [layers[a], layers[b]] = [other, layer];
    doc.layers = layers;
    activate(layer);
  });
}
export const flats = (layers: Layer[], roots: Layer[]): Flat[] => layers.map(l => ({ id: l.id, parent: roots.includes(l) ? 0 : l.parent, kind: l.kind, visible: l.visible, opacity: l.opacity, blend: l.blend, x: l.x, y: l.y, adjust: l.adjust, pixels: l.width ? bufferOf(l) : null }));
async function combine(label: Key, parts: Layer[], parent: number, name: string): Promise<void> {
  const keep = parts.flatMap(part => doc.family(part));
  const index = Math.min(...keep.map(l => doc.layers.indexOf(l)));
  const flat = flats(doc.layers.filter(l => keep.includes(l)), parts);
  const before = doc.snapshot();
  await task(label, async run => {
    const data = await run<Uint8ClampedArray<ArrayBuffer>>("flatten", [flat, size(), PROGRESS]);
    const merged = new Layer(name);
    merged.parent = parent;
    place(await stage(merged, { data, width: doc.width, height: doc.height, x: 0, y: 0, mask: null }));
    const rest = doc.layers.filter(l => !keep.includes(l));
    doc.layers = [...rest.slice(0, index), merged, ...rest.slice(index)];
    activate(merged);
    doc.record(label, before);
  });
}

export const layerCommands = {
  addLayer: () => doc.run("addLayer", () => insert(blank(nextName()))),
  duplicate: () => doc.run("duplicate", () => {
    const source = doc.layer, copies = cloneFamily(source, source.parent), top = copies.at(-1)!;
    top.name = `${source.name} 2`;
    doc.layers = [...doc.layers.slice(0, doc.active + 1), ...copies, ...doc.layers.slice(doc.active + 1)];
    activate(top);
  }),
  delete: () => doc.family(doc.layer).length < doc.layers.length && doc.run("delete", () => without(doc.family(doc.layer))),
  up: () => reorder(1),
  down: () => reorder(-1),
  mergeDown: () => {
    const list = siblings(), below = list[list.indexOf(doc.layer) - 1];
    if (below && below.kind !== "adjustment") void combine("mergeDown", [below, doc.layer], below.parent, below.name);
  },
  flatten: () => doc.layers.length > 1 && void combine("flatten", doc.children(0), 0, t("background_layer")),
  group: () => doc.run("group", () => {
    const layer = doc.layer, group = new Layer(`${t("groupLayer")} ${doc.layers.filter(l => l.kind === "group").length + 1}`);
    group.kind = "group";
    group.parent = layer.parent;
    layer.parent = group.id;
    doc.layers = [...doc.layers.slice(0, doc.active + 1), group, ...doc.layers.slice(doc.active + 1)];
    activate(group);
  }),
  ungroup: () => doc.layer.kind === "group" && doc.run("ungroup", () => {
    const group = doc.layer, children = doc.children(group.id);
    for (const child of children) child.parent = group.parent;
    const rest = doc.layers.filter(l => !children.includes(l));
    const index = rest.indexOf(group);
    doc.layers = [...rest.slice(0, index), ...children, ...rest.slice(index + 1)];
    doc.active = Math.max(0, children.length ? index + children.length - 1 : index - 1);
  }),
  rasterize: () => (doc.layer.kind === "text" || doc.layer.kind === "shape") && doc.run("rasterize", () => Object.assign(doc.layer, { kind: "pixels", text: null, shape: null })),
};
export const moveInto = (group: number) => doc.run("moveInto", () => {
  const layer = doc.layer;
  layer.parent = group;
  doc.layers = [...doc.layers.filter(l => l !== layer), layer];
  activate(layer);
});

export function drawText(paint: CanvasRenderingContext2D, p: TextParams): void {
  paint.fillStyle = p.color;
  paint.textBaseline = "top";
  paint.font = `${p.size}px ${p.font}`;
  p.value.split("\n").forEach((line, i) => paint.fillText(line, p.x, p.y + i * p.size * 1.2));
}
export function drawShape(paint: CanvasRenderingContext2D, p: ShapeParams): void {
  const { x0, y0, x1, y1 } = p;
  paint.fillStyle = paint.strokeStyle = p.color;
  paint.lineWidth = p.lineWidth;
  paint.lineCap = "round";
  paint.beginPath();
  if (p.shape === "line") return (paint.moveTo(x0, y0), paint.lineTo(x1, y1), paint.stroke());
  if (p.shape === "ellipse") paint.ellipse((x0 + x1) / 2, (y0 + y1) / 2, Math.abs(x1 - x0) / 2, Math.abs(y1 - y0) / 2, 0, 0, Math.PI * 2);
  else paint.rect(Math.min(x0, x1), Math.min(y0, y1), Math.abs(x1 - x0), Math.abs(y1 - y0));
  if (p.filled) paint.fill();
  else paint.stroke();
}
function extentOf(paint: CanvasRenderingContext2D, layer: Layer): Rect {
  let left = 0, top = 0, right = 0, bottom = 0;
  if (layer.text) {
    const p = layer.text, lines = p.value.split("\n");
    paint.font = `${p.size}px ${p.font}`;
    left = p.x - p.size;
    top = p.y - p.size;
    right = p.x + Math.max(...lines.map(line => paint.measureText(line).width)) + p.size;
    bottom = p.y + lines.length * p.size * 1.2 + p.size;
  }
  if (layer.shape) {
    const p = layer.shape, pad = p.lineWidth + 2;
    left = Math.min(p.x0, p.x1) - pad;
    top = Math.min(p.y0, p.y1) - pad;
    right = Math.max(p.x0, p.x1) + pad;
    bottom = Math.max(p.y0, p.y1) + pad;
  }
  const x = Math.max(0, Math.floor(left)), y = Math.max(0, Math.floor(top));
  return { x, y, w: Math.min(doc.width, Math.ceil(right)) - x, h: Math.min(doc.height, Math.ceil(bottom)) - y };
}
export function renderVector(layer: Layer): void {
  const probe = h("canvas", { width: 1, height: 1 }).getContext("2d")!;
  const area = extentOf(probe, layer);
  const data = new Uint8ClampedArray(doc.width * doc.height * 4);
  if (area.w > 0 && area.h > 0) {
    const paint = h("canvas", { width: area.w, height: area.h }).getContext("2d", { willReadFrequently: true })!;
    paint.translate(-area.x, -area.y);
    if (layer.text) drawText(paint, layer.text);
    if (layer.shape) drawShape(paint, layer.shape);
    writeRect(data, doc.width, area, paint.getImageData(0, 0, area.w, area.h).data);
  }
  layer.x = layer.y = 0;
  layer.replace(data, doc.width, doc.height, null);
}
export function shiftVector(layer: Layer, dx: number, dy: number): void {
  if (layer.text) layer.text = { ...layer.text, x: layer.text.x + dx, y: layer.text.y + dy };
  if (layer.shape) layer.shape = { ...layer.shape, x0: layer.shape.x0 + dx, y0: layer.shape.y0 + dy, x1: layer.shape.x1 + dx, y1: layer.shape.y1 + dy };
  renderVector(layer);
}
export function addShape(x0: number, y0: number, x1: number, y1: number): void {
  if (Math.hypot(x1 - x0, y1 - y0) < 2) return;
  doc.run("shape", () => {
    const layer = blank(t(state.shape === "rectangle" ? "rectangle" : state.shape === "ellipse" ? "ellipseShape" : "line"));
    Object.assign(layer, { kind: "shape", opacity: state.opacity, shape: { shape: state.shape, x0, y0, x1, y1, color: state.fg, filled: state.filled, lineWidth: state.lineWidth } });
    renderVector(layer);
    insert(layer);
  });
}
export function textDialog(x: number, y: number, existing: Layer | null = null): void {
  const old = existing?.text;
  const value = h("textarea", { rows: 3, required: true, value: old?.value ?? "" });
  const fontSize = numberInput(old?.size ?? Math.max(12, Math.round(doc.height / 12)), 4, 2000);
  const font = choice(old?.font ?? "sans-serif", [["sans-serif", "Sans"], ["serif", "Serif"], ["monospace", "Mono"]]);
  const color = h("input", { type: "color", value: old?.color ?? state.fg });
  dialog("text", [field("textValue", value), field("fontSize", fontSize), field("font", font), field("foreground", color)], { apply: () => {
    const text: TextParams = { value: value.value, size: Number(fontSize.value), font: font.value, color: color.value, x: Math.round(old?.x ?? x), y: Math.round(old?.y ?? y) };
    doc.run("text", () => {
      const layer = existing ?? blank("");
      layer.name = text.value.split("\n")[0]!.slice(0, 24);
      layer.kind = "text";
      layer.text = text;
      renderVector(layer);
      if (!existing) insert(layer);
    });
  } });
}
export function shapeDialog(layer: Layer): void {
  const old = layer.shape!;
  const number = (value: number) => numberInput(Math.round(value), -16384, 32768);
  const kind = choice(old.shape, [["rectangle", t("rectangle")], ["ellipse", t("ellipseShape")], ["line", t("line")]]);
  const color = h("input", { type: "color", value: old.color });
  const filled = h("input", { type: "checkbox", checked: old.filled });
  const width = numberInput(old.lineWidth, 1, 100);
  const x0 = number(old.x0), y0 = number(old.y0), x1 = number(old.x1), y1 = number(old.y1);
  dialog("editShape", [field("kind", kind), field("foreground", color), field("filled", filled), field("stroke", width), field("x0", x0), field("y0", y0), field("x1", x1), field("y1", y1)], { apply: () => doc.run("editShape", () => {
    layer.shape = { shape: kind.value as ShapeParams["shape"], color: color.value, filled: filled.checked, lineWidth: Number(width.value), x0: Number(x0.value), y0: Number(y0.value), x1: Number(x1.value), y1: Number(y1.value) };
    renderVector(layer);
  }) });
}

export async function select(label: Key, shape: Shape, mode: SelectMode = "replace"): Promise<void> {
  const before = doc.snapshot();
  await task(label, async run => {
    doc.selection = await run<Mask | null>("select", [shape, size(), doc.selection, mode, PROGRESS]);
    doc.record(label, before);
  });
}
export const selectAll = () => select("selectAll", { kind: "all" });
export const invertSelection = () => select("invertSelection", { kind: "invert" });
export const deselect = () => doc.selection && doc.run("deselect", () => (doc.selection = null));

async function pixelTask(label: Key, work: (run: Run, buffer: Buffer) => Promise<Buffer>, layer: Layer = doc.layer): Promise<void> {
  if (!editable(layer)) return;
  const before = doc.snapshot();
  await task(label, async run => {
    place(await stage(layer, await work(run, bufferOf(layer))));
    doc.record(label, before);
  });
}
export const removeSelection = (label: Key = "clear") => pixelTask(label, (run, buffer) => run("clear", [buffer, size(), doc.selection, PROGRESS]));
export const fillWith = (color: string, label: Key = "fillSelection") => pixelTask(label, (run, buffer) => run("fill", [buffer, size(), doc.selection, rgb(color), state.opacity, PROGRESS]));
export async function bucket(x: number, y: number): Promise<void> {
  await pixelTask("bucket", async (run, buffer) => {
    const found = await run<Mask | null>("select", [{ kind: "wand", layer: buffer, x, y, tolerance: state.tolerance }, size(), null, "replace", PROGRESS]);
    if (doc.selection && found) for (let i = 0; i < found.data.length; i++) found.data[i] = Math.min(found.data[i]!, doc.selection.data[i]!);
    return found ? run("fill", [buffer, size(), found, rgb(state.fg), state.opacity, PROGRESS]) : buffer;
  });
}

export let clipboard: { data: Uint8ClampedArray<ArrayBuffer>; rect: Rect } | null = null;
export async function copy(label: Key = "copy"): Promise<boolean> {
  if (!doc.layer.width) return false;
  const lifted = await task(label, run => run<{ data: Uint8ClampedArray<ArrayBuffer>; rect: Rect } | null>("lift", [bufferOf(doc.layer), size(), doc.selection]));
  if (!lifted) return false;
  clipboard = lifted;
  canvasOf(lifted.data, lifted.rect.w, lifted.rect.h).toBlob(blob => blob && navigator.clipboard?.write?.([new ClipboardItem({ "image/png": blob })]).catch(() => {}));
  return true;
}
export const cut = async () => editable() && (await copy("cut")) && (await removeSelection("cut"));
export const pasteInternal = () => clipboard && doc.run("paste", () => insert(placedLayer(nextName(), clipboard!.data.slice(), clipboard!.rect)));

async function geometry(label: Key, to: { width: number; height: number }, work: (run: Run, buffer: Buffer) => Promise<Buffer>): Promise<void> {
  const before = doc.snapshot();
  let vectors = 0;
  await task(label, async (run, progress) => {
    const placed: Placed[] = [];
    const pixels = doc.layers.filter(l => l.width);
    for (const [i, layer] of pixels.entries()) {
      progress(i / pixels.length);
      placed.push(await stage(layer, await work(run, bufferOf(layer))));
    }
    for (const layer of doc.layers) if (layer.text || layer.shape) (Object.assign(layer, { kind: "pixels", text: null, shape: null }), vectors++);
    doc.width = to.width;
    doc.height = to.height;
    doc.selection = null;
    placed.forEach(place);
    doc.record(label, before);
  });
  if (vectors) notice(t("vectorsRasterized"));
  fit();
}
export const turn = (label: Key, kind: Turn) => {
  const turned = kind === "cw" || kind === "ccw", from = size();
  return geometry(label, { width: turned ? from.height : from.width, height: turned ? from.width : from.height }, (run, buffer) => run("rearrange", [buffer, from, kind]));
};
export const resizeImage = (width: number, height: number) => {
  const from = size();
  return geometry("resize", { width, height }, (run, buffer) => run("resize", [buffer, from, { width, height }]));
};
export function cropTo(rect: Rect): void {
  const x = Math.max(0, rect.x), y = Math.max(0, rect.y);
  const inside = { x, y, w: Math.min(doc.width, rect.x + rect.w) - x, h: Math.min(doc.height, rect.y + rect.h) - y };
  if (inside.w <= 0 || inside.h <= 0 || busy) return;
  doc.run("crop", () => {
    doc.width = inside.w;
    doc.height = inside.h;
    doc.selection = null;
    for (const layer of doc.layers) {
      if (layer.text || layer.shape) shiftVector(layer, -inside.x, -inside.y);
      else if (layer.width) (Object.assign(layer, { x: layer.x - inside.x, y: layer.y - inside.y }));
    }
  });
  fit();
}
export function selectionInLayer(layer: Layer, canvasOnly = false): Bytes | undefined {
  const selection = doc.selection;
  const covers = layer.x === 0 && layer.y === 0 && layer.width === doc.width && layer.height === doc.height;
  if (!selection && (!canvasOnly || covers)) return undefined;
  if (covers) return selection!.data.slice();
  const out = new Uint8Array(layer.width * layer.height);
  const area = selection?.bounds ?? everything();
  for (let y = area.y; y < area.y + area.h; y++) {
    const at = (y - layer.y) * layer.width + area.x - layer.x;
    if (selection) out.set(selection.data.subarray(y * doc.width + area.x, y * doc.width + area.x + area.w), at);
    else out.fill(255, at, at + area.w);
  }
  return out;
}
export const canvasWindow = (layer: Layer) => readRect(layer.data, layer.width, { x: -layer.x, y: -layer.y, w: doc.width, h: doc.height });

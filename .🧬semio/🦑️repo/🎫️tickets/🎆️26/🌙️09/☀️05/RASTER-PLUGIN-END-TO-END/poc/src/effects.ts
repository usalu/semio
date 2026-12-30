/** 🎛️ Destructive filters with live preview, adjustment layers, curves, gradient and selection morphology. */
import { curveTable } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import type { PixelOperation } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import type { AdjustParams, Layer, Mask, Pixels } from "./doc.ts";
import type { Morph } from "./morph.ts";
import type { Filter } from "./worker.ts";
import { runFilter, type Task } from "./filters.ts";
import { busy, place, stage, task } from "./tasks.ts";
import { blank, editable, insert, selectionInLayer } from "./commands.ts";
import { draw } from "./render.ts";
import { setPreview, preview } from "./input.ts";
import { choice, dialog, doc, field, h, numberInput, rgb, size, slider, state, status } from "./state.ts";
import { t, type Key } from "./i18n.ts";

type Values = Record<string, number>;
type Spec = { sliders: [Key, number, number, number, number][]; custom?: (change: () => void, proxy: Pixels) => Node[]; build: (v: Values, scale: number) => Filter[] };
const edit = (operation: PixelOperation): Filter => ({ engine: "edit", operation });
export const FILTERS: Partial<Record<Key, () => Spec>> = {
  brightnessContrast: () => ({ sliders: [["brightness", -100, 100, 0, 1], ["contrast", -100, 100, 0, 1]], build: v => [...(v.brightness ? [edit({ kind: "brightness", value: v.brightness / 100 })] : []), ...(v.contrast ? [edit({ kind: "contrast", value: v.contrast / 100 })] : [])] }),
  hueSaturation: () => ({ sliders: [["hue", -180, 180, 0, 1], ["saturation", -100, 100, 0, 1], ["lightness", -100, 100, 0, 1]], build: v => [{ engine: "effect", effect: { kind: "hueSaturation", hue: v.hue!, saturation: v.saturation!, lightness: v.lightness! } }] }),
  levels: () => ({ sliders: [["inputBlack", 0, 254, 0, 1], ["inputWhite", 1, 255, 255, 1], ["gamma", 10, 999, 100, 1], ["outputBlack", 0, 255, 0, 1], ["outputWhite", 0, 255, 255, 1]], build: v => [{ engine: "effect", effect: { kind: "levels", channel: "rgb", inputBlack: Math.min(v.inputBlack!, v.inputWhite! - 1), inputWhite: v.inputWhite!, gamma: v.gamma!, outputBlack: v.outputBlack!, outputWhite: v.outputWhite! } }] }),
  blur: () => ({ sliders: [["radius", 0, 16, 4, 1]], build: (v, scale) => (v.radius ? [edit({ kind: "blur", value: Math.max(1, Math.round(v.radius * scale)) })] : []) }),
  sharpen: () => ({ sliders: [["strength", 0, 5, 1, 0.1]], build: v => (v.strength ? [edit({ kind: "sharpen", value: v.strength })] : []) }),
  curves: () => {
    let curve: Curve = { channel: "rgb", points: [[0, 0], [255, 255]] };
    return { sliders: [], custom: (change, proxy) => curvesWidget(curve, proxy, next => ((curve = next), change())), build: () => (curve.points.join() === "0,0,255,255" ? [] : [{ engine: "effect", effect: { kind: "curves", ...curve } }]) };
  },
};

function chain(filters: Filter[], data: Pixels, width: number, height: number, selection: Uint8Array | undefined, progress: (done: number) => void): Task<Pixels> {
  let current: Task<Pixels> | null = null, stopped = false;
  const result = (async () => {
    let pixels = data;
    for (let i = 0; i < filters.length; i++) {
      if (stopped) throw new DOMException("cancelled", "AbortError");
      current = runFilter(filters[i]!, pixels, width, height, selection, done => progress((i + done) / filters.length));
      pixels = await current.result;
    }
    return pixels;
  })();
  return { result, cancel: () => ((stopped = true), current?.cancel()) };
}

export async function applyFilters(label: Key, filters: Filter[], canvasOnly = false, layer: Layer = doc.layer): Promise<void> {
  if (!editable(layer) || !filters.length) return;
  const before = doc.snapshot();
  await task(label, async (_, progress, watch) => {
    const data = await watch(chain(filters, layer.data, layer.width, layer.height, selectionInLayer(layer, canvasOnly), progress));
    place(await stage(layer, { data, width: layer.width, height: layer.height, x: layer.x, y: layer.y, mask: layer.mask }));
    doc.record(label, before);
  });
}
export const instant = (label: Key, operation: PixelOperation) => applyFilters(label, [edit(operation)]);

function proxyOf(source: HTMLCanvasElement) {
  const scale = Math.min(1, Math.sqrt(600000 / (source.width * source.height)));
  const width = Math.max(1, Math.round(source.width * scale)), height = Math.max(1, Math.round(source.height * scale));
  const target = h("canvas", { width, height });
  const paint = target.getContext("2d", { willReadFrequently: true })!;
  paint.drawImage(source, 0, 0, width, height);
  return { scale, width, height, pixels: paint.getImageData(0, 0, width, height).data };
}

export function filterDialog(label: Key): void {
  if (busy || !editable()) return;
  const layer = doc.layer, spec = FILTERS[label]!();
  const { scale, width, height, pixels } = proxyOf(layer.canvas);
  let mask: Uint8Array | undefined;
  const selection = selectionInLayer(layer);
  if (selection) {
    mask = new Uint8Array(width * height);
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) mask[y * width + x] = selection[Math.floor(y / scale) * layer.width + Math.floor(x / scale)] ?? 0;
  }
  const values: Values = Object.fromEntries(spec.sliders.map(s => [s[0], s[3]]));
  let running: Task<Pixels> | null = null, pending = false, closed = false;
  const show = (data: Pixels) => {
    const target = preview?.canvas ?? h("canvas", { width, height });
    target.getContext("2d")!.putImageData(new ImageData(data, width, height), 0, 0);
    setPreview({ layer, canvas: target });
    draw();
  };
  const refresh = async () => {
    if (running) return void (pending = true);
    const started = performance.now();
    running = chain(spec.build(values, scale), pixels, width, height, mask, () => {});
    try {
      const out = await running.result;
      if (!closed) (show(out), status(`${t("preview")} · ${Math.round(performance.now() - started)} ms`));
    } catch {}
    running = null;
    if (pending && !closed) ((pending = false), void refresh());
  };
  dialog(label, [...(spec.custom?.(() => void refresh(), pixels) ?? []), ...spec.sliders.map(([key, min, max, value, step]) => slider(key, min, max, value, step, next => ((values[key] = next), void refresh())))], {
    apply: () => void applyFilters(label, spec.build(values, 1), false, layer),
    closed: () => {
      closed = true;
      running?.cancel();
      setPreview(null);
      draw();
    },
  }).classList.add("side");
  void refresh();
}

const ADJUSTMENTS: Record<AdjustParams["type"], { params: AdjustParams; sliders: [Key, number, number][] }> = {
  brightnessContrast: { params: { type: "brightnessContrast", brightness: 0, contrast: 0 }, sliders: [["brightness", -100, 100], ["contrast", -100, 100]] },
  levels: { params: { type: "levels", inputBlack: 0, inputWhite: 255, gamma: 100, outputBlack: 0, outputWhite: 255 }, sliders: [["inputBlack", 0, 254], ["inputWhite", 1, 255], ["gamma", 10, 999], ["outputBlack", 0, 255], ["outputWhite", 0, 255]] },
  curves: { params: { type: "curves", channel: "rgb", points: [[0, 0], [255, 255]] }, sliders: [] },
  invert: { params: { type: "invert" }, sliders: [] },
};
const ADJUSTMENT_NAMES: Record<AdjustParams["type"], Key> = { brightnessContrast: "brightnessContrast", levels: "levels", curves: "curves", invert: "invert" };

export function addAdjustment(type: AdjustParams["type"]): void {
  if (busy) return;
  const before = doc.snapshot();
  const layer = blank(t(ADJUSTMENT_NAMES[type]));
  layer.replace(new Uint8ClampedArray(0), 0, 0);
  layer.kind = "adjustment";
  layer.adjust = ADJUSTMENTS[type].params;
  insert(layer);
  doc.record("adjustment", before);
  if (type !== "invert") adjustmentDialog(layer);
}
export function adjustmentDialog(layer: Layer): void {
  const before = doc.snapshot(), original = layer.adjust!;
  const change = (next: AdjustParams) => ((layer.adjust = next), draw());
  let applied = false;
  const sliders = ADJUSTMENTS[original.type].sliders.map(([key, min, max]) => slider(key, min, max, (layer.adjust as unknown as Values)[key]!, 1, value => change({ ...layer.adjust!, [key]: value } as AdjustParams)));
  const widget = original.type === "curves" ? curvesWidget(original, proxyOf(doc.layers.find(l => l.width)?.canvas ?? blank("").canvas).pixels, curve => change({ type: "curves", ...curve })) : [];
  dialog(ADJUSTMENT_NAMES[original.type], [...widget, ...sliders], {
    apply: () => {
      applied = true;
      doc.record("adjustment", before);
    },
    closed: () => !applied && change(original),
  }).classList.add("side");
}

export function gradientFill(x0: number, y0: number, x1: number, y1: number): void {
  const layer = doc.layer;
  const from = rgb(state.fg), to = rgb(state.toTransparent ? state.fg : state.bg);
  const point = (x: number, y: number): [number, number] => [Math.max(-16384, Math.min(32768, Math.round(x - layer.x))), Math.max(-16384, Math.min(32768, Math.round(y - layer.y)))];
  const start = point(x0, y0), end = point(x1, y1);
  if (start[0] === end[0] && start[1] === end[1]) return;
  void applyFilters("gradient", [{ engine: "effect", effect: { kind: "gradient", shape: state.gradient, start, end, dither: true, opacity: Math.round(state.opacity * 255), stops: [{ at: 0, color: [...from, 255] }, { at: 65536, color: [...to, state.toTransparent ? 0 : 255] }] } }], true);
}

export function morphDialog(kind: Morph): void {
  if (!doc.selection || busy) return;
  const radius = numberInput(state.radius, 1, 500);
  dialog(kind, [field("radius", radius)], { apply: () => void (async () => {
    state.radius = Math.max(1, Math.min(500, Number(radius.value) | 0));
    const before = doc.snapshot();
    await task(kind, async run => {
      doc.selection = await run<Mask | null>("morph", [doc.selection, size(), kind, state.radius]);
      doc.record(kind, before);
    });
  })() });
}

type Curve = { channel: "rgb" | "red" | "green" | "blue"; points: [number, number][] };
function curvesWidget(initial: Curve, proxy: Pixels, change: (curve: Curve) => void): Node[] {
  let points = initial.points.map(p => [...p] as [number, number]);
  let channel = initial.channel;
  const emit = () => change({ channel, points: points.map(p => [...p] as [number, number]) });
  const plot = h("canvas", { width: 256, height: 256, tabIndex: 0, id: "curve", "aria-label": t("curveHint"), title: t("curveHint") });
  const paint = plot.getContext("2d")!;
  let selected = 0, dragging = false;
  const histogram = () => {
    const bins = new Uint32Array(256);
    for (let i = 0; i < proxy.length; i += 4) if (proxy[i + 3]) bins[channel === "rgb" ? Math.round(0.2126 * proxy[i]! + 0.7152 * proxy[i + 1]! + 0.0722 * proxy[i + 2]!) : proxy[i + (channel === "red" ? 0 : channel === "green" ? 1 : 2)]!]!++;
    return bins;
  };
  let bins = histogram();
  const show = () => {
    paint.fillStyle = "#fff";
    paint.fillRect(0, 0, 256, 256);
    const peak = [...bins].sort((a, b) => b - a)[2] || 1;
    paint.fillStyle = { rgb: "#999", red: "#e88", green: "#8c8", blue: "#88e" }[channel];
    bins.forEach((count, x) => paint.fillRect(x, 256 - Math.min(256, (count / peak) * 256), 1, 256));
    paint.strokeStyle = "#000";
    paint.beginPath();
    curveTable(points).forEach((v, x) => (x ? paint.lineTo(x, 255 - v) : paint.moveTo(x, 255 - v)));
    paint.stroke();
    points.forEach(([x, y], i) => ((paint.fillStyle = i === selected ? "#1d5fb8" : "#000"), paint.fillRect(x - 4, 255 - y - 4, 8, 8)));
  };
  const clamp = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
  const update = () => (show(), emit());
  const move = (x: number, y: number) => {
    const low = selected > 0 ? points[selected - 1]![0] + 1 : 0, high = selected < points.length - 1 ? points[selected + 1]![0] - 1 : 255;
    points[selected] = [Math.max(low, Math.min(high, clamp(x))), clamp(y)];
    update();
  };
  const add = (x: number, y: number) => {
    if (points.length >= 16 || points.some(p => p[0] === x)) return;
    points = [...points, [x, y] as [number, number]].sort((a, b) => a[0] - b[0]);
    selected = points.findIndex(p => p[0] === x);
    update();
  };
  const remove = () => {
    if (points.length <= 2) return;
    points = points.filter((_, i) => i !== selected);
    selected = Math.max(0, selected - 1);
    update();
  };
  const at = (event: MouseEvent) => {
    const box = plot.getBoundingClientRect();
    return [clamp(((event.clientX - box.left - plot.clientLeft) / plot.clientWidth) * 255), clamp(255 - ((event.clientY - box.top - plot.clientTop) / plot.clientHeight) * 255)] as [number, number];
  };
  plot.onpointerdown = event => {
    const [x, y] = at(event);
    plot.setPointerCapture(event.pointerId);
    const near = points.findIndex(p => Math.hypot(p[0] - x, p[1] - y) < 12);
    dragging = true;
    if (near < 0) add(x, y);
    else ((selected = near), show());
  };
  plot.onpointermove = event => dragging && move(...at(event));
  plot.onpointerup = () => (dragging = false);
  plot.ondblclick = remove;
  plot.onkeydown = event => {
    const step = event.shiftKey ? 10 : 1, [x, y] = points[selected]!;
    const keys: Record<string, () => void> = { ArrowLeft: () => move(x - step, y), ArrowRight: () => move(x + step, y), ArrowUp: () => move(x, y + step), ArrowDown: () => move(x, y - step), PageUp: () => ((selected = (selected + 1) % points.length), show()), PageDown: () => ((selected = (selected + points.length - 1) % points.length), show()), Insert: () => { const next = points[Math.min(points.length - 1, selected + 1)]!; add(Math.round((x + next[0]) / 2), Math.round((y + next[1]) / 2)); }, Delete: remove };
    if (keys[event.key]) (event.preventDefault(), keys[event.key]!());
  };
  const select = choice(channel, [["rgb", t("rgbChannel")], ["red", t("red")], ["green", t("green")], ["blue", t("blue")]]);
  select.onchange = () => ((channel = select.value as typeof channel), (bins = histogram()), update());
  show();
  return [field("channel", select), plot];
}

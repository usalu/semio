/** 🔤️ The geometry of the text and shape tools: where a pointer stands on the canvas, which text layer it hits and what one drag adds. */
import { layerPoint, type PixelLayer } from "../🟦️.ts";

export type ContentTool = "text" | "shape";
export type ShapeKind = "rectangle" | "roundedRectangle" | "ellipse" | "line" | "polygon";
export type CanvasPoint = readonly [number, number];
type Camera = { readonly x: number; readonly y: number; readonly zoom: number };
type Size = { readonly width: number; readonly height: number };
type ContentLayer = { readonly id?: string; readonly content?: { readonly kind?: string } | null; readonly children?: readonly ContentLayer[] };

/** 🧰️ The content tool each active utility id selects. */
export const contentTools: ReadonlyMap<string, ContentTool> = new Map<string, ContentTool>([["addText", "text"], ["addShape", "shape"]]);

/** 🧭️ The canvas point under `screen`, measured from the surface's top left corner under a centred camera. */
export function canvasPoint(screen: CanvasPoint, camera: Camera, size: Size): CanvasPoint {
  return [camera.x + (screen[0] - size.width / 2) / camera.zoom, camera.y + (screen[1] - size.height / 2) / camera.zoom];
}

/** 🖥️ The inverse of {@link canvasPoint}. */
export function screenPoint(point: CanvasPoint, camera: Camera, size: Size): CanvasPoint {
  return [(point[0] - camera.x) * camera.zoom + size.width / 2, (point[1] - camera.y) * camera.zoom + size.height / 2];
}

/** 🗂️ The ids of every layer, at any depth, that holds text. */
export function textLayerIds(documentJson: string): ReadonlySet<string> {
  const found = new Set<string>();
  const visit = (layers: readonly ContentLayer[]) => {
    for (const layer of layers) {
      if (layer.id && layer.content?.kind === "text") found.add(layer.id);
      if (layer.children) visit(layer.children);
    }
  };
  try {
    visit((JSON.parse(documentJson) as { layers?: ContentLayer[] }).layers ?? []);
  } catch {
    return new Set();
  }
  return found;
}

/** 🎯️ The topmost visible, unlocked text layer whose image covers `point`; later layers lie above earlier ones. */
export function textLayerAt(layers: readonly PixelLayer[], textIds: ReadonlySet<string>, point: CanvasPoint): string | null {
  for (let index = layers.length - 1; index >= 0; index--) {
    const layer = layers[index]!;
    if (!layer.visible || layer.locked || !textIds.has(layer.id)) continue;
    const [a, b, c, d] = layer.matrix as [number, number, number, number];
    if (Math.abs(a * d - b * c) < 1e-12) continue;
    const [x, y] = layerPoint(layer, point[0], point[1]);
    if (x >= 0 && y >= 0 && x <= layer.width && y <= layer.height) return layer.id;
  }
  return null;
}

/** 🆔️ The text edit a click at `point` opens: the text layer under it, else a new text there on whole pixels. */
export function textEditId(layers: readonly PixelLayer[], textIds: ReadonlySet<string>, point: CanvasPoint): string {
  const layer = textLayerAt(layers, textIds, point);
  return layer ? `layer:${layer}` : `new:${Math.round(point[0])},${Math.round(point[1])}`;
}

/** 📤️ The one `addShapeLayer` dispatch of a drag from `start` to `end`; equal points make the editor's default shape. */
export function shapeLayerArgs(shape: ShapeKind, start: CanvasPoint, end: CanvasPoint) {
  const grid = (value: number) => Math.round(value * 16) / 16;
  return { shape, x1: grid(start[0]), y1: grid(start[1]), x2: grid(end[0]), y2: grid(end[1]), xs: [] as number[], ys: [] as number[] };
}

/** ⬡️ The corners of the regular polygon that fills a box, first corner on top and clockwise. */
function regularCorners(sides: number, left: number, top: number, width: number, height: number): CanvasPoint[] {
  const unit = Array.from({ length: sides }, (_, index) => (index / sides) * 2 * Math.PI - Math.PI / 2).map(angle => [Math.cos(angle), Math.sin(angle)] as const);
  const us = unit.map(([u]) => u), vs = unit.map(([, v]) => v);
  const [u0, v0, u1, v1] = [Math.min(...us), Math.min(...vs), Math.max(...us), Math.max(...vs)];
  const grid = (value: number) => Math.round(value * 1e6) / 1e6;
  return unit.map(([u, v]) => [grid(left + ((u - u0) / (u1 - u0)) * width), grid(top + ((v - v0) / (v1 - v0)) * height)]);
}

/** 👁️ The outline of the shape a drag from `start` to `end` would add, as an SVG path in the same coordinates. */
export function shapePreviewPath(shape: ShapeKind, start: CanvasPoint, end: CanvasPoint, sides = 3): string {
  if (shape === "line") return `M ${start[0]} ${start[1]} L ${end[0]} ${end[1]}`;
  const left = Math.min(start[0], end[0]), top = Math.min(start[1], end[1]), right = Math.max(start[0], end[0]), bottom = Math.max(start[1], end[1]);
  if (shape === "polygon") return `M ${regularCorners(sides, left, top, right - left, bottom - top).map(corner => corner.join(" ")).join(" L ")} Z`;
  if (shape === "ellipse") {
    const rx = (right - left) / 2, ry = (bottom - top) / 2;
    return `M ${left} ${top + ry} a ${rx} ${ry} 0 1 0 ${rx * 2} 0 a ${rx} ${ry} 0 1 0 ${-rx * 2} 0 Z`;
  }
  const radius = shape === "roundedRectangle" ? Math.min(right - left, bottom - top) / 8 : 0;
  return `M ${left + radius} ${top} H ${right - radius} Q ${right} ${top} ${right} ${top + radius} V ${bottom - radius} Q ${right} ${bottom} ${right - radius} ${bottom} H ${left + radius} Q ${left} ${bottom} ${left} ${bottom - radius} V ${top + radius} Q ${left} ${top} ${left + radius} ${top} Z`;
}

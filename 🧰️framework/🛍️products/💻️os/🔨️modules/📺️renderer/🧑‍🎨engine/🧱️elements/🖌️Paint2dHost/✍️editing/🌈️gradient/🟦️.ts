/** 🌈️ The gradient drag: a pointer or keyboard draft from start to end, its dispatch and its live preview. */
import { stepKeyboardCursor, type PixelCursor, type PixelExtent } from "../⌨️keyboard/🟦️.ts";
import type { PaintTools, Point } from "../🖌️tools/🟦️.ts";

export type GradientDraft = { readonly start: Point; readonly end: Point; readonly stage: "start" | "end" | "drag" };
export type GradientKey = { readonly draft: GradientDraft | null; readonly outcome: "start" | "end" | "commit" | "degenerate"; readonly commit?: GradientDraft };
export type GradientGeometry =
  | { readonly shape: "linear"; readonly x0: number; readonly y0: number; readonly x1: number; readonly y1: number }
  | { readonly shape: "radial"; readonly x: number; readonly y: number; readonly radius: number };

/** 📏️ The end points are whole layer pixels, as the edit stores them; equal points paint nothing. */
export function gradientIsDegenerate(draft: GradientDraft): boolean {
  return Math.round(draft.start[0]) === Math.round(draft.end[0]) && Math.round(draft.start[1]) === Math.round(draft.end[1]);
}

/** 📤️ The one `paintGradient` dispatch of a committed draft, or `null` when it has no extent. */
export function gradientArgs(layerId: string, draft: GradientDraft, tools: PaintTools) {
  return gradientIsDegenerate(draft) ? null : { layerId, shape: tools.gradientShape, startX: Math.round(draft.start[0]), startY: Math.round(draft.start[1]), endX: Math.round(draft.end[0]), endY: Math.round(draft.end[1]), dither: tools.gradientDither };
}

/** ⌨️ Arrows move the start, then after Enter the end (Shift: 10 px); the second Enter commits. Other keys answer `null`. */
export function gradientKey(draft: GradientDraft | null, key: string, shift: boolean, cursor: PixelCursor | null, extent: PixelExtent): GradientKey | null {
  const origin = cursor ?? { x: Math.floor(extent.width / 2), y: Math.floor(extent.height / 2) };
  const current: GradientDraft = draft && draft.stage !== "drag" ? draft : { start: [origin.x, origin.y], end: [origin.x, origin.y], stage: "start" };
  if (key === "Enter") {
    if (!draft) return { draft: current, outcome: "start" };
    if (current.stage === "start") return { draft: { ...current, stage: "end" }, outcome: "end" };
    return gradientIsDegenerate(current) ? { draft: current, outcome: "degenerate" } : { draft: null, outcome: "commit", commit: current };
  }
  const handle = current.stage === "start" ? current.start : current.end;
  const moved = stepKeyboardCursor({ x: handle[0], y: handle[1] }, key, extent, shift ? 10 : 1);
  if (!moved) return null;
  const point: Point = [moved.x, moved.y];
  return current.stage === "start" ? { draft: { start: point, end: point, stage: "start" }, outcome: "start" } : { draft: { ...current, end: point }, outcome: "end" };
}

/** 📐️ The gradient line or circle in layer pixels. */
export function gradientGeometry(shape: PaintTools["gradientShape"], draft: GradientDraft): GradientGeometry {
  const [x0, y0] = [Math.round(draft.start[0]), Math.round(draft.start[1])], [x1, y1] = [Math.round(draft.end[0]), Math.round(draft.end[1])];
  return shape === "radial" ? { shape, x: x0, y: y0, radius: Math.hypot(x1 - x0, y1 - y0) } : { shape, x0, y0, x1, y1 };
}

/** 🎨️ The published stops as canvas stops; grey or colour are already resolved by the editor. */
export function gradientColorStops(tools: PaintTools): readonly (readonly [number, string])[] {
  return tools.gradientStops.map((stop) => [stop.at / 65536, stop.color] as const);
}

/** 🖊️ Fills the layer extent with the draft gradient in a context already in layer pixel coordinates. */
export function paintGradientPreview(context: CanvasRenderingContext2D, tools: PaintTools, draft: GradientDraft, extent: PixelExtent, clip?: CanvasImageSource | null): void {
  const stops = gradientColorStops(tools);
  if (gradientIsDegenerate(draft) || stops.length < 2) return;
  const line = gradientGeometry(tools.gradientShape, draft);
  const fill = line.shape === "radial" ? context.createRadialGradient(line.x, line.y, 0, line.x, line.y, line.radius) : context.createLinearGradient(line.x0, line.y0, line.x1, line.y1);
  for (const [offset, color] of stops) fill.addColorStop(offset, color);
  context.fillStyle = fill;
  context.fillRect(0, 0, extent.width, extent.height);
  if (clip) {
    context.globalCompositeOperation = "destination-in";
    context.drawImage(clip, 0, 0);
    context.globalCompositeOperation = "source-over";
  }
}

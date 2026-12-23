/** 📏️ Canvas2dHost guides: the artboard grid and the top and left rulers, both adaptive so the line count follows the viewport, never the zoom or the document. */
import type { CanvasCamera } from "../📷️camera-math/🟦️.ts";

/** 🔲️ What a window asks of the grid on its meta layer; `above` names the layer the grid is drawn on, under everything after it. */
export type CanvasGridGuideV1 = { readonly spacing: number; readonly above?: string };

export const CANVAS_GRID_MINIMUM_PX = 8;
export const CANVAS_RULER_MINIMUM_PX = 64;
export const CANVAS_RULER_THICKNESS_PX = 20;
export const CANVAS_GRID_MAJOR_EVERY = 5;

/** 🪜️ The smallest `base × {1,2,5} × 10^k` with `k ≥ 0` that is at least `minimumPx` wide on screen; `null` for unusable input. */
export function canvasGuideStepV1(base: number, zoom: number, minimumPx: number): number | null {
  if (!(base > 0 && zoom > 0 && minimumPx > 0 && Number.isFinite(base) && Number.isFinite(zoom))) return null;
  const least = minimumPx / zoom / base;
  if (least <= 1) return base;
  const decade = Math.pow(10, Math.floor(Math.log10(least)));
  const factor = [1, 2, 5, 10].find(step => step * decade >= least * (1 - 1e-12))!;
  return base * factor * decade;
}

/** 📐️ The ruler step: the smallest `{1,2,5} × 10^k` document units at least `minimumPx` wide on screen. */
export function canvasRulerStepV1(zoom: number, minimumPx: number = CANVAS_RULER_MINIMUM_PX): number | null {
  if (!(zoom > 0 && Number.isFinite(zoom))) return null;
  const least = minimumPx / zoom;
  const decade = Math.pow(10, Math.floor(Math.log10(least)));
  return decade * [1, 2, 5, 10].find(step => step * decade >= least * (1 - 1e-12))!;
}

/** 🔢️ The integer multiples of `step` inside `[from, to]`. */
export function canvasGuideIndexesV1(from: number, to: number, step: number): { readonly first: number; readonly last: number } {
  return { first: Math.ceil(from / step - 1e-9), last: Math.floor(to / step + 1e-9) };
}

/** 🏷️ A tick value with just the decimals its step needs. */
export function canvasRulerLabelV1(value: number, step: number): string {
  return value.toFixed(Math.max(0, Math.min(8, -Math.floor(Math.log10(step) + 1e-9))));
}

/** 🔲️ Draws the grid in world coordinates over the visible rectangle; `ctx` carries the camera transform. */
export function drawCanvasGridGuideV1(ctx: CanvasRenderingContext2D, grid: CanvasGridGuideV1, camera: CanvasCamera, width: number, height: number): number {
  const zoom = camera.zoom || 1;
  const step = canvasGuideStepV1(grid.spacing, zoom, CANVAS_GRID_MINIMUM_PX);
  if (step === null || width <= 0 || height <= 0) return 0;
  const left = camera.x - width / (2 * zoom), right = camera.x + width / (2 * zoom);
  const top = camera.y - height / (2 * zoom), bottom = camera.y + height / (2 * zoom);
  const columns = canvasGuideIndexesV1(left, right, step), rows = canvasGuideIndexesV1(top, bottom, step);
  let lines = 0;
  ctx.save();
  ctx.lineWidth = 1 / zoom;
  for (const major of [false, true]) {
    ctx.strokeStyle = major ? "rgba(128, 128, 128, 0.45)" : "rgba(128, 128, 128, 0.22)";
    ctx.beginPath();
    for (let index = columns.first; index <= columns.last; index++) {
      if ((index % CANVAS_GRID_MAJOR_EVERY === 0) !== major) continue;
      ctx.moveTo(index * step, top);
      ctx.lineTo(index * step, bottom);
      lines++;
    }
    for (let index = rows.first; index <= rows.last; index++) {
      if ((index % CANVAS_GRID_MAJOR_EVERY === 0) !== major) continue;
      ctx.moveTo(left, index * step);
      ctx.lineTo(right, index * step);
      lines++;
    }
    ctx.stroke();
  }
  ctx.restore();
  return lines;
}

/** 📏️ The guide axis a press on a ruler strip pulls out: the top ruler makes `horizontal` guides, the left one `vertical` ones; `null` off the strips and in their corner. */
export function canvasRulerAtV1(x: number, y: number, insets: { readonly top: number; readonly left: number }): "horizontal" | "vertical" | null {
  const size = CANVAS_RULER_THICKNESS_PX;
  const top = Math.max(0, insets.top), left = Math.max(0, insets.left);
  const onTop = y >= top && y < top + size, onLeft = x >= left && x < left + size;
  if (onTop && x >= left + size) return "horizontal";
  return onLeft && y >= top + size ? "vertical" : null;
}

/** 📏️ Draws the top and left rulers in screen pixels, below the window chrome `insets`, with a marker across each at the `pointer`; `ctx` carries only the device pixel ratio. */
export function drawCanvasRulersV1(ctx: CanvasRenderingContext2D, camera: CanvasCamera, width: number, height: number, insets: { readonly top: number; readonly left: number }, colors: { readonly fill: string; readonly ink: string }, pointer?: readonly [number, number] | null): void {
  const zoom = camera.zoom || 1;
  const step = canvasRulerStepV1(zoom);
  const size = CANVAS_RULER_THICKNESS_PX;
  const top = Math.max(0, insets.top), left = Math.max(0, insets.left);
  if (step === null || width <= left + size || height <= top + size) return;
  const minor = step / 5;
  ctx.save();
  ctx.fillStyle = colors.fill;
  ctx.fillRect(left, top, width - left, size);
  ctx.fillRect(left, top, size, height - top);
  ctx.strokeStyle = colors.ink;
  ctx.fillStyle = colors.ink;
  ctx.lineWidth = 1;
  ctx.font = "10px ui-monospace, monospace";
  ctx.textBaseline = "top";
  for (const axis of ["x", "y"] as const) {
    const horizontal = axis === "x";
    const centre = horizontal ? width / 2 : height / 2;
    const origin = horizontal ? camera.x : camera.y;
    const from = (horizontal ? left : top) + size;
    const to = horizontal ? width : height;
    const ticks = canvasGuideIndexesV1(origin + (from - centre) / zoom, origin + (to - centre) / zoom, minor);
    ctx.beginPath();
    for (let index = ticks.first; index <= ticks.last; index++) {
      const major = index % 5 === 0;
      const at = Math.round((index * minor - origin) * zoom + centre) + 0.5;
      const length = major ? size : size / 4;
      if (horizontal) {
        ctx.moveTo(at, top + size - length);
        ctx.lineTo(at, top + size);
        if (major) ctx.fillText(canvasRulerLabelV1(index * minor, step), at + 2, top + 2);
      } else {
        ctx.moveTo(left + size - length, at);
        ctx.lineTo(left + size, at);
        if (major) {
          ctx.save();
          ctx.translate(left + 2, at - 2);
          ctx.rotate(-Math.PI / 2);
          ctx.fillText(canvasRulerLabelV1(index * minor, step), 0, 0);
          ctx.restore();
        }
      }
    }
    ctx.stroke();
  }
  if (pointer) {
    const [x, y] = pointer;
    ctx.beginPath();
    ctx.lineWidth = 2;
    ctx.moveTo(x, top);
    ctx.lineTo(x, top + size);
    ctx.moveTo(left, y);
    ctx.lineTo(left + size, y);
    ctx.stroke();
  }
  ctx.fillStyle = colors.fill;
  ctx.fillRect(left, top, size, size);
  ctx.restore();
}

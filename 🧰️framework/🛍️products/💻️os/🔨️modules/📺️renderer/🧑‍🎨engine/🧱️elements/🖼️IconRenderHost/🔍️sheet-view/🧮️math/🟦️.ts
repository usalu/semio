/** 📄️ The math of the drawing preview: a sheet measured in shot pixels, seen through a viewport measured in CSS pixels, over the
 * canvas camera of {@link anchoredView}. A view is kept relative to the sheet, so it survives a redrawn or rescaled sheet. */
import { anchoredView, fitView, panView, screenBounds, type RotatedCamera, type ViewPoint, type ViewRect } from "../../../../../../../../../🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🟦️.ts";

export type Sheet = Readonly<{ width: number; height: number; resolution?: number }>;
/** 👁️ The sheet fraction in the middle of the viewport and the sheet's width on screen; `null` fits the sheet. */
export type SheetView = Readonly<{ u: number; v: number; span: number }> | null;
export type SheetCommand = Readonly<{ zoom: number }> | Readonly<{ pan: ViewPoint }> | "fit" | "actual";

export const SHEET_PADDING = 16;
export const SHEET_ZOOM_STEP = 1.25;
export const SHEET_PAN_STRIDE = 48;

/** 📏️ CSS pixels per shot pixel at which the sheet appears at its printed size. */
export const actualZoom = (sheet: Sheet): number => 96 / (sheet.resolution ?? 96);

export function sheetCamera(view: SheetView, sheet: Sheet, viewport: ViewPoint): RotatedCamera {
  if (view) return { x: view.u * sheet.width, y: view.v * sheet.height, zoom: view.span / sheet.width, degrees: 0 };
  return fitView({ x: 0, y: 0, width: sheet.width, height: sheet.height }, viewport, SHEET_PADDING, 0, [0, Infinity]);
}

/** 📦️ Where the sheet lies in the viewport. */
export const sheetPlacement = (view: SheetView, sheet: Sheet, viewport: ViewPoint): ViewRect => screenBounds(sheetCamera(view, sheet, viewport), viewport, { x: 0, y: 0, width: sheet.width, height: sheet.height });

export const sheetPercent = (view: SheetView, sheet: Sheet, viewport: ViewPoint): number => Math.round((sheetCamera(view, sheet, viewport).zoom / actualZoom(sheet)) * 100);

/** 🎮️ The view after one command; zooming holds the sheet point under `anchor`, and the sheet never leaves the middle of the viewport. */
export function sheetCommand(view: SheetView, sheet: Sheet, viewport: ViewPoint, command: SheetCommand, anchor: ViewPoint = [viewport[0] / 2, viewport[1] / 2]): SheetView {
  if (command === "fit") return null;
  const camera = sheetCamera(view, sheet, viewport);
  const actual = actualZoom(sheet), fitted = sheetCamera(null, sheet, viewport).zoom;
  const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));
  const next = command !== "actual" && "pan" in command
    ? panView(camera, viewport, command.pan)
    : anchoredView(camera, viewport, anchor, command === "actual" ? actual : clamp(camera.zoom * command.zoom, Math.min(fitted, actual) / 4, Math.max(fitted, actual) * 32), 0);
  return { u: clamp(next.x / sheet.width, 0, 1), v: clamp(next.y / sheet.height, 0, 1), span: next.zoom * sheet.width };
}

/** ⌨️ The command of a key while the preview has focus. */
export function sheetKeyCommand(key: string): SheetCommand | null {
  if (key === "+" || key === "=") return { zoom: SHEET_ZOOM_STEP };
  if (key === "-" || key === "_") return { zoom: 1 / SHEET_ZOOM_STEP };
  if (key === "0") return "fit";
  if (key === "1") return "actual";
  if (key === "ArrowLeft") return { pan: [SHEET_PAN_STRIDE, 0] };
  if (key === "ArrowRight") return { pan: [-SHEET_PAN_STRIDE, 0] };
  if (key === "ArrowUp") return { pan: [0, SHEET_PAN_STRIDE] };
  if (key === "ArrowDown") return { pan: [0, -SHEET_PAN_STRIDE] };
  return null;
}

/** 🔬️ Whether a bounded raster preview now covers fewer pixels than the screen shows and the shot holds. */
export const rasterTooCoarse = (raster: number, shot: number, span: number, density: number): boolean => raster > 0 && raster < shot && span * density > raster * 1.01;

/** 🏁️ Whether the exported drawing paints its whole sheet in a definite opaque color. */
export function opaqueSheetColor(background: string | undefined, painted: boolean): string | null {
  const color = background?.trim();
  if (!painted || !color || /^(?:transparent|none|currentcolor|initial|inherit|unset|revert|revert-layer)$/i.test(color)) return null;
  if (color.startsWith("#")) {
    return /^#(?:[0-9a-f]{3}(?:f)?|[0-9a-f]{6}(?:ff)?)$/i.test(color) ? color : null;
  }
  if (/^[a-z]+$/i.test(color)) return color;
  const functional = /^(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\((.*)\)$/is.exec(color);
  if (!functional) return null;
  const body = functional[2]!.replace(/\/\*.*?\*\//gs, " ");
  let depth = 0;
  let commas = 0;
  let alpha: string | undefined;
  for (let index = 0; index < body.length; index += 1) {
    const token = body[index];
    if (token === "(") depth += 1;
    else if (token === ")") depth -= 1;
    else if (depth === 0 && token === ",") {
      commas += 1;
      if (commas !== 3) continue;
      alpha = body.slice(index + 1).trim();
      break;
    } else if (depth === 0 && token === "/") {
      alpha = body.slice(index + 1).trim();
      break;
    }
  }
  if (alpha === undefined) return /^\s*from\s/i.test(body) ? null : color;
  const scalar = /^([+-]?(?:\d+(?:\.\d+)?|\.\d+)(?:e[+-]?\d+)?)(%)?$/i.exec(alpha);
  return scalar && Number(scalar[1]) >= (scalar[2] ? 100 : 1) ? color : null;
}

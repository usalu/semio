/** 🔭️ Camera zoom steps and artboard fitting shared by Drawing surfaces. */
export const DRAWING_ZOOM_MINIMUM = 0.05;
export const DRAWING_ZOOM_MAXIMUM = 32;
export const DRAWING_ZOOM_STEP = 1.25;
export const DRAWING_ARTBOARD_MAXIMUM = 1_000_000;

/** 🔍️ The zoom after `zoomIn`, `zoomOut` or `zoomActual`; the camera centre stays, so the view centre is the anchor. */
export function drawingZoom(zoom: number, operation: string): number | null {
  const next = operation === "zoomIn" ? zoom * DRAWING_ZOOM_STEP : operation === "zoomOut" ? zoom / DRAWING_ZOOM_STEP : operation === "zoomActual" ? 1 : null;
  return next === null ? null : Math.max(DRAWING_ZOOM_MINIMUM, Math.min(DRAWING_ZOOM_MAXIMUM, next));
}

/** 📐️ The move that brings the artwork boxes to the artboard origin and the artboard size around them; `null` without any finite box or past the authorable size. */
export function drawingArtboardFit(boxes: readonly (readonly [number, number, number, number])[]): { offset: [number, number]; size: [number, number] } | null {
  const finite = boxes.filter(box => box.every(Number.isFinite));
  if (finite.length === 0) return null;
  const x0 = Math.min(...finite.map(box => box[0])), y0 = Math.min(...finite.map(box => box[1]));
  const size: [number, number] = [Math.max(1, Math.max(...finite.map(box => box[2])) - x0), Math.max(1, Math.max(...finite.map(box => box[3])) - y0)];
  return size.every(edge => edge <= DRAWING_ARTBOARD_MAXIMUM) ? { offset: [0 - x0, 0 - y0], size } : null;
}

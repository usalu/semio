/** 🔍️ The zoom tool, the TypeScript twin of `🦀️.rs`: click zooms in at the point, Alt-click zooms out, a dragged
 * rectangle is zoomed to, and the same by keyboard. */
export type ZoomCamera = Readonly<{ x: number; y: number; zoom: number }>;
export type ZoomViewport = Readonly<{ width: number; height: number }>;
export type ZoomPoint = readonly [number, number];
export type ZoomRect = readonly [number, number, number, number];
export type ZoomLocale = "en" | "de";
export type ZoomDrag = Readonly<{ from: ZoomPoint; to: ZoomPoint; out: boolean; dragged: boolean }>;
export type ZoomKey = Readonly<{ kind: "ignored"; rect: ZoomRect | null }> | Readonly<{ kind: "consumed"; rect: ZoomRect | null; announcement: string }> | Readonly<{ kind: "camera"; rect: null; camera: ZoomCamera; announcement: string }>;

export const ZOOM_STEP = 2;
export const ZOOM_MIN = 0.05;
export const ZOOM_MAX = 32;
/** 📏️ The screen distance from the press at which a click becomes a rectangle. */
export const DRAG_THRESHOLD = 4;
/** ⌨️ The screen distance one arrow moves or resizes the keyboard rectangle. */
export const KEY_STRIDE = 20;
const MIN_SIDE = 8;
const ARROWS: Readonly<Record<string, ZoomPoint>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

const clamp = (zoom: number): number => Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, zoom));

export const worldAt = (camera: ZoomCamera, viewport: ZoomViewport, [sx, sy]: ZoomPoint): ZoomPoint => [(sx - viewport.width / 2) / camera.zoom + camera.x, (sy - viewport.height / 2) / camera.zoom + camera.y];

/** 📌️ Multiplies the zoom by `factor` and keeps the world point under `screen` in place. */
export function zoomAt(camera: ZoomCamera, viewport: ZoomViewport, screen: ZoomPoint, factor: number): ZoomCamera {
  const world = worldAt(camera, viewport, screen), zoom = clamp(camera.zoom * factor);
  return { x: world[0] - (screen[0] - viewport.width / 2) / zoom, y: world[1] - (screen[1] - viewport.height / 2) / zoom, zoom };
}

/** ▭ The camera that shows a screen rectangle as large as the view allows, centred on it. */
export function zoomToRect(camera: ZoomCamera, viewport: ZoomViewport, [x, y, width, height]: ZoomRect): ZoomCamera {
  const scale = Math.min(viewport.width / width, viewport.height / height);
  if (!Number.isFinite(scale) || scale <= 0) return camera;
  const center = worldAt(camera, viewport, [x + width / 2, y + height / 2]);
  return { x: center[0], y: center[1], zoom: clamp(camera.zoom * scale) };
}

export const rectBetween = (a: ZoomPoint, b: ZoomPoint): ZoomRect => [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])];

export const pressZoom = (screen: ZoomPoint, alt: boolean): ZoomDrag => ({ from: screen, to: screen, out: alt, dragged: false });
export const dragZoom = (drag: ZoomDrag, to: ZoomPoint): ZoomDrag => ({ ...drag, to, dragged: drag.dragged || Math.hypot(to[0] - drag.from[0], to[1] - drag.from[1]) >= DRAG_THRESHOLD });
export const zoomMarquee = (drag: ZoomDrag): ZoomRect | null => (drag.dragged && !drag.out ? rectBetween(drag.from, drag.to) : null);

/** 🖱️ The camera of a finished pointer gesture. */
export function releaseZoom(started: ZoomDrag, camera: ZoomCamera, viewport: ZoomViewport, screen: ZoomPoint): ZoomCamera {
  const drag = dragZoom(started, screen);
  if (drag.out) return zoomAt(camera, viewport, drag.from, 1 / ZOOM_STEP);
  return drag.dragged ? zoomToRect(camera, viewport, rectBetween(drag.from, drag.to)) : zoomAt(camera, viewport, drag.from, ZOOM_STEP);
}

const cameraText = (locale: ZoomLocale, camera: ZoomCamera): string => `${locale === "de" ? "Vergrößerung" : "Zoom"} ${Math.round(camera.zoom * 100)} %`;
function rectText(locale: ZoomLocale, rect: ZoomRect): string {
  const [x, y, width, height] = rect.map(Math.round);
  return locale === "de" ? `Zoombereich ${x}, ${y}, Breite ${width}, Höhe ${height}` : `Zoom area ${x}, ${y}, width ${width}, height ${height}`;
}

/** ⌨️ Enter zooms in at the view centre or to the keyboard rectangle, Alt+Enter zooms out, Shift+arrows open and resize
 * the rectangle, arrows move it and Escape drops it. Everything else stays with the camera keys. */
export function zoomKey(rect: ZoomRect | null, camera: ZoomCamera, viewport: ZoomViewport, key: string, modifiers: Readonly<{ shift: boolean; alt: boolean }>, locale: ZoomLocale): ZoomKey {
  const center: ZoomPoint = [viewport.width / 2, viewport.height / 2];
  if (key === "Enter") {
    const next = rect && !modifiers.alt ? zoomToRect(camera, viewport, rect) : zoomAt(camera, viewport, center, modifiers.alt ? 1 / ZOOM_STEP : ZOOM_STEP);
    return { kind: "camera", rect: null, camera: next, announcement: cameraText(locale, next) };
  }
  if (key === "Escape" && rect) return { kind: "consumed", rect: null, announcement: locale === "de" ? "Zoombereich verworfen" : "Zoom area dropped" };
  const step = ARROWS[key];
  if (!step || modifiers.alt || !(modifiers.shift || rect)) return { kind: "ignored", rect };
  let [x, y, width, height] = rect ?? [viewport.width / 4, viewport.height / 4, viewport.width / 2, viewport.height / 2];
  if (modifiers.shift) {
    const next = [Math.min(viewport.width, Math.max(MIN_SIDE, width + step[0] * KEY_STRIDE)), Math.min(viewport.height, Math.max(MIN_SIDE, height + step[1] * KEY_STRIDE))] as const;
    x += (width - next[0]) / 2;
    y += (height - next[1]) / 2;
    [width, height] = next;
  } else {
    x += step[0] * KEY_STRIDE;
    y += step[1] * KEY_STRIDE;
  }
  const result: ZoomRect = [Math.max(0, Math.min(x, viewport.width - width)), Math.max(0, Math.min(y, viewport.height - height)), width, height];
  return { kind: "consumed", rect: result, announcement: rectText(locale, result) };
}

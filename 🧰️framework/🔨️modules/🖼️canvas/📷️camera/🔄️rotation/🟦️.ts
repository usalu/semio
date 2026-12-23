/** 🔄️ A rotated canvas view, the TypeScript twin of `🦀️.rs`: `screen = R(degrees) · (document − camera) · zoom + viewport / 2`
 * in logical screen pixels, y down, positive degrees clockwise. The determinant is `zoom²`: the view never mirrors. */
export type RotatedCamera = { x: number; y: number; zoom: number; degrees: number };
export type ViewRect = { x: number; y: number; width: number; height: number };
export type ViewPoint = readonly [number, number];

/** 🔁️ `degrees` as the same turn in `0..360`. */
export function normalizeDegrees(degrees: number): number {
  const turned = ((degrees % 360) + 360) % 360;
  return turned < 360 ? turned + 0 : 0;
}

/** 🧭️ Cosine and sine of the turn, exact at every quarter. */
export function viewBasis(degrees: number): [number, number] {
  const turned = normalizeDegrees(degrees);
  if (turned % 90 === 0) return ([[1, 0], [0, 1], [-1, 0], [0, -1]] as [number, number][])[turned / 90]!;
  const radians = (turned * Math.PI) / 180;
  return [Math.cos(radians), Math.sin(radians)];
}

/** 🧮️ `[a, b, c, d, e, f]` of the document-to-screen transform, in the order of a canvas `setTransform`. */
export function contentAffine(camera: RotatedCamera, viewport: ViewPoint): [number, number, number, number, number, number] {
  const [cosine, sine] = viewBasis(camera.degrees), a = cosine * camera.zoom, b = sine * camera.zoom;
  return [a, b, 0 - b, a, viewport[0] / 2 - a * camera.x + b * camera.y, viewport[1] / 2 - b * camera.x - a * camera.y];
}

/** 🖥️ Where a document point is drawn. */
export function documentToScreen(camera: RotatedCamera, viewport: ViewPoint, point: ViewPoint): [number, number] {
  const [cosine, sine] = viewBasis(camera.degrees), x = point[0] - camera.x, y = point[1] - camera.y;
  return [(cosine * x - sine * y) * camera.zoom + viewport[0] / 2, (sine * x + cosine * y) * camera.zoom + viewport[1] / 2];
}

/** 📄️ The document point under a screen point. */
export function screenToDocument(camera: RotatedCamera, viewport: ViewPoint, point: ViewPoint): [number, number] {
  const [cosine, sine] = viewBasis(camera.degrees), x = (point[0] - viewport[0] / 2) / camera.zoom, y = (point[1] - viewport[1] / 2) / camera.zoom;
  return [cosine * x + sine * y + camera.x, cosine * y - sine * x + camera.y];
}

function around(rect: ViewRect, map: (corner: ViewPoint) => [number, number]): ViewRect {
  const corners = ([[rect.x, rect.y], [rect.x + rect.width, rect.y], [rect.x, rect.y + rect.height], [rect.x + rect.width, rect.y + rect.height]] as ViewPoint[]).map(map);
  const xs = corners.map(corner => corner[0]), ys = corners.map(corner => corner[1]), x = Math.min(...xs), y = Math.min(...ys);
  return { x, y, width: Math.max(...xs) - x, height: Math.max(...ys) - y };
}

/** 🔭️ The smallest document rectangle holding everything the viewport shows. */
export function visibleBounds(camera: RotatedCamera, viewport: ViewPoint): ViewRect {
  return around({ x: 0, y: 0, width: viewport[0], height: viewport[1] }, corner => screenToDocument(camera, viewport, corner));
}

/** 📦️ The smallest screen rectangle holding a document rectangle. */
export function screenBounds(camera: RotatedCamera, viewport: ViewPoint, rect: ViewRect): ViewRect {
  return around(rect, corner => documentToScreen(camera, viewport, corner));
}

/** 🎯️ Whether the screen point lies on the document rectangle, its left and top edges included. */
export function hitsRect(camera: RotatedCamera, viewport: ViewPoint, screen: ViewPoint, rect: ViewRect): boolean {
  const [x, y] = screenToDocument(camera, viewport, screen);
  return x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height;
}

/** 📍️ Whether the screen point lies within `radius` screen pixels of a document point. */
export function hitsPoint(camera: RotatedCamera, viewport: ViewPoint, screen: ViewPoint, point: ViewPoint, radius: number): boolean {
  const [x, y] = documentToScreen(camera, viewport, point);
  return Math.hypot(screen[0] - x, screen[1] - y) <= radius;
}

/** ✋️ The camera after the content is dragged by `delta` screen pixels. */
export function panView(camera: RotatedCamera, viewport: ViewPoint, delta: ViewPoint): RotatedCamera {
  const [x, y] = screenToDocument(camera, viewport, [viewport[0] / 2 - delta[0], viewport[1] / 2 - delta[1]]);
  return { ...camera, x, y };
}

/** ⚓️ `camera` at another zoom and turn, with the document point under `anchor` staying there. */
export function anchoredView(camera: RotatedCamera, viewport: ViewPoint, anchor: ViewPoint, zoom: number, degrees: number): RotatedCamera {
  const held = screenToDocument(camera, viewport, anchor), next = { x: 0, y: 0, zoom, degrees: normalizeDegrees(degrees) };
  const offset = screenToDocument(next, viewport, anchor);
  return { ...next, x: held[0] - offset[0], y: held[1] - offset[1] };
}

/** 🔍️ The camera that shows all of `content` turned by `degrees`, `padding` screen pixels from every edge. */
export function fitView(content: ViewRect, viewport: ViewPoint, padding: number, degrees: number, limits: ViewPoint): RotatedCamera {
  const [cosine, sine] = viewBasis(degrees);
  const width = Math.abs(cosine) * content.width + Math.abs(sine) * content.height, height = Math.abs(sine) * content.width + Math.abs(cosine) * content.height;
  const scale = (side: number, extent: number) => (extent > 0 ? Math.max(1, side - padding * 2) / extent : Infinity);
  const zoom = Math.min(scale(viewport[0], width), scale(viewport[1], height));
  return { x: content.x + content.width / 2, y: content.y + content.height / 2, zoom: Math.max(limits[0], Math.min(limits[1], Number.isFinite(zoom) ? zoom : 1)), degrees: normalizeDegrees(degrees) };
}

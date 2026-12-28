import { documentToScreen, screenToDocument, visibleBounds, type RotatedCamera, type ViewPoint } from "../🔄️rotation/🟦️.ts";

export type ContentBox = readonly [number, number, number, number];
type Layout = Readonly<{ scale: number; left: number; top: number }>;
export type NavigatorDrag = Readonly<{ anchor: ViewPoint; start: ViewPoint; scale: number }>;

/** 🗺️ Fit the drawing and the visible document in a single map. */
export function navigatorLayout(content: ContentBox | null, camera: RotatedCamera, viewport: ViewPoint, map: ViewPoint, padding: number): Layout {
  const view = visibleBounds(camera, viewport);
  const x = Math.min(view.x, content?.[0] ?? view.x);
  const y = Math.min(view.y, content?.[1] ?? view.y);
  const width = Math.max(view.x + view.width, content?.[2] ?? view.x) - x;
  const height = Math.max(view.y + view.height, content?.[3] ?? view.y) - y;
  const scale = Math.min((map[0] - 2 * padding) / width, (map[1] - 2 * padding) / height);
  return { scale, left: (map[0] - width * scale) / 2 - x * scale, top: (map[1] - height * scale) / 2 - y * scale };
}

export function navigatorToMap(layout: Layout, [x, y]: ViewPoint): ViewPoint {
  return [layout.left + x * layout.scale, layout.top + y * layout.scale];
}

export function navigatorView(layout: Layout, camera: RotatedCamera, size: ViewPoint): ViewPoint[] {
  const corners: ViewPoint[] = [[0, 0], [size[0], 0], size, [0, size[1]]];
  return corners.map(point => navigatorToMap(layout, screenToDocument(camera, size, point)));
}

/** 📍️ Press inside the view to grab it, or outside to centre it on the pressed point. */
export function navigatorPress(layout: Layout, view: RotatedCamera, size: ViewPoint, start: ViewPoint) {
  const world: ViewPoint = [(start[0] - layout.left) / layout.scale, (start[1] - layout.top) / layout.scale];
  const [x, y] = documentToScreen(view, size, world);
  const anchor: ViewPoint = x >= 0 && x <= size[0] && y >= 0 && y <= size[1] ? [view.x, view.y] : world;
  return { drag: { start, anchor, scale: layout.scale }, camera: { ...view, x: anchor[0], y: anchor[1] } };
}

export function navigatorDrag({ start, anchor, scale }: NavigatorDrag, view: RotatedCamera, point: ViewPoint): RotatedCamera {
  return { ...view, x: anchor[0] + (point[0] - start[0]) / scale, y: anchor[1] + (point[1] - start[1]) / scale };
}

/** ⌨️ Arrows pan a tenth of the visible extent, Shift pans half. */
export function navigatorKey(content: ContentBox | null, view: RotatedCamera, size: ViewPoint, key: string, shift: boolean): RotatedCamera | null {
  if (key === "Home") return content && { ...view, x: (content[0] + content[2]) / 2, y: (content[1] + content[3]) / 2 };
  const dx = Number(key === "ArrowRight") - Number(key === "ArrowLeft");
  const dy = Number(key === "ArrowDown") - Number(key === "ArrowUp");
  if (!dx && !dy) return null;
  const step = shift ? 0.5 : 0.1;
  const [x, y] = screenToDocument(view, size, [size[0] * (0.5 + dx * step), size[1] * (0.5 + dy * step)]);
  return { ...view, x, y };
}

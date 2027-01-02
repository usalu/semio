/** 🖱️ Canvas2dHost cursors: the world discs a window's meta layer asks a pointer cursor over, such as resize handles. */
import { canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { screenToWorldLogical, type CanvasCamera } from "../📷️camera-math/🟦️.ts";
export type CanvasCursorZoneV1 = { readonly x: number; readonly y: number; readonly radius: number; readonly cursor: string };

/** 📥️ The cursor zones of the meta layer in a `layersJson` picture, none when it asks for none. */
export function canvasCursorZonesV1(layersJson: string | undefined): readonly CanvasCursorZoneV1[] {
  return canvasMetaValueV1<readonly CanvasCursorZoneV1[]>(layersJson, "cursors") ?? [];
}

/** 🎯️ The CSS cursor at a world point: the nearest zone that holds it, else the host's own. */
export function canvasCursorAtV1(zones: readonly CanvasCursorZoneV1[], x: number, y: number): string {
  let cursor = "";
  let nearest = Number.POSITIVE_INFINITY;
  for (const zone of zones) {
    const distance = Math.hypot(zone.x - x, zone.y - y);
    if (distance <= zone.radius && distance < nearest) {
      nearest = distance;
      cursor = zone.cursor;
    }
  }
  return cursor;
}

/** 📍️ Keeps the cursor synchronized with the last pointer position, current scene and live camera. */
export function createCanvasCursorTrackerV1(element: () => HTMLElement | null, camera: () => CanvasCamera, zones: () => readonly CanvasCursorZoneV1[]) {
  let point: readonly [number, number] | null = null;
  const refresh = () => {
    const host = element();
    if (!host) return;
    const active = point ? zones() : [];
    let cursor = "";
    if (point && active.length > 0) {
      const rect = host.getBoundingClientRect(), x = point[0] - rect.left, y = point[1] - rect.top;
      if (rect.width > 0 && rect.height > 0 && x >= 0 && y >= 0 && x <= rect.width && y <= rect.height) {
        const world = screenToWorldLogical(x, y, camera(), rect.width, rect.height);
        cursor = canvasCursorAtV1(active, world.x, world.y);
      }
    }
    if (host.style.cursor !== cursor) host.style.cursor = cursor;
  };
  return { move(x: number, y: number) { point = [x, y]; refresh(); }, leave() { point = null; refresh(); }, refresh };
}

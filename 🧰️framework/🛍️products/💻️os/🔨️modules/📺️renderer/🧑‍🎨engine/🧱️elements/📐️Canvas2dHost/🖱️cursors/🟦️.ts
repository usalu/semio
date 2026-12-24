/** 🖱️ Canvas2dHost cursors: the world discs a window's meta layer asks a pointer cursor over, such as resize handles. */
export type CanvasCursorZoneV1 = { readonly x: number; readonly y: number; readonly radius: number; readonly cursor: string };

/** 📥️ The cursor zones of the meta layer in a `layersJson` picture, none when it asks for none. */
export function canvasCursorZonesV1(layersJson: string | undefined): readonly CanvasCursorZoneV1[] {
  if (!layersJson || !layersJson.includes('"cursors"')) return [];
  try {
    const layers = JSON.parse(layersJson) as { readonly role?: string; readonly cursors?: readonly CanvasCursorZoneV1[] }[];
    return layers.find(layer => layer.role === "meta")?.cursors ?? [];
  } catch {
    return [];
  }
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

/** 👣️ The TypeScript twin of the layer nudge: a whole-step move of one editable pixel layer or group. */
export type Placement = { x: number; y: number; a: number; b: number; c: number; d: number };
export type NudgedLayer = { id: string; kind: string; locked: boolean; transform: Placement; children?: NudgedLayer[] };
export type Nudge = { dx: number; dy: number };

const holdsLocked = (layer: NudgedLayer): boolean => layer.locked || (layer.children ?? []).some(holdsLocked);

/** 🎯️ The placement change of `layer`; `null` when nothing moves, an error code when it may not move. */
export function moveLayer(payload: Nudge, layer: NudgedLayer): { layerId: string; expected: Placement; transform: Placement } | null | "raster.transform.invalid" | "raster-layer-locked" {
  const { dx, dy } = payload;
  if (!Number.isFinite(dx) || !Number.isFinite(dy) || Math.abs(dx) > 1e6 || Math.abs(dy) > 1e6) return "raster.transform.invalid";
  if (layer.kind !== "pixel" && layer.kind !== "group") return "raster.transform.invalid";
  if (holdsLocked(layer)) return "raster-layer-locked";
  const expected = layer.transform;
  const transform = { ...expected, x: expected.x + dx, y: expected.y + dy };
  return transform.x === expected.x && transform.y === expected.y ? null : { layerId: layer.id, expected, transform };
}

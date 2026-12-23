/** 🧲️ TiledMapHost snapping: the existing overlay vertex a placed or dragged vertex takes over. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";
import type { MapScreenPoint } from "../🔭️map-view/🟦️.ts";

export const MAP_SNAP_RADIUS_PX = 10;
export type MapSnapCandidate = { readonly at: MapLonLat; readonly screen: MapScreenPoint };

/** 🎯️ The candidate nearest to `point` within the snap radius, the first listed of equally near ones. */
export function snapVertex(point: MapScreenPoint, candidates: readonly MapSnapCandidate[], radius = MAP_SNAP_RADIUS_PX): MapSnapCandidate | null {
  let best: MapSnapCandidate | null = null;
  let distance = Infinity;
  for (const candidate of candidates) {
    const next = Math.hypot(candidate.screen.x - point.x, candidate.screen.y - point.y);
    if (next <= radius && next < distance) {
      best = candidate;
      distance = next;
    }
  }
  return best;
}

/** 🚚️ TiledMapHost feature move: which selected feature a drag may move, and the `moveFeature` arguments of its drop. */
import type { MapHoveredFeature, MapLayerIds, MapLonLat, parseMapOverlayIndex } from "../📐️map-parsing/🟦️.ts";

/** 🧺️ The overlay layers `moveFeature` accepts as its `collection`. */
const MOVABLE_COLLECTIONS: ReadonlySet<string> = new Set(["positions", "routes", "regions"]);

export type MapMoveTarget = { readonly collection: string; readonly featureId: string; readonly kind: string; readonly anchor: MapLonLat };

/** 🎯️ The move target under the pointer: only an already selected feature of a movable layer with a known anchor. */
export function resolveMapMoveTarget(hit: MapHoveredFeature, selection: MapLayerIds, index: ReturnType<typeof parseMapOverlayIndex>): MapMoveTarget | null {
  const layer = index.layers.find((row) => row.granularity === hit.kind && MOVABLE_COLLECTIONS.has(row.id) && selection[row.id]?.includes(hit.id));
  const anchor = index.meta.get(hit.kind)?.get(hit.id)?.anchor;
  return layer && anchor ? { collection: layer.id, featureId: hit.id, kind: hit.kind, anchor } : null;
}

/** 📦️ The feature's anchor shifted by the pointer's geographic travel, as `moveFeature` arguments. */
export function mapMoveArgs(target: MapMoveTarget, from: MapLonLat, to: MapLonLat) {
  return { collection: target.collection, featureId: target.featureId, lon: target.anchor[0] + to[0] - from[0], lat: target.anchor[1] + to[1] - from[1] };
}

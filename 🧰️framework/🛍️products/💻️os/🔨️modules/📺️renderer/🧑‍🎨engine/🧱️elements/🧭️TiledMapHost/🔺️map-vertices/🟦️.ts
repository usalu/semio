/** 🔺️ TiledMapHost vertex editing: the editable features of a selection, their vertex and midpoint handles and the `editVertex` arguments. */
import type { MapLayerIds, MapLonLat, MapOverlayShape } from "../📐️map-parsing/🟦️.ts";

/** 🧺️ The overlay layers `editVertex` accepts as its `collection`; a region ring is closed. */
const EDITABLE_COLLECTIONS = new Map([["routes", false], ["regions", true]]);

export type MapVertexHandle = { readonly kind: "vertex" | "midpoint"; readonly index: number };
export type MapVertexOperation = "move" | "insert" | "delete";

/** 🎯️ The selected routes and regions. */
export function editableMapShapes(shapes: readonly MapOverlayShape[], selection: MapLayerIds): MapOverlayShape[] {
  const selected = new Map([...EDITABLE_COLLECTIONS.keys()].map((layerId) => [layerId, new Set(selection[layerId])]));
  return shapes.filter((shape) => selected.get(shape.layerId)?.has(shape.id));
}

export const isClosedMapShape = (shape: MapOverlayShape): boolean => EDITABLE_COLLECTIONS.get(shape.layerId) === true;

/** 🔘️ One handle per vertex and one per segment; a midpoint's `index` is where its vertex is inserted. */
export function mapVertexHandles(shape: MapOverlayShape): MapVertexHandle[] {
  const count = shape.coordinates.length;
  const segments = isClosedMapShape(shape) ? count : count - 1;
  return [...shape.coordinates.map((_, index) => ({ kind: "vertex" as const, index })), ...Array.from({ length: Math.max(0, segments) }, (_, index) => ({ kind: "midpoint" as const, index: index + 1 }))];
}

/** ✂️ The two vertices around a midpoint handle. */
export function mapSegmentEnds(shape: MapOverlayShape, index: number): readonly [MapLonLat, MapLonLat] {
  return [shape.coordinates[index - 1], shape.coordinates[index % shape.coordinates.length]];
}

/** 👀️ The coordinates with the handle's vertex placed at `at`. */
export function placeMapVertex(coordinates: readonly MapLonLat[], handle: MapVertexHandle, at: MapLonLat): MapLonLat[] {
  return [...coordinates.slice(0, handle.index), at, ...coordinates.slice(handle.kind === "vertex" ? handle.index + 1 : handle.index)];
}

/** ✂️ Whether a route can be split at its vertex `index`: any vertex between the two ends. */
export const canSplitMapShape = (shape: MapOverlayShape, index: number): boolean => shape.layerId === "routes" && index > 0 && index < shape.coordinates.length - 1;

/** 📦️ The `editVertex` arguments of one operation. */
export function mapVertexArgs(shape: MapOverlayShape, operation: MapVertexOperation, index: number, at: MapLonLat) {
  return { collection: shape.layerId, featureId: shape.id, operation, index, lon: at[0], lat: at[1] };
}

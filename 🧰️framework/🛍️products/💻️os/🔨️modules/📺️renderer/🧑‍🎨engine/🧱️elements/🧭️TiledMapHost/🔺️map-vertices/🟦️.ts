/** 🔺️ TiledMapHost vertex editing: the editable features of a selection, their vertex and midpoint handles and the `editVertex` arguments. */
import type { MapLayerIds, MapLonLat, MapOverlayShape } from "../📐️map-parsing/🟦️.ts";

/** 🧺️ The overlay layers `editVertex` accepts as its `collection`; a region ring is closed. */
const EDITABLE_COLLECTIONS = new Map([["routes", false], ["regions", true]]);

/** 🔘️ A handle of one ring: `0` is the route or outer ring, `n` the region's `n`th hole. */
export type MapVertexHandle = { readonly kind: "vertex" | "midpoint"; readonly ring: number; readonly index: number };
export type MapVertexOperation = "move" | "insert" | "delete";

/** 🎯️ The selected routes and regions. */
export function editableMapShapes(shapes: readonly MapOverlayShape[], selection: MapLayerIds): MapOverlayShape[] {
  const selected = new Map([...EDITABLE_COLLECTIONS.keys()].map((layerId) => [layerId, new Set(selection[layerId])]));
  return shapes.filter((shape) => selected.get(shape.layerId)?.has(shape.id));
}

export const isClosedMapShape = (shape: MapOverlayShape): boolean => EDITABLE_COLLECTIONS.get(shape.layerId) === true;

/** 💍️ The vertices of one ring of a shape. */
export const mapRing = (shape: MapOverlayShape, ring: number): readonly MapLonLat[] => (ring === 0 ? shape.coordinates : (shape.holes?.[ring - 1] ?? []));

/** 🔘️ Ring by ring, one handle per vertex and one per segment; a midpoint's `index` is where its vertex is inserted. */
export function mapVertexHandles(shape: MapOverlayShape): MapVertexHandle[] {
  return [shape.coordinates, ...(shape.holes ?? [])].flatMap(({ length }, ring) => {
    const segments = isClosedMapShape(shape) ? length : length - 1;
    return [...Array.from({ length }, (_, index) => ({ kind: "vertex" as const, ring, index })), ...Array.from({ length: Math.max(0, segments) }, (_, index) => ({ kind: "midpoint" as const, ring, index: index + 1 }))];
  });
}

/** ✂️ The two vertices around a midpoint handle. */
export function mapSegmentEnds(shape: MapOverlayShape, ring: number, index: number): readonly [MapLonLat, MapLonLat] {
  const vertices = mapRing(shape, ring);
  return [vertices[index - 1], vertices[index % vertices.length]];
}

/** 👀️ The coordinates with the handle's vertex placed at `at`. */
export function placeMapVertex(coordinates: readonly MapLonLat[], handle: MapVertexHandle, at: MapLonLat): MapLonLat[] {
  return [...coordinates.slice(0, handle.index), at, ...coordinates.slice(handle.kind === "vertex" ? handle.index + 1 : handle.index)];
}

/** ✂️ Whether a route can be split at its vertex `index`: any vertex between the two ends. */
export const canSplitMapShape = (shape: MapOverlayShape, index: number): boolean => shape.layerId === "routes" && index > 0 && index < shape.coordinates.length - 1;

/** ⏩️ The shape one vertex operation leaves; `null` when a route or outer ring would go below its minimum, while a hole left with fewer than three vertices is gone. */
export function editMapShape(shape: MapOverlayShape, handle: MapVertexHandle, operation: MapVertexOperation, at: MapLonLat): MapOverlayShape | null {
  const vertices = mapRing(shape, handle.ring);
  const next = operation === "delete" ? vertices.filter((_, index) => index !== handle.index) : placeMapVertex(vertices, handle, at);
  if (handle.ring === 0) return next.length >= (isClosedMapShape(shape) ? 3 : 2) ? { ...shape, coordinates: next } : null;
  return { ...shape, holes: (shape.holes ?? []).flatMap((hole, index) => (index !== handle.ring - 1 ? [hole] : next.length >= 3 ? [next] : [])) };
}

/** 📦️ The `editVertex` arguments of one operation. */
export function mapVertexArgs(shape: MapOverlayShape, operation: MapVertexOperation, { ring, index }: MapVertexHandle, at: MapLonLat) {
  return { collection: shape.layerId, featureId: shape.id, operation, ...(ring > 0 ? { ring } : {}), index, lon: at[0], lat: at[1] };
}

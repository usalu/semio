/** 📐️ TiledMapHost parsing: the camera, visible tile, layer id, hovered feature and overlay index shapes, the map constants and their parsers, the feature selection and hover action args and the interaction sync resolution. */
import { type SelectionMarqueeMethod, type IconName } from "@semio-tech/ui-react";
import { type MergeMode } from "@semio-tech/framework";
import { type MapWasmSession } from "../../🪪️WasmSessionLoader/🟦️.tsx";

//#region 🔖️TiledMapHost
//#region Types
export type MapCamera = { x: number; y: number; zoom: number };

export type MapRenderMode = "image" | "vector" | "combined";

/** 🎯️ A hovered or hit overlay feature; `kind` is its overlay layer's pickable granularity. */
export type MapHoveredFeature = { readonly kind: string; readonly id: string };

/** 🗂️ Feature ids per pickable overlay layer id — the hit, marquee and selection wire shape. */
export type MapLayerIds = Readonly<Record<string, readonly string[]>>;

/** 🧩️ One overlay layer the descriptor's `policy` declares; only layers with a `granularity` are pickable. */
export type MapOverlayLayerInfo = { readonly id: string; readonly geometry: string; readonly granularity?: string };

/** 🏷️ The popup facts of one pickable overlay feature. */
type MapOverlayMeta = { readonly label?: string; readonly icon?: IconName; readonly link?: string; readonly anchor?: MapLonLat };

/** 🌐️ One `[longitude, latitude]` pair. */
export type MapLonLat = readonly [number, number];

/** ✏️ One overlay feature's geometry and authored style; region rings are open, `holes` are an area's hole rings. */
export type MapOverlayShape = { readonly layerId: string; readonly id: string; readonly label?: string; readonly coordinates: readonly MapLonLat[]; readonly holes?: readonly (readonly MapLonLat[])[]; readonly color?: string; readonly width?: number; readonly opacity?: number };

/** 📇️ The descriptor's declared overlay layers, the shapes of their features and the popup facts of every pickable one, by granularity then id. */
type MapOverlayIndex = { readonly layers: readonly MapOverlayLayerInfo[]; readonly shapes: readonly MapOverlayShape[]; readonly meta: ReadonlyMap<string, ReadonlyMap<string, MapOverlayMeta>>; readonly reorderable?: boolean; readonly classes?: MapClassLegend };

/** 🗂️ One class of features coloured alike: a value range, or the values it lists. */
export type MapClassRow = { readonly color: string; readonly min?: number; readonly max?: number; readonly values?: readonly (string | number | boolean)[] };
/** 🗂️ What the features' own colours stand for: the attribute and one row per colour. */
export type MapClassLegend = { readonly attribute: string; readonly rows: readonly MapClassRow[] };

/** 🗂️ The descriptor's `classes`, without rows that name no colour or no value. */
function mapClassLegend(classes: unknown): MapClassLegend | undefined {
  const { attribute, rows } = (classes ?? {}) as { attribute?: unknown; rows?: unknown };
  if (typeof attribute !== "string" || !Array.isArray(rows)) return undefined;
  const read = (rows as MapClassRow[]).filter((row) => /^#[0-9a-f]{6}$/i.test(row?.color) && (Array.isArray(row.values) || (Number.isFinite(row.min) && Number.isFinite(row.max))));
  return read.length > 0 ? { attribute, rows: read } : undefined;
}

/** 🛠️ The map window's toolbar tools. */
const MAP_TOOLS = ["select", "drawPoint", "drawLine", "drawPolygon", "editVertices", "measure"] as const;
export type MapTool = (typeof MAP_TOOLS)[number];

export function mapToolForUtility(utility: unknown): MapTool {
  return MAP_TOOLS.find(tool => tool === utility) ?? "select";
}

/** 🎛️ The descriptor's `editing` member. */
export type MapEditing = { readonly tool: MapTool; readonly snap: boolean };

export type VisibleTileRow = { z: number; x: number; y: number; key: string };

export const DEFAULT_CAMERA_JSON = '{"x":0,"y":0,"zoom":1}';
/** 🕹️ The framework-owned interaction domain every tiled-map app declares, its map granularity and
 * the hover channel — the wire coordinates `interactionSelect`/`interactionHover` are addressed
 * with, matched by the guest app's own interaction-domain constants. */
const MAP_INTERACTION_DOMAIN = "features";
const MAP_FEATURE_GRANULARITY = "feature";
const MAP_HOVER_CHANNEL = "pointer";
export const MAP_MARQUEE_THRESHOLD_PX = 6;
export const MAX_CONCURRENT_TILE_FETCHES = 12;
/** 🧱️ The largest tile response body the browser accepts, the same ceiling as the tile proxy and prefetch. */
export const MAX_TILE_BYTES = 2 * 1024 * 1024;
export const TILE_REFRESH_DEBOUNCE_MS = 120;
/** 🪣️ Byte ceilings for the JS-side raster/vector tile caches (`MapRenderer.tileCache` /
 * `vectorTileCache`) — an entry-count cap would be dishonest here since vector tile payloads vary
 * hugely in size; a byte budget makes the memory ceiling explicit. */
export const MAX_RASTER_TILE_BYTES_CACHED = 64 * 1024 * 1024;
export const MAX_VECTOR_TILE_BYTES_CACHED = 96 * 1024 * 1024;
/** 🪣️ Entry caps for `MapRenderer.tileMiss` / `vectorTileMiss` — these only ever grow while panning
 * across a session, so they need a bound too even though a miss record is a bare key, no bytes. */
export const MAX_TILE_MISS_ENTRIES = 2048;
export const MAX_VECTOR_TILE_MISS_ENTRIES = 2048;

export const MAP_VELLO_THEME_FALLBACK_RGBA = {
  surfaceClear: [12, 28, 33, 255] as [number, number, number, number],
  landFill: [46, 60, 61, 255] as [number, number, number, number],
  landStroke: [51, 64, 65, 107] as [number, number, number, number],
  labelFill: [247, 243, 227, 255] as [number, number, number, number],
  labelHalo: [12, 28, 33, 235] as [number, number, number, number],
  regionFill: [52, 209, 191, 56] as [number, number, number, number],
  regionStroke: [52, 209, 191, 230] as [number, number, number, number],
  routeStroke: [250, 149, 0, 235] as [number, number, number, number],
  positionFill: [255, 52, 79, 255] as [number, number, number, number],
  positionStroke: [247, 243, 227, 255] as [number, number, number, number],
  selectionStroke: [255, 52, 79, 255] as [number, number, number, number],
  hoverStroke: [52, 209, 191, 235] as [number, number, number, number],
};

//#endregion Types
//#region Parsing
const MAP_DESCRIPTOR_CACHE_SIZE = 4;

/** 🧠️ Remembers the results of the last few descriptor texts, so a frame that repeats one never parses it again. */
function recentByText<T>(read: (text: string) => T): (text: string) => T {
  const recent: { text: string; value: T }[] = [];
  return (text) => {
    const hit = recent.find((row) => row.text === text);
    if (hit) return hit.value;
    const value = read(text);
    recent.unshift({ text, value });
    recent.length = Math.min(recent.length, MAP_DESCRIPTOR_CACHE_SIZE);
    return value;
  };
}

const readMapDescriptor = recentByText((text): unknown => {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
});

/** 🖼️ A camera the guest cannot resolve without the window's size: centre, closest zoom and the world `span` to show; with
 * `keep` a window already showing it usefully stays where it is, with `focus` a closer one is only centred. The map session
 * resolves it (`frameCamera`). */
export type MapFraming = MapCamera & { span: readonly [number, number]; keep: boolean; focus: boolean };

export function parseMapFraming(raw: string): MapFraming | null {
  const camera = parseCameraJson(raw);
  if (!camera) return null;
  const { span, keep, focus } = JSON.parse(raw) as { span?: unknown; keep?: unknown; focus?: unknown };
  return Array.isArray(span) && typeof span[0] === "number" && typeof span[1] === "number" ? { ...camera, span: [span[0], span[1]], keep: keep === true, focus: focus === true } : null;
}

export function parseVisibleTilesJson(raw: string): VisibleTileRow[] {
  try {
    const rows = JSON.parse(raw) as VisibleTileRow[];
    return Array.isArray(rows) ? rows : [];
  } catch {
    return [];
  }
}

export function parseCameraJson(raw: string): MapCamera | null {
  try {
    const v = JSON.parse(raw) as { x?: number; y?: number; zoom?: number };
    if (typeof v.x !== "number" || typeof v.y !== "number" || typeof v.zoom !== "number") return null;
    return { x: v.x, y: v.y, zoom: v.zoom };
  } catch {
    return null;
  }
}

/** 📷️ Whether a kept value is a whole map camera. */
export function isKeptMapCameraV1(view: unknown): view is MapCamera {
  const camera = view as Partial<MapCamera> | null;
  return typeof camera === "object" && camera !== null && Number.isFinite(camera.x) && Number.isFinite(camera.y) && Number.isFinite(camera.zoom) && camera.zoom! > 0;
}

export function parseMapLayerIds(raw: string): MapLayerIds {
  try {
    const v = JSON.parse(raw) as unknown;
    if (!v || typeof v !== "object" || Array.isArray(v)) return {};
    return Object.fromEntries(Object.entries(v as Record<string, unknown>).map(([layerId, ids]) => [layerId, Array.isArray(ids) ? ids.filter((id): id is string => typeof id === "string") : []]));
  } catch {
    return {};
  }
}

export function mapLayerIdsFlat(hits: MapLayerIds): string[] {
  return Object.values(hits).flat();
}

export function parseMapHoveredFeature(raw: string): MapHoveredFeature | null {
  if (raw === "null") return null;
  try {
    const v = JSON.parse(raw) as { kind?: string; id?: string };
    if (typeof v.kind === "string" && v.kind.length > 0 && v.kind !== MAP_CLUSTER_KIND && typeof v.id === "string") {
      return { kind: v.kind, id: v.id };
    }
  } catch {
    return null;
  }
  return null;
}

/** 🫧️ The hit kind of a marker standing for several features. */
export const MAP_CLUSTER_KIND = "cluster";

/** 🔭️ The camera that frames the members of a cluster hit; `null` for any other hit. */
export function parseMapClusterCamera(raw: string): MapCamera | null {
  try {
    const hit = JSON.parse(raw) as { kind?: string; camera?: number[] } | null;
    const [x, y, zoom] = hit?.kind === MAP_CLUSTER_KIND ? (hit.camera ?? []) : [];
    return typeof x === "number" && typeof y === "number" && typeof zoom === "number" ? { x, y, zoom } : null;
  } catch {
    return null;
  }
}

export function parseMapScreenPoint(raw: string): { x: number; y: number } | null {
  if (raw === "null") return null;
  try {
    const v = JSON.parse(raw) as { x?: number; y?: number };
    if (typeof v.x !== "number" || typeof v.y !== "number") return null;
    return { x: v.x, y: v.y };
  } catch {
    return null;
  }
}

/** 🌐️ The `[lon, lat]` the map session reports under a screen point, `null` off the projected world. */
export function parseMapLonLat(raw: string | undefined): MapLonLat | null {
  if (raw === undefined) return null;
  try {
    const value: unknown = JSON.parse(raw);
    return Array.isArray(value) && typeof value[0] === "number" && typeof value[1] === "number" ? [value[0], value[1]] : null;
  } catch {
    return null;
  }
}

export const EMPTY_MAP_OVERLAY_INDEX: MapOverlayIndex = { layers: [], shapes: [], meta: new Map() };

/** 🎛️ The `editing` member of the descriptor; a missing or unknown one selects with snapping. */
export function parseMapEditing(mapDescriptorJson: string): MapEditing {
  try {
    const { editing } = readMapDescriptor(mapDescriptorJson) as { editing?: { tool?: unknown; snap?: unknown } };
    return { tool: mapToolForUtility(editing?.tool), snap: editing?.snap !== false };
  } catch {
    return { tool: "select", snap: true };
  }
}

/** 📐️ A feature's screen geometry: its point, or the polyline of a line or area; `null` when unknown. */
export function parseMapScreenShape(raw: string): readonly (readonly [number, number])[] | null {
  const point = parseMapScreenPoint(raw);
  if (!point) return null;
  const { polyline } = JSON.parse(raw) as { polyline?: unknown };
  return Array.isArray(polyline) ? polyline.filter((row): row is [number, number] => Array.isArray(row) && typeof row[0] === "number" && typeof row[1] === "number") : [[point.x, point.y]];
}

/** ⭕️ The screen rings of an area's holes; empty for anything else. */
export function parseMapScreenHoles(raw: string): readonly (readonly (readonly [number, number])[])[] {
  if (!parseMapScreenPoint(raw)) return [];
  const { holes } = JSON.parse(raw) as { holes?: unknown };
  return Array.isArray(holes) ? holes.filter(Array.isArray).map((ring: unknown[]) => ring.filter((row): row is [number, number] => Array.isArray(row) && typeof row[0] === "number" && typeof row[1] === "number")) : [];
}

/** 📇️ Reads the overlay layers the descriptor's `policy.overlays` declares, the shapes of their features and the `label`/`icon`/`link` of every feature of a pickable one under `overlays`. */
export function parseMapOverlayIndex(mapDescriptorJson: string): MapOverlayIndex {
  return readMapOverlayIndex(mapDescriptorJson);
}

const readMapOverlayIndex = recentByText((mapDescriptorJson): MapOverlayIndex => {
  try {
    const descriptor = readMapDescriptor(mapDescriptorJson) as {
      overlays?: Record<string, Array<{ id?: unknown; label?: unknown; icon?: unknown; link?: unknown; coordinates?: unknown; holes?: unknown; color?: unknown; width?: unknown; opacity?: unknown }>>;
      policy?: { overlays?: Array<{ id?: unknown; geometry?: unknown; granularity?: unknown }> };
      reorderLayers?: unknown;
      classes?: unknown;
    };
    const text = (value: unknown): string | undefined => (typeof value === "string" ? value : undefined);
    const place = (value: unknown): MapLonLat | undefined => (Array.isArray(value) && typeof value[0] === "number" && typeof value[1] === "number" ? [value[0], value[1]] : undefined);
    const anchor = (value: unknown): MapLonLat | undefined => (Array.isArray(value) ? place(value[0]) : undefined);
    const layers: MapOverlayLayerInfo[] = (descriptor.policy?.overlays ?? []).flatMap((row) => (typeof row.id === "string" ? [{ id: row.id, geometry: text(row.geometry) ?? "point", ...(typeof row.granularity === "string" ? { granularity: row.granularity } : {}) }] : []));
    const size = (value: unknown): number | undefined => (typeof value === "number" && Number.isFinite(value) ? value : undefined);
    const shapes: MapOverlayShape[] = layers.flatMap((layer) =>
      (descriptor.overlays?.[layer.id] ?? []).flatMap((row) => {
        const ring = (pairs: unknown): MapLonLat[] => (Array.isArray(pairs) ? pairs.flatMap((pair) => { const at = place(pair); return at ? [at] : []; }) : []);
        const coordinates = ring(row.coordinates);
        const holes = Array.isArray(row.holes) ? row.holes.map(ring) : [];
        return typeof row.id === "string" && coordinates.length > 0 ? [{ layerId: layer.id, id: row.id, label: text(row.label), coordinates, ...(holes.length > 0 ? { holes } : {}), color: text(row.color), width: size(row.width), opacity: size(row.opacity) }] : [];
      }),
    );
    const meta = new Map<string, Map<string, MapOverlayMeta>>();
    for (const layer of layers) {
      if (!layer.granularity) continue;
      const rows = meta.get(layer.granularity) ?? new Map<string, MapOverlayMeta>();
      for (const row of descriptor.overlays?.[layer.id] ?? []) {
        if (typeof row.id === "string") rows.set(row.id, { label: text(row.label), icon: text(row.icon) as IconName | undefined, link: text(row.link), anchor: anchor(row.coordinates) });
      }
      meta.set(layer.granularity, rows);
    }
    return { layers, shapes, meta, reorderable: descriptor.reorderLayers === true, classes: mapClassLegend(descriptor.classes) };
  } catch {
    return EMPTY_MAP_OVERLAY_INDEX;
  }
});

/** 🕹️ `interactionSelect` args for a map feature pick/marquee against the framework-owned
 * `"features"` domain's `"feature"` granularity — the tiled-map twin of `World3dHost`'s
 * `world3dSelectionActionArgs`, and the wire shape a map app's context menu selects with. */
export function mapFeatureSelectionActionArgs(ids: readonly string[], merge: MergeMode, method: "pick" | SelectionMarqueeMethod) {
  const targets = [...new Set(ids)].map((id) => ({ granularity: MAP_FEATURE_GRANULARITY, id }));
  return { domainId: MAP_INTERACTION_DOMAIN, targets: JSON.stringify(targets), merge, method };
}

/** 🐁️ `interactionHover` args on the `"pointer"` channel — the tiled-map twin of `World3dHost`'s
 * `world3dHoverActionArgs`; a null id publishes an empty `targets`, which clears the guest hover. */
export function mapFeatureHoverActionArgs(id: string | null | undefined) {
  const targets = id ? [{ granularity: MAP_FEATURE_GRANULARITY, id }] : [];
  return { domainId: MAP_INTERACTION_DOMAIN, channel: MAP_HOVER_CHANNEL, targets: JSON.stringify(targets) };
}

/** 🕹️ The one granularity the session highlights: the first declared pickable layer with selected ids, else the hovered feature's granularity, else the first pickable one. */
export function resolveMapInteractionSync(selectionJson: string, hoverJson: string, layers: readonly MapOverlayLayerInfo[]): { granularity: string; selectedIdsJson: string; hoveredId?: string } {
  const selection = parseMapLayerIds(selectionJson);
  const hover = parseMapHoveredFeature(hoverJson);
  const pickable = layers.filter((layer) => layer.granularity !== undefined);
  const selected = pickable.find((layer) => (selection[layer.id]?.length ?? 0) > 0);
  const granularity = selected?.granularity ?? hover?.kind ?? pickable[0]?.granularity ?? MAP_FEATURE_GRANULARITY;
  const selectedIds = selected ? selection[selected.id] : [];
  return { granularity, selectedIdsJson: JSON.stringify(selectedIds), ...(hover?.kind === granularity ? { hoveredId: hover.id } : {}) };
}

export function syncMapInteraction(session: MapWasmSession, selectionJson: string, hoverJson: string, layers: readonly MapOverlayLayerInfo[]): void {
  const interaction = resolveMapInteractionSync(selectionJson, hoverJson, layers);
  session.syncInteraction(interaction.granularity, interaction.selectedIdsJson, interaction.hoveredId);
}

export function getTiledMapCameraLimits(session?: MapWasmSession): { min: number; max: number } {
  if (session) {
    return JSON.parse(session.cameraLimitsJson()) as { min: number; max: number };
  }
  return { min: 0.05, max: 64 };
}
//#endregion Parsing
//#endregion 🔖️TiledMapHost

/** 🖊️ TiledMapHost draw and measure state machine: clicked vertices, finish, step back and cancel. */
import type { MapLonLat, MapTool } from "../📐️map-parsing/🟦️.ts";
import { MAP_SNAP_RADIUS_PX } from "../🧲️map-snap/🟦️.ts";
import { MAP_COARSE_CLOSE_PX, MAP_DOUBLE_TAP_PX } from "../🫵️map-input/🟦️.ts";
import type { MapScreenPoint } from "../🔭️map-view/🟦️.ts";

/** 🔁️ A second click this soon and this close to the previous one finishes, so a double click or double tap does. */
const MAP_DOUBLE_CLICK_MS = 400;
const MAP_DOUBLE_CLICK_PX = 5;
/** 🧮️ Draft vertices whose `coordinates` text still fits one action string. */
export const MAP_DRAFT_VERTEX_CAPACITY = 160;

/** 🧰️ The tools that place vertices; `drawFeature` receives their `collection`. */
export const MAP_PATH_TOOLS = {
  drawPoint: { collection: "positions", minimum: 1 },
  drawLine: { collection: "routes", minimum: 2 },
  drawPolygon: { collection: "regions", minimum: 3 },
  measure: { collection: null, minimum: 2 },
} as const;

export type MapPathTool = keyof typeof MAP_PATH_TOOLS;
export const isMapPathTool = (tool: MapTool): tool is MapPathTool => tool in MAP_PATH_TOOLS;

export type MapDraftClick = { readonly screen: MapScreenPoint; readonly time: number; readonly coarse?: boolean };
export type MapDraft = { readonly vertices: readonly MapLonLat[]; readonly finished: boolean; readonly lastClick?: MapDraftClick };
export const EMPTY_MAP_DRAFT: MapDraft = { vertices: [], finished: false };

export type MapDraftAction =
  | ({ readonly type: "click"; readonly at: MapLonLat } & MapDraftClick)
  | { readonly type: "place"; readonly at: MapLonLat }
  | { readonly type: "finish" }
  | { readonly type: "back" }
  | { readonly type: "cancel" };
export type MapDraftStep = { readonly draft: MapDraft; readonly commit?: { readonly collection: string; readonly coordinates: readonly MapLonLat[] } };

/** 🔢️ Whether the draft holds enough distinct vertices to finish. */
export const canFinishMapDraft = (tool: MapPathTool, vertices: readonly MapLonLat[]): boolean => new Set(vertices.map((vertex) => vertex.join(","))).size >= MAP_PATH_TOOLS[tool].minimum;

function finish(tool: MapPathTool, draft: MapDraft): MapDraftStep {
  const { vertices, lastClick } = draft;
  const { collection } = MAP_PATH_TOOLS[tool];
  if (collection === null) return { draft: { vertices, finished: vertices.length > 0, lastClick } };
  if (!canFinishMapDraft(tool, vertices)) return { draft };
  return { draft: { ...EMPTY_MAP_DRAFT, lastClick }, commit: { collection, coordinates: vertices } };
}

function append(tool: MapPathTool, draft: MapDraft, at: MapLonLat): MapDraftStep {
  if (tool === "drawPoint") return { draft, commit: { collection: MAP_PATH_TOOLS.drawPoint.collection, coordinates: [at] } };
  const vertices = draft.finished ? [] : draft.vertices;
  const last = vertices.at(-1);
  const repeated = last !== undefined && last[0] === at[0] && last[1] === at[1];
  return { draft: { ...draft, finished: false, vertices: repeated || vertices.length >= MAP_DRAFT_VERTEX_CAPACITY ? vertices : [...vertices, at] } };
}

/** ⚙️ The draft after `action`, and the feature it completes; `screen` is where the pointer was, before snapping. */
export function stepMapDraft(tool: MapPathTool, draft: MapDraft, action: MapDraftAction, project: (at: MapLonLat) => MapScreenPoint): MapDraftStep {
  const { lastClick } = draft;
  if (action.type === "cancel") return { draft: { ...EMPTY_MAP_DRAFT, lastClick } };
  if (action.type === "back") return { draft: { vertices: draft.vertices.slice(0, -1), finished: false, lastClick } };
  if (action.type === "finish") return draft.finished ? { draft } : finish(tool, draft);
  if (action.type === "place") return append(tool, draft, action.at);
  const { screen, time, coarse } = action;
  const near = (other: MapScreenPoint, radius: number): boolean => Math.hypot(other.x - screen.x, other.y - screen.y) <= radius;
  const clicked: MapDraft = { ...draft, lastClick: { screen, time, coarse } };
  if (tool !== "drawPoint" && lastClick && time - lastClick.time <= MAP_DOUBLE_CLICK_MS && near(lastClick.screen, coarse ? MAP_DOUBLE_TAP_PX : MAP_DOUBLE_CLICK_PX)) return finish(tool, { ...draft, lastClick: undefined });
  if (tool === "drawPolygon" && draft.vertices.length >= 3 && near(project(draft.vertices[0]), coarse ? MAP_COARSE_CLOSE_PX : MAP_SNAP_RADIUS_PX)) return finish(tool, clicked);
  return append(tool, clicked, action.at);
}

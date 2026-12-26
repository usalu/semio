/** 🔲️ The React half of the framework `fitGraph` action: the camera law over a scene's nodes and the registry a mounted flow canvas joins so the shell can fit the graph a window presents.
 *
 * 🧱️ The law is {@link dagFitCamera}, the twin of `canvas::camera::fit_camera`; its fixture is `🧰️framework/🔨️modules/🖼️canvas/🧪️tests/🧫️fixtures/🔲️node-graph-fit-action/🔣️.json`. */
import { dagContentBounds, dagFitCamera, type DagCameraState } from "../🖼️dag-overlays/🟦️.tsx";
import type { NodeGraphNodeRecord } from "@semio-tech/framework";

/** 📏️ Room a visible node keeps to the edge, for its frame and badge. */
const VISIBLE_MARGIN_PX = 18;

/** 🔲️ The camera that frames every node of a scene in a `width` × `height` viewport, or `null` for a graph with nothing to frame. */
export function fitGraphCameraV1(nodes: readonly NodeGraphNodeRecord[] | undefined, width: number, height: number): DagCameraState | null {
  const content = dagContentBounds(nodes);
  return content ? dagFitCamera(content, width, height) : null;
}

/** 🚪️ The camera a surface without a stored one opens on: the whole graph, never enlarged. `null` keeps the scene's camera: it is a stored one,
 * there is nothing to frame, or the surface has no size yet. The engine takes it with the first graph it is shown and keeps its own afterwards. */
export function openingGraphCameraV1(stored: DagCameraState | null | undefined, nodes: readonly NodeGraphNodeRecord[] | undefined, width: number, height: number): DagCameraState | null {
  if (stored && (stored.x !== 0 || stored.y !== 0 || stored.zoom !== 1) || width < 8 || height < 8) return null;
  const fitted = fitGraphCameraV1(nodes, width, height);
  return fitted && { ...fitted, zoom: Math.min(fitted.zoom, 1) };
}

/** 🎥️ The camera a surface moves on to when its graph or its size changed: while the view is still where the last framing `framed` left it and
 * something slipped out of sight, the whole graph again. `null` once the user moved the view, and as long as everything is visible. */
export function followingGraphCameraV1(framed: DagCameraState | null, shown: DagCameraState | null | undefined, nodes: readonly NodeGraphNodeRecord[] | undefined, width: number, height: number): DagCameraState | null {
  if (!framed || !shown || !sameGraphCameraV1(framed, shown)) return null;
  const content = dagContentBounds(nodes);
  if (!content || width < 8 || height < 8) return null;
  const halfW = Math.max(width / 2 - VISIBLE_MARGIN_PX, 1) / shown.zoom, halfH = Math.max(height / 2 - VISIBLE_MARGIN_PX, 1) / shown.zoom;
  if (content.minX >= shown.x - halfW && content.maxX <= shown.x + halfW && content.minY >= shown.y - halfH && content.maxY <= shown.y + halfH) return null;
  const next = openingGraphCameraV1(null, nodes, width, height);
  return next && !sameGraphCameraV1(next, shown) ? next : null;
}

/** 🟰️ Whether two cameras show the same view, rounding aside. */
export function sameGraphCameraV1(left: DagCameraState, right: DagCameraState): boolean {
  return Math.abs(left.x - right.x) < 1e-3 && Math.abs(left.y - right.y) < 1e-3 && Math.abs(left.zoom - right.zoom) < 1e-6;
}

/** 🔲️ Fits one mounted graph surface and persists the camera; answers whether it did. */
export type NodeGraphFitRunnerV1 = () => boolean;

const runners = new Map<string, NodeGraphFitRunnerV1>();

/** 🔌️ Joins `run` as the fitter of surface `surfaceId` until the returned cleanup runs. */
export function registerNodeGraphFitV1(surfaceId: string, run: NodeGraphFitRunnerV1): () => void {
  runners.set(surfaceId, run);
  return () => {
    if (runners.get(surfaceId) === run) runners.delete(surfaceId);
  };
}

/** 🚀️ Fits surface `surfaceId`; `false` when no mounted flow canvas owns it or it has nothing to frame. */
export function runNodeGraphFitV1(surfaceId: string): boolean {
  return runners.get(surfaceId)?.() ?? false;
}

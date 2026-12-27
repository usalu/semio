/** 🪟️ What the flow canvas asks its session to do about how the graph is shown: the language and motion it writes in, laying out the selection, and moving the view out from under floating controls.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | FlowGraphCanvasHost}.
 */

import { nodeGraphActions } from "@semio-tech/framework";
import type { ContextMenuItem } from "@semio-tech/ui-react";
import { useEffect, useState } from "../../⚛️react-port/🟦️.ts";
import type { GraphCamera, GraphRect } from "../🎥️camera/🟦️.ts";
import { parseDagMinimapWidgetOccluder, parseDagSelectionUnionBoundsScreen } from "../🖼️dag-overlays/🟦️.tsx";
import { flowJsonText, nodeGraphEditRows } from "../🧰️graph-core/🟦️.ts";
import { tidyFollowRows } from "../🗒️annotations/🧹️tidy/🟦️.ts";
import { parseAnnotations } from "../🗒️annotations/🟦️.ts";
import { observeFlowTask, readFlowTask } from "../🔄️flow-session-sync/🟦️.ts";
import type { FlowCoreAfterFlowPickAndSpotlight } from "../🎯️flow-pick-spotlight/🟦️.ts";

export const NODE_GRAPH_TIDY_KEYS = "Shift+L";

export type GraphViewShift = { readonly x: number; readonly y: number; readonly zoom: number; readonly durationMs: number };

const REDUCED_MOTION = "(prefers-reduced-motion: reduce)";

/** 🎥️ The camera `elapsedMs` into an eased move that began at `from`, and whether it has arrived. */
export function graphViewShiftCamera(from: GraphCamera, shift: GraphViewShift, elapsedMs: number): { readonly camera: GraphCamera; readonly done: boolean } {
  if (elapsedMs >= shift.durationMs) return { camera: { x: shift.x, y: shift.y, zoom: shift.zoom }, done: true };
  const eased = 1 - (1 - Math.max(0, elapsedMs / shift.durationMs)) ** 3;
  return { camera: { x: from.x + (shift.x - from.x) * eased, y: from.y + (shift.y - from.y) * eased, zoom: shift.zoom }, done: false };
}

/** 🕵️ The floating things over the selection, as `[x0, y0, x1, y1]` rectangles of the canvas container: whatever a pointer would hit there instead of the graph, and the minimap. */
export function graphObscuringRects(container: HTMLElement, selection: GraphRect, minimap: GraphRect | null): number[][] {
  const origin = container.getBoundingClientRect();
  const found = new Set<Element>();
  for (let column = 0; column <= 6; column++) {
    for (let line = 0; line <= 6; line++) {
      const hit = document.elementFromPoint(origin.left + selection.x + (selection.width * column) / 6, origin.top + selection.y + (selection.height * line) / 6);
      if (hit && hit.tagName !== "CANVAS" && !hit.contains(container) && hit !== container && !hit.closest("[role=slider], [data-slot=slider]")) found.add(hit);
    }
  }
  const rects = [...found].map((element) => element.getBoundingClientRect()).map((rect) => [rect.left - origin.left, rect.top - origin.top, rect.right - origin.left, rect.bottom - origin.top]);
  return minimap ? [...rects, [minimap.x, minimap.y, minimap.x + minimap.width, minimap.y + minimap.height]] : rects;
}

/** 🌳️ Lays out the selected nodes among themselves and sends what moved as one edit. */
export function tidyFlowSelection(core: Pick<FlowCoreAfterFlowPickAndSpotlight, "sessionRef" | "dispatch" | "renderFlow" | "paintOverlays" | "scene">): void {
  const session = core.sessionRef.current;
  if (!session) return;
  observeFlowTask(session, "reorganizeSelection", session.reorganizeSelection(), (value) => {
    const operations = nodeGraphEditRows(flowJsonText(value));
    if (operations.length > 0) core.dispatch(nodeGraphActions.edit, { operations: [...operations, ...tidyFollowRows(core.scene?.nodes ?? [], parseAnnotations(core.scene?.capabilitiesJson), operations, String(operations.find((row) => row.operation === "move")?.gestureId ?? "tidy"))] });
    core.renderFlow();
    core.paintOverlays();
  });
}

/** 🌐️ Keeps the session's language and motion current, moves the view when floating controls cover a new selection, and offers the selection layout to the context menu. */
export function useFlowViewTools(core: FlowCoreAfterFlowPickAndSpotlight, language: string, tidyLabel: ContextMenuItem["label"]) {
  const { sessionRef, sessionReady, renderFlow, paintOverlays } = core;
  const [reducedMotion, setReducedMotion] = useState(() => globalThis.matchMedia?.(REDUCED_MOTION).matches ?? false);
  const locale = language.split("-")[0]!;
  const selectionKey = (core.scene.selection ?? []).join("\u0000");

  useEffect(() => {
    const query = globalThis.matchMedia?.(REDUCED_MOTION);
    if (!query) return;
    const update = () => setReducedMotion(query.matches);
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, []);

  useEffect(() => {
    const session = sessionRef.current;
    if (!session || !sessionReady) return;
    observeFlowTask(session, "setPresentation", session.setPresentation(locale, reducedMotion));
    renderFlow();
    paintOverlays();
  }, [locale, reducedMotion, sessionReady, sessionRef, renderFlow, paintOverlays]);

  useEffect(() => {
    const session = sessionRef.current;
    const container = core.containerRef.current;
    if (!session || !container || !sessionReady || !selectionKey) return;
    let cancelled = false;
    let frame = 0;
    const shiftView = async () => {
      const bounds = parseDagSelectionUnionBoundsScreen(flowJsonText(await readFlowTask(session.selectionUnionBoundsScreenJson())));
      if (cancelled || !bounds) return;
      const rects = graphObscuringRects(container, bounds, parseDagMinimapWidgetOccluder(core.labelStateJson));
      if (rects.length === 0) return;
      const shift = JSON.parse(flowJsonText(await readFlowTask(session.viewShiftClearingJson(JSON.stringify(rects))))) as GraphViewShift | null;
      if (cancelled || !shift) return;
      const started = performance.now();
      let from: GraphCamera | null = null;
      const step = () => {
        if (cancelled) return;
        const elapsed = performance.now() - started;
        core.wheelGesture.tick();
        core.cameraDriver.apply((camera) => graphViewShiftCamera((from ??= camera), shift, elapsed).camera);
        if (elapsed < shift.durationMs) frame = requestAnimationFrame(step);
      };
      step();
    };
    frame = requestAnimationFrame(() => void shiftView().catch(() => {}));
    return () => {
      cancelled = true;
      cancelAnimationFrame(frame);
    };
  }, [selectionKey, sessionReady]);

  return {
    tidyMenuItem: (selected: number): ContextMenuItem | null => (selected < 2 ? null : { id: "nodeGraph.tidySelection", label: tidyLabel, shortcut: NODE_GRAPH_TIDY_KEYS, onSelect: () => tidyFlowSelection(core) }),
  };
}

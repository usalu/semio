/** ⌨️ The flow surface's side of the keyboard: it moves the camera so the focused node stays clear of floating controls, and carries out the key intents (zoom, fit, move, delete, select all, duplicate, search, context menu, exact value).
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | FlowGraphCanvasHost}.
 */

import { decodeDagSelectionJson } from "@semio-tech/framework/infinite/board/io/text/dag-input";
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { nodeGraphActions, type NodeGraphNodeRecord } from "@semio-tech/framework";
import { NODE_GRAPH_KEY_ZOOM_FACTOR, revealGraphRect, zoomGraphCameraAt, type GraphCamera, type GraphViewSize } from "../🎥️camera/🟦️.ts";
import { dagContentBounds, dagFitCamera, dagWorldToScreen, parseDagMinimapWidgetOccluder } from "../🖼️dag-overlays/🟦️.tsx";
import { flowJsonText, nodeGraphInputDecodeControl, publishNodeGraphSelection, type GraphKeyboardPort } from "../🧰️graph-core/🟦️.ts";
import { observeFlowTask, readFlowTask, setFlowSessionHover } from "../🔄️flow-session-sync/🟦️.ts";
import { disableToggleRows, previewToggleArgs, type GraphKeyIntent } from "../⌨️keymap/🟦️.ts";
import { tidyFlowSelection } from "../🪟️view-tools/🟦️.ts";
import type { FlowCoreAfterFlowPickAndSpotlight } from "../🎯️flow-pick-spotlight/🟦️.ts";

export type FlowExactEntryRequest = { readonly widgetId: string; readonly sequence: number };

export type FlowNoteEntry = { readonly widgetId: string; readonly field: "text" | "name"; readonly text: string; readonly at: { readonly x: number; readonly y: number } };

function snapshotWidget(hostSnapshotJson: string | null | undefined, id: string): { readonly kind?: unknown; readonly text?: unknown; readonly name?: unknown } | undefined {
  try {
    return (JSON.parse(hostSnapshotJson ?? "") as { readonly widgets?: readonly { readonly id?: unknown; readonly kind?: unknown; readonly text?: unknown; readonly name?: unknown }[] }).widgets?.find((widget) => widget.id === id);
  } catch {
    return undefined;
  }
}

export function useFlowKeys(core: FlowCoreAfterFlowPickAndSpotlight) {
  const [exactEntry, setExactEntry] = useState<FlowExactEntryRequest | null>(null);
  const [noteEntry, setNoteEntry] = useState<FlowNoteEntry | null>(null);
  const coreRef = useRef(core);
  coreRef.current = core;
  const nudgeRef = useRef(0);
  const { keyboardPort, surfaceId } = core;

  useEffect(() => {
    const live = () => coreRef.current;
    const viewSize = (): GraphViewSize | null => {
      const rect = live().containerRef.current?.getBoundingClientRect();
      return rect ? { width: rect.width, height: rect.height } : null;
    };
    const record = (nodeId: string): NodeGraphNodeRecord | undefined => live().sceneRef.current.nodes?.find((node) => node.id === nodeId);
    const moveCamera = (step: (camera: GraphCamera, size: GraphViewSize) => GraphCamera) => {
      const size = viewSize();
      if (!size) return;
      live().wheelGesture.tick();
      live().cameraDriver.apply((camera) => step(camera, size));
    };
    const reveal = (nodeId: string) => {
      const node = record(nodeId);
      if (!node) return;
      const minimap = parseDagMinimapWidgetOccluder(live().labelStateJson);
      moveCamera((camera, size) => revealGraphRect(camera, size, { x: node.x - node.width / 2, y: node.y - node.height / 2, width: node.width, height: node.height }, minimap ? [minimap] : []));
    };
    const openMenu = (focusedId: string | null) => {
      const session = live().sessionRef.current;
      const container = live().containerRef.current;
      if (!session || !container) return;
      void readFlowTask(session.viewport()).then((value) => {
        const camera = JSON.parse(flowJsonText(value)) as GraphCamera;
        const rect = container.getBoundingClientRect();
        const node = focusedId === null ? undefined : record(focusedId);
        const at = node ? dagWorldToScreen(camera, rect.width, rect.height, node.x, node.y) : { x: rect.width / 2, y: rect.height / 2 };
        container.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: rect.left + at.x, clientY: rect.top + at.y }));
      }).catch(() => {});
    };
    const remove = (focusedId: string | null) => {
      const session = live().sessionRef.current;
      if (!session) return;
      void readFlowTask(session.selectionDomainsJson())
        .then((value) => decodeDagSelectionJson(flowJsonText(value), nodeGraphInputDecodeControl(() => live().sessionRef.current === session, () => live().schedulerRef.current?.invalidate())))
        .then((domains) => {
          const nodeIds = domains.nodes.length || domains.edges.length ? domains.nodes : focusedId === null ? [] : [focusedId];
          if (nodeIds.length || domains.edges.length) live().dispatch(nodeGraphActions.edit, { operations: [{ operation: "delete", nodeIds, synapseIds: domains.edges }] });
        })
        .catch(() => {});
    };
    const editText = (nodeId: string, field: FlowNoteEntry["field"], text: unknown): boolean => {
      const session = live().sessionRef.current;
      const node = record(nodeId);
      const size = viewSize();
      if (!session || !node || !size) return false;
      void readFlowTask(session.viewport()).then((value) => {
        const at = dagWorldToScreen(JSON.parse(flowJsonText(value)) as GraphCamera, size.width, size.height, node.x, node.y);
        setNoteEntry({ widgetId: nodeId, field, text: typeof text === "string" ? text : "", at });
      }).catch(() => {});
      return true;
    };
    const rename = (nodeId: string): boolean => {
      const widget = live().editable ? snapshotWidget(live().sceneRef.current.hostSnapshotJson, nodeId) : undefined;
      return widget?.kind === "cluster" && editText(nodeId, "name", widget.name);
    };
    const run = (intent: GraphKeyIntent, focusedId: string | null): boolean => {
      const { editable, dispatch } = live();
      const scene = live().sceneRef.current;
      const selected = scene.selection ?? [];
      const targets = selected.length ? selected : focusedId === null ? [] : [focusedId];
      switch (intent.kind) {
        case "zoom":
          moveCamera((camera, size) => zoomGraphCameraAt(camera, size, { x: size.width / 2, y: size.height / 2 }, intent.direction > 0 ? NODE_GRAPH_KEY_ZOOM_FACTOR : 1 / NODE_GRAPH_KEY_ZOOM_FACTOR));
          return true;
        case "fit": {
          const content = dagContentBounds(intent.scope === "all" ? scene.nodes : scene.nodes?.filter((node) => targets.includes(node.id)));
          if (content) moveCamera((_, size) => dagFitCamera(content, size.width, size.height));
          return true;
        }
        case "selectAll": {
          const nodeIds = (scene.nodes ?? []).map((node) => node.id);
          keyboardPort.current?.select(nodeIds, focusedId);
          publishNodeGraphSelection(dispatch, scene.interactionDomain, { nodeIds });
          return true;
        }
        case "search": {
          const container = live().containerRef.current;
          if (!editable || !container) return false;
          const rect = container.getBoundingClientRect();
          live().openSpotlightAtClient(rect.left + rect.width / 2, rect.top + rect.height / 3, container);
          return true;
        }
        case "help":
          return false;
        case "menu":
          openMenu(focusedId);
          return true;
        case "move":
          if (!editable || targets.length === 0) return false;
          nudgeRef.current += 1;
          dispatch(nodeGraphActions.edit, { operations: [{ operation: "move", gestureId: `nudge:${surfaceId}:${Date.now()}:${nudgeRef.current}`, nodeIds: targets, dx: intent.dx, dy: intent.dy }] });
          return true;
        case "duplicate":
          if (!editable || targets.length === 0) return false;
          dispatch(nodeGraphActions.edit, { operations: [{ operation: "duplicate", nodeIds: targets }] });
          return true;
        case "group":
          if (!editable || targets.length < 2) return false;
          dispatch(nodeGraphActions.edit, { operations: [{ operation: "makeCluster", nodeIds: targets, name: "" }] });
          return true;
        case "ungroup": {
          const clusters = editable ? targets.filter((id) => snapshotWidget(scene.hostSnapshotJson, id)?.kind === "cluster") : [];
          if (clusters.length === 0) return false;
          dispatch(nodeGraphActions.edit, { operations: clusters.map((nodeId) => ({ operation: "dissolveCluster", nodeId })) });
          return true;
        }
        case "rename":
          return targets.length === 1 && rename(targets[0]!);
        case "tidy":
          if (!editable || targets.length < 2) return false;
          tidyFlowSelection(live());
          return true;
        case "preview": {
          const toggle = previewToggleArgs(scene.previewOffJson, targets);
          if (!toggle) return false;
          dispatch("setPreviewOff", toggle);
          return true;
        }
        case "disable": {
          const operations = editable ? disableToggleRows(scene.hostSnapshotJson, targets) : [];
          if (operations.length === 0) return false;
          dispatch(nodeGraphActions.edit, { operations });
          return true;
        }
        case "delete":
          if (!editable) return false;
          remove(focusedId);
          return true;
      }
    };
    const port: GraphKeyboardPort = {
      selectedIds: () => live().sceneRef.current.selection ?? [],
      focus: (nodeId) => {
        const session = live().sessionRef.current;
        if (!session) return;
        live().interactionLedger.beginLocalHover();
        setFlowSessionHover(session, { hoveredId: nodeId ?? undefined }, live().emitInteractionState);
        if (nodeId !== null) reveal(nodeId);
      },
      select: (nodeIds) => {
        const session = live().sessionRef.current;
        if (!session) return;
        observeFlowTask(session, "setSelection", session.setSelection(JSON.stringify({ nodes: nodeIds, edges: [], handles: [] })));
        live().emitInteractionState();
      },
      intent: run,
      rename,
      open: (nodeId) => {
        const found = snapshotWidget(live().sceneRef.current.hostSnapshotJson, nodeId);
        if (found?.kind === "cluster") {
          live().onOpenCluster?.(nodeId);
          return true;
        }
        const widget = live().editable ? found : undefined;
        if (widget?.kind === "inputSlider") {
          reveal(nodeId);
          setExactEntry((previous) => ({ widgetId: nodeId, sequence: (previous?.sequence ?? 0) + 1 }));
          return true;
        }
        return widget?.kind === "inputNote" && editText(nodeId, "text", widget.text);
      },
    };
    keyboardPort.current = port;
    return () => {
      keyboardPort.current = null;
    };
  }, [keyboardPort, surfaceId]);

  const closeNoteEntry = useCallback(
    (text: string | null) => {
      setNoteEntry(null);
      if (!noteEntry || text === null || text === noteEntry.text) return;
      if (noteEntry.field === "text") coreRef.current.dispatch("patchFlowWidgets", { widgetIds: [noteEntry.widgetId], field: "text", value: text });
      else if (text.trim()) coreRef.current.dispatch(nodeGraphActions.edit, { operations: [{ operation: "renameCluster", nodeId: noteEntry.widgetId, name: text.trim() }] });
    },
    [noteEntry],
  );

  return { exactEntry, noteEntry, closeNoteEntry };
}

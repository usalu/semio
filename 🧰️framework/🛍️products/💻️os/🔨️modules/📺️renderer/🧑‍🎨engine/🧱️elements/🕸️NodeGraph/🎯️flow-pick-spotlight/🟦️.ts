/** 🎯️ Canvas appearance sync, the pick interaction, the catalogue spotlight and its previews, drag and drop onto the canvas and the double-click handler.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | FlowGraphCanvasHost}: `useFlowPickAndSpotlight` runs the original statements in order and returns the bindings later hooks and the render read; the component merges them into the shared core object.
 */

import { useGraphPaletteDrop } from "../🧲️palette-drop/🟦️.ts";
import { nodeGraphActions } from "@semio-tech/framework";
import { wireDropRow } from "../🪢️wire-drop/🟦️.ts";
import { editRowOptIn, paletteInsertRow } from "../✍️edit-rows/🟦️.ts";
import { decodeDagHoverJson } from "@semio-tech/framework/infinite/board/io/text/dag-input";
import { useCallback, useEffect, useRef, type DragEvent, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import {
  CATALOGUE_DRAG_MIME,
  useCatalogueDrag,
  useCanvasAppearanceSync,
  useCanvasPickInteraction,
  useShellScopeOptional,
  type CanvasPickTarget
} from "@semio-tech/ui-react";
import {
  catalogueConversions,
  flowAddWidgetArgs,
  flowJsonText,
  nodeGraphInputDecodeControl,
  projectedFlowPortCode,
  type FlowGraphChannel,
  publishNodeGraphHover,
  resolveHostSnapshotWidgetInstanceId,
  opensLevel
} from "../🧰️graph-core/🟦️.ts";
import {
  catalogueGhostDescriptorJson,
  type FlowCatalogueItem,
  flowCatalogueItemDescriptor,
  type FlowCatalogueSection,
  parseCatalogueAppDragPayload,
  parseFlowCatalogueSections
} from "../🪄️catalogue-spotlight/🟦️.tsx";
import { freeGraphPosition, NODE_GRAPH_NEW_NODE_SIZE } from "../🧲️placement/🟦️.ts";
import { dagScreenToWorld, parseDagOverlayCamera } from "../🖼️dag-overlays/🟦️.tsx";
import { observeFlowTask, readObservedFlowTask, setFlowSessionHover, syncFlowCanvasTheme, syncFlowSessionAppCatalogue } from "../🔄️flow-session-sync/🟦️.ts";
import type { FlowCoreAfterFlowSessionAttach } from "../🔌️flow-session-attach/🟦️.ts";
//#region 🔖️NodeGraphHost
//#region 🔖️flow-graph-canvas-host
//#region FlowGraphCanvasHost

export type FlowCoreAfterFlowPickAndSpotlight = FlowCoreAfterFlowSessionAttach & ReturnType<typeof useFlowPickAndSpotlight>;

export function useFlowPickAndSpotlight(core: FlowCoreAfterFlowSessionAttach) {
  const transfer = useCatalogueDrag();
  const {
    scene, editable, onOpenCluster, sessionRef, schedulerRef, containerRef, labelStateJson, sessionReady, spotlight, setSpotlight,
    setSpotlightSections, appCatalogue, sceneRef, dispatch, paintOverlays, renderFlow, interactionLedger,
    hoverRequestRef, emitInteractionState
  } = core;
  const pointerPickRevision = useRef(0);
  const flowGraphCanvasHostShellScope = useShellScopeOptional();
  useCanvasAppearanceSync(
    () => {
      core.labelPalette.current = null;
      if (sessionRef.current) syncFlowCanvasTheme(sessionRef.current, flowGraphCanvasHostShellScope?.rootRef.current ?? undefined);
      renderFlow();
      paintOverlays();
      schedulerRef.current?.invalidate();
    },
    true,
    flowGraphCanvasHostShellScope?.rootRef.current ?? undefined,
  );

  const pickInteraction = useCanvasPickInteraction({
    resolveTargetsAtClientAsync: async (client, signal) => {
      const session = sessionRef.current;
      const container = containerRef.current;
      if (!session || !container) return [];
      pointerPickRevision.current += 1;
      const revision = interactionLedger.sceneHoverRevision;
      const rect = container.getBoundingClientRect();
      const task = session.pickTargetsAtScreenJson(client.x - rect.left, client.y - rect.top);
      const cancel = () => task.cancel();
      signal.addEventListener("abort", cancel, { once: true });
      try {
        const value = await readObservedFlowTask(session, "pickTargetsAtScreenJson:pointer", task);
        signal.throwIfAborted();
        if (sessionRef.current !== session || revision !== interactionLedger.sceneHoverRevision) {
          throw new DOMException("The graph hover source changed", "AbortError");
        }
        const targets = JSON.parse(flowJsonText(value));
        return Array.isArray(targets) ? targets as CanvasPickTarget[] : [];
      } finally {
        signal.removeEventListener("abort", cancel);
      }
    },
    onHoverFocus: (focus) => {
      const session = sessionRef.current;
      if (!session) return;
      const request = ++hoverRequestRef.current;
      const sceneHoverRevision = interactionLedger.sceneHoverRevision;
      const pickRevision = pointerPickRevision.current;
      const isCurrent = () => sessionRef.current === session && request === hoverRequestRef.current
        && pickRevision === pointerPickRevision.current && sceneHoverRevision === interactionLedger.sceneHoverRevision;
      const target = focus.target;
      const channel = target?.domain === "handle" ? (target as CanvasPickTarget & { channel?: FlowGraphChannel }).channel : undefined;
      interactionLedger.beginLocalHover();
      const mark = channel
        ? { hoveredId: channel.widgetId, portId: channel.port, portDirection: channel.direction }
        : target?.domain === "edge"
          ? { edgeId: target.id }
          : { hoveredId: target?.id };
      setFlowSessionHover(session, mark, () => {
        if (!isCurrent()) return;
        void Promise.all([
          readObservedFlowTask(session, "hoveredWidgetId:pointer", session.hoveredWidgetId()),
          readObservedFlowTask(session, "hoveredChannelJson:pointer", session.hoveredChannelJson()),
        ]).then(async ([hoveredValue, channelValue]) => {
          const hover = await decodeDagHoverJson(flowJsonText(channelValue), nodeGraphInputDecodeControl(isCurrent, () => schedulerRef.current?.invalidate()));
          const hoveredId = hover.channel?.widgetId ?? (typeof hoveredValue === "string" ? hoveredValue : undefined);
          if (!isCurrent()) return;
          const portId = (hover.channel && projectedFlowPortCode(sceneRef.current.nodes, hover.channel)) ?? undefined;
          const edgeId = hover.edge ?? undefined;
          if (interactionLedger.publishHover({ hoveredId, portId, edgeId }, sceneHoverRevision)) publishNodeGraphHover(dispatch, sceneRef.current.interactionDomain, hoveredId, portId, edgeId);
        }).catch(() => {});
        schedulerRef.current?.invalidate();
      });
    },
    onSelectTarget: () => {
      emitInteractionState();
    },
  });

  const clearGhostPreview = useCallback(() => {
    const session = sessionRef.current;
    if (!session) return;
    observeFlowTask(session, "clearGhostWidget", session.clearGhostWidget());
    renderFlow();
    paintOverlays();
  }, [paintOverlays, renderFlow]);

  const closeSpotlight = useCallback(() => {
    setSpotlight(null);
    clearGhostPreview();
  }, [clearGhostPreview]);

  const previewSpotlightItem = useCallback(
    (item: FlowCatalogueItem | null) => {
      const session = sessionRef.current;
      const open = spotlight;
      if (!session || !open) return;
      if (!item) {
        observeFlowTask(session, "clearGhostWidget", session.clearGhostWidget());
        renderFlow();
        paintOverlays();
        return;
      }
      observeFlowTask(session, "setGhostWidget", session.setGhostWidget(flowCatalogueItemDescriptor(item), open.world.x, open.world.y));
      renderFlow();
      paintOverlays();
    },
    [paintOverlays, renderFlow, spotlight],
  );

  const commitSpotlightItem = useCallback(
    (item: FlowCatalogueItem) => {
      const session = sessionRef.current;
      const open = spotlight;
      if (!session || !open) return;
      const spot = freeGraphPosition({ ...open.world, ...NODE_GRAPH_NEW_NODE_SIZE }, sceneRef.current.nodes ?? []);
      const row = open.wire && item.neuronKind ? wireDropRow(open.wire, sceneRef.current.operators ?? appCatalogue.operators ?? [], item.neuronKind, spot, catalogueConversions(appCatalogue)) : null;
      if (row) dispatch(nodeGraphActions.edit, { operations: [row] });
      else if (!open.wire) dispatch("addWidget", flowAddWidgetArgs(flowCatalogueItemDescriptor(item), spot.x, spot.y));
      setSpotlight(null);
      clearGhostPreview();
    },
    [appCatalogue, clearGhostPreview, dispatch, spotlight],
  );

  const openSpotlightAtClient = useCallback(
    (clientX: number, clientY: number, target: HTMLElement) => {
      const session = sessionRef.current;
      if (!session || !editable) return;
      const rect = target.getBoundingClientRect();
      const sx = clientX - rect.left;
      const sy = clientY - rect.top;
      const camera = parseDagOverlayCamera(labelStateJson);
      const world = dagScreenToWorld(camera, rect.width, rect.height, sx, sy);
      setSpotlight({ screen: { x: sx, y: sy }, world });
      observeFlowTask(session, "worldFromScreen:spotlight", session.worldFromScreen(sx, sy), (value) => {
        try {
          const parsed = JSON.parse(flowJsonText(value)) as { readonly x?: number; readonly y?: number };
          setSpotlight({ screen: { x: sx, y: sy }, world: { x: parsed.x ?? world.x, y: parsed.y ?? world.y } });
        } catch {}
      });
    },
    [editable, labelStateJson],
  );
  core.openSpotlightAtClient = openSpotlightAtClient;
  core.openSpotlightForWire = (drop) => {
    if (editable) setSpotlight({ screen: { x: drop.screenX, y: drop.screenY }, world: { x: drop.x, y: drop.y }, wire: drop });
  };

  const onDragOverCanvas = useCallback(
    (event: DragEvent<HTMLDivElement>) => {
      if (!editable || !transfer.acceptsNative()) return;
      event.preventDefault();
      const session = sessionRef.current;
      const container = containerRef.current;
      if (!session || !container) return;
      const encoded = transfer.payload();
      if (!encoded) return;
      const catalogueApp = parseCatalogueAppDragPayload(encoded);
      if (!catalogueApp) return;
      const rect = container.getBoundingClientRect();
      const sx = event.clientX - rect.left;
      const sy = event.clientY - rect.top;
      const camera = parseDagOverlayCamera(labelStateJson);
      const world = dagScreenToWorld(camera, rect.width, rect.height, sx, sy);
      observeFlowTask(session, "setGhostWidget", session.setGhostWidget(catalogueGhostDescriptorJson(catalogueApp), world.x, world.y));
      observeFlowTask(session, "worldFromScreen:drag", session.worldFromScreen(sx, sy), (value) => {
        try {
          const parsed = JSON.parse(flowJsonText(value)) as { readonly x?: number; readonly y?: number };
          observeFlowTask(session, "setGhostWidget", session.setGhostWidget(catalogueGhostDescriptorJson(catalogueApp), parsed.x ?? world.x, parsed.y ?? world.y));
        } catch {}
      });
      renderFlow();
      paintOverlays();
    },
    [transfer, editable, labelStateJson, paintOverlays, renderFlow],
  );

  const insertAt = useCallback(
    (raw: string, clientX: number, clientY: number) => {
      const session = sessionRef.current;
      const container = containerRef.current;
      if (!editable || !session || !container) return;
      const rect = container.getBoundingClientRect();
      const sx = clientX - rect.left;
      const sy = clientY - rect.top;
      const camera = parseDagOverlayCamera(labelStateJson);
      const fallback = dagScreenToWorld(camera, rect.width, rect.height, sx, sy);
      observeFlowTask(session, "worldFromScreen:drop", session.worldFromScreen(sx, sy), (value) => {
        let world = fallback;
        try {
          const parsed = JSON.parse(flowJsonText(value)) as { readonly x?: number; readonly y?: number };
          world = { x: parsed.x ?? fallback.x, y: parsed.y ?? fallback.y };
        } catch {}
        const row = paletteInsertRow(editRowOptIn(sceneRef.current.capabilitiesJson, editable), raw, world);
        if (row) {
          dispatch(nodeGraphActions.edit, { operations: [row] });
          return;
        }
        const catalogueApp = parseCatalogueAppDragPayload(raw);
        if (catalogueApp) {
          dispatch("spawnApp", { pluginId: catalogueApp.pluginId, appId: catalogueApp.appId, x: world.x, y: world.y });
          return;
        }
        const spot = freeGraphPosition({ ...world, ...NODE_GRAPH_NEW_NODE_SIZE }, sceneRef.current.nodes ?? []);
        dispatch("addWidget", flowAddWidgetArgs(raw.startsWith("{") ? raw : JSON.stringify({ kind: raw }), spot.x, spot.y));
      });
    },
    [dispatch, editable, labelStateJson],
  );
  useGraphPaletteDrop(containerRef, insertAt);

  const onDrop = useCallback(
    (event: DragEvent<HTMLDivElement>) => {
      if (!editable || !transfer.acceptsNative()) return;
      clearGhostPreview();
      const raw = event.dataTransfer.getData(CATALOGUE_DRAG_MIME) || event.dataTransfer.getData("text/plain") || transfer.payload() || "";
      if (!raw) return;
      event.preventDefault();
      insertAt(raw, event.clientX, event.clientY);
    },
    [transfer, clearGhostPreview, editable, insertAt],
  );

  const onCanvasDoubleClick = useCallback(
    (event: MouseEvent<HTMLDivElement>) => {
      const session = sessionRef.current;
      if (!session) return;
      observeFlowTask(session, "hoveredWidgetId:doubleClick", session.hoveredWidgetId(), (value) => {
        const hovered = typeof value === "string" ? value : undefined;
        if (hovered && opensLevel(scene.hostSnapshotJson, hovered)) {
          onOpenCluster?.(hovered);
          return;
        }
        if (!editable) return;
        if (!hovered) {
          openSpotlightAtClient(event.clientX, event.clientY, event.currentTarget);
          return;
        }
        const instanceId = resolveHostSnapshotWidgetInstanceId(scene.hostSnapshotJson, hovered);
        if (instanceId) {
          dispatch("openInstance", { instanceId });
        }
      });
    },
    [dispatch, editable, onOpenCluster, openSpotlightAtClient, scene.hostSnapshotJson],
  );

  useEffect(() => clearGhostPreview, [clearGhostPreview]);

  useEffect(() => {
    const session = sessionRef.current;
    if (!session || !sessionReady) return;
    syncFlowSessionAppCatalogue(session, appCatalogue, sceneRef.current);
  }, [appCatalogue, sessionReady]);

  useEffect(() => {
    if (!spotlight || !sessionReady) {
      setSpotlightSections([]);
      return;
    }
    const session = sessionRef.current;
    if (!session) {
      setSpotlightSections((appCatalogue.sections ?? []) as readonly FlowCatalogueSection[]);
      return;
    }
    return observeFlowTask(session, "catalogueJson:spotlight", session.catalogueJson(), (value) => {
      const sections = parseFlowCatalogueSections(flowJsonText(value));
      setSpotlightSections(sections.length > 0 ? sections : ((appCatalogue.sections ?? []) as readonly FlowCatalogueSection[]));
    });
  }, [appCatalogue, sessionReady, spotlight]);

  return {
    pickInteraction, clearGhostPreview, closeSpotlight, previewSpotlightItem, commitSpotlightItem, onDragOverCanvas,
    onDrop, onCanvasDoubleClick
  };
}
//#endregion FlowGraphCanvasHost
//#endregion 🔖️flow-graph-canvas-host
//#endregion 🔖️NodeGraphHost

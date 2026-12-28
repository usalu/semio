/** 🔶️ The window instance id phase of WasmGraphSurface. */
import { surfaceActionArgs } from "../../../🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import { resolveCanvasLabelPalette, type CanvasLabelPalette } from "../../🔤️canvas-labels/🟦️.ts";
import { useCallback, useContext, useEffect, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { type WasmCanvasSession } from "@semio-tech/framework/canvas/react-renderer";
import { registerIntroductionSurfaceResolver, useCanvasAppearanceSync, useLabel, useShellScopeOptional } from "@semio-tech/ui-react";
import { GestureRecognizer, windowElementId, type ActionDescriptor, type NodeGraphScene } from "@semio-tech/framework";
import { useMapContextMenuSpecs, useShellContextMenuFallback, type SurfaceContextMenuResult } from "@semio-tech/framework-os/modules/renderer/engine/elements/Interpreter/surface-menu";
import { WindowInstanceIdContext } from "@semio-tech/framework-os/modules/renderer/engine/elements/Interpreter/scene-host-contract";
import { createGraphSession } from "@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader";
import { DEFAULT_NODE_GRAPH_VIEWPORT, type FrameworkGraphSession, publishNodeGraphSelection, syncOptionalGraphCanvasTheme } from "../../🧰️graph-core/🟦️.ts";
import { createSelectionReplyGuardV1, SELECTION_REPLY_MAXIMUM_MS } from "../../🫱️interaction-publication/🟦️.ts";
import { computeDagMarqueeOverlay, dagIntroductionResolver, paintDagLabelOverlays, parseDagSelectionUnionBoundsScreen, sceneToSyncPack, useGraphSliderLanes } from "../../🖼️dag-overlays/🟦️.tsx";
import { followingGraphCameraV1, openingGraphCameraV1, sameGraphCameraV1 } from "../../🎯️fit-graph/🟦️.ts";

/** 🔷 Builds windowInstanceId, sessionRef, labelCanvasRef, containerRef of WasmGraphSurface. */
export function useWindowInstanceIdState({ scene, onAction, controllerId, surfaceId }: { readonly scene: NodeGraphScene; readonly onAction: (action: ActionDescriptor) => void; readonly controllerId: string; readonly surfaceId: string }) {
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const sessionRef = useRef<FrameworkGraphSession | null>(null);
  const labelCanvasRef = useRef<HTMLCanvasElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [contextMenu, setContextMenu] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const contextMenuTitleLabel = useLabel(contextMenu?.titleKey ?? "ui.surfaceContextMenu.node");
  const [selectionBounds, setSelectionBounds] = useState<ReturnType<typeof parseDagSelectionUnionBoundsScreen>>(null);
  const [marquee, setMarquee] = useState<ReturnType<typeof computeDagMarqueeOverlay>>(null);
  const [overlaySize, setOverlaySize] = useState({ w: 0, h: 0 });
  const [sliderStateJson, setSliderStateJson] = useState("{}");
  const scenePack = useMemo(() => sceneToSyncPack(scene), [scene]);
  const sceneRef = useRef(scene);
  sceneRef.current = scene;
  const [selectionReplies] = useState(() => createSelectionReplyGuardV1());
  const framedRef = useRef<ReturnType<typeof openingGraphCameraV1>>(DEFAULT_NODE_GRAPH_VIEWPORT);
  const shownCamera = () => sessionRef.current?.viewport?.() as typeof DEFAULT_NODE_GRAPH_VIEWPORT | undefined;
  const syncScene = useCallback(() => {
    const nodeIds = new Set((sceneRef.current.nodes ?? []).map((node) => node.id));
    const newest = selectionReplies.received((sceneRef.current.selection ?? []).filter((id) => nodeIds.has(id)));
    const rect = containerRef.current?.getBoundingClientRect();
    const opening = openingGraphCameraV1(sceneRef.current.viewport, sceneRef.current.nodes, rect?.width ?? 0, rect?.height ?? 0);
    const following = opening && followingGraphCameraV1(framedRef.current, shownCamera(), sceneRef.current.nodes, rect?.width ?? 0, rect?.height ?? 0);
    sessionRef.current?.syncFromScenePack?.(opening || newest ? sceneToSyncPack({ ...sceneRef.current, ...(opening ? { viewport: opening } : {}), ...(following ? { viewportFollows: true } : {}), ...(newest ? { selection: newest.filter((id) => nodeIds.has(id)) } : {}) }) : scenePack);
    const shown = shownCamera();
    if (opening && shown && sameGraphCameraV1(opening, shown)) framedRef.current = opening;
  }, [scenePack, selectionReplies]);

  const dispatch = useCallback((action: string, args?: Record<string, unknown>) => onAction({ controllerId, action, args: surfaceActionArgs(surfaceId, args) }), [controllerId, onAction, surfaceId]);
  const dispatchRef = useRef(dispatch);
  dispatchRef.current = dispatch;
  const { sliderLane } = useGraphSliderLanes(surfaceId, dispatchRef);
  const [gestureRecognizer] = useState(() => new GestureRecognizer());
  const pinchLogScaleRef = useRef(0);

  const mapContextMenu = useMapContextMenuSpecs(dispatch);
  const shellContextMenuFallback = useShellContextMenuFallback();

  const wasmGraphSurfaceShellScope = useShellScopeOptional();
  const labelPalette = useRef<CanvasLabelPalette | null>(null);
  const paintOverlays = useCallback(() => {
    const session = sessionRef.current;
    const labelCanvas = labelCanvasRef.current;
    const container = containerRef.current;
    if (!session || !labelCanvas || !container) return;
    const rect = container.getBoundingClientRect();
    const dpr = globalThis.devicePixelRatio || 1;
    try {
      paintDagLabelOverlays(session.labelOverlayPaintStateJson(), labelCanvas, rect.width, rect.height, dpr, labelPalette.current ??= resolveCanvasLabelPalette(wasmGraphSurfaceShellScope?.rootRef.current ?? labelCanvas));
    } catch {}
    setSelectionBounds(parseDagSelectionUnionBoundsScreen(session.selectionUnionBoundsScreenJson()));
    setMarquee(computeDagMarqueeOverlay(session.selectionPreviewPointsJson(), session.selectionPreviewCrossing(), session.selectionPreviewMethod?.() ?? "rectangle"));
    try {
      const nextSliderJson = session.sliderOverlayStateJson();
      setSliderStateJson((prev) => (prev === nextSliderJson ? prev : nextSliderJson));
    } catch {}
    setOverlaySize((prev) => (prev.w === rect.width && prev.h === rect.height ? prev : { w: rect.width, h: rect.height }));
    try {
      container.setAttribute("data-viewport-camera-json", JSON.stringify(session.viewport()));
      container.setAttribute("data-session-selection-json", JSON.stringify(session.selectedNodeIds()));
    } catch {}
  }, [wasmGraphSurfaceShellScope]);

  const replyTimerRef = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(replyTimerRef.current), []);
  const syncSceneRef = useRef(syncScene);
  syncSceneRef.current = syncScene;
  useEffect(() => {
    try {
      syncScene();
      paintOverlays();
    } catch (error) {
      console.error("[os-shell] the node graph engine refused a scene", error);
    }
  }, [syncScene, paintOverlays]);

  const onCanvasResize = useCallback(() => {
    const rect = containerRef.current?.getBoundingClientRect();
    if (rect && openingGraphCameraV1(sceneRef.current.viewport, sceneRef.current.nodes, rect.width, rect.height) && followingGraphCameraV1(framedRef.current, shownCamera(), sceneRef.current.nodes, rect.width, rect.height)) syncSceneRef.current();
    paintOverlays();
  }, [paintOverlays]);

  const onSessionReady = useCallback(
    (session: WasmCanvasSession) => {
      sessionRef.current = session as FrameworkGraphSession;
      framedRef.current = DEFAULT_NODE_GRAPH_VIEWPORT;
      syncOptionalGraphCanvasTheme(sessionRef.current, wasmGraphSurfaceShellScope?.rootRef.current ?? undefined);
      try {
        syncSceneRef.current();
        paintOverlays();
      } catch (error) {
        console.error("[os-shell] the node graph engine refused a scene", error);
      }
    },
    [paintOverlays, wasmGraphSurfaceShellScope],
  );

  useCanvasAppearanceSync(
    () => {
      labelPalette.current = null;
      syncOptionalGraphCanvasTheme(sessionRef.current, wasmGraphSurfaceShellScope?.rootRef.current ?? undefined);
      try {
        sessionRef.current?.renderFrame();
      } catch {}
      paintOverlays();
    },
    true,
    wasmGraphSurfaceShellScope?.rootRef.current ?? undefined,
  );

  const [wasmSession, setWasmSession] = useState<FrameworkGraphSession | null>(null);

  useEffect(() => {
    let cancelled = false;
    void createGraphSession().then((session) => {
      if (!cancelled) setWasmSession(session as FrameworkGraphSession);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!windowInstanceId) return;
    return registerIntroductionSurfaceResolver(windowElementId(windowInstanceId), dagIntroductionResolver(sessionRef, containerRef));
  }, [windowInstanceId]);

  const sessionFactory = useCallback(() => {
    if (wasmSession) return wasmSession;
    return {
      attachCanvas: async () => undefined,
      setSize: () => {},
      renderFrame: () => {},
      syncFromSceneJson: () => {},
      syncFromScenePack: () => {},
      setCanvasThemeJson: () => {},
      pointerDownScreen: () => {},
      pointerMoveScreen: () => {},
      pointerUpScreen: () => {},
      pointerCancelScreen: () => {},
      wheelScreen: () => {},
      labelOverlayPaintStateJson: () => '{"labels":[]}',
      sliderOverlayStateJson: () => "{}",
      selectionUnionBoundsScreenJson: () => "{}",
      selectionPreviewPointsJson: () => "[]",
      selectionPreviewCrossing: () => false,
      selectionPreviewMethod: () => "rectangle",
      selectedNodeIds: () => [],
      hoveredNodeId: () => null,
      hoveredChannelJson: () => '{"channel":null,"refusal":null}',
      syncInteraction: () => {},
      viewport: () => sceneRef.current.viewport ?? DEFAULT_NODE_GRAPH_VIEWPORT,
      pickTargetsAtScreenJson: () => "[]",
      setHover: () => {},
      setHoverChannel: () => {},
      alignSelection: () => {},
      takeGraphEditsJson: () => '{"operations":[]}',
      takePendingOpenInstanceId: () => null,
    } satisfies FrameworkGraphSession;
  }, [wasmSession]);

  const emitInteractionState = useCallback(() => {
    const session = sessionRef.current;
    if (!session) return;
    try {
      const nodeIds = session.selectedNodeIds();
      selectionReplies.published(nodeIds);
      clearTimeout(replyTimerRef.current);
      if (selectionReplies.waits()) replyTimerRef.current = setTimeout(() => {
        if (!selectionReplies.waits() || sessionRef.current !== session) return;
        syncSceneRef.current();
        paintOverlays();
      }, SELECTION_REPLY_MAXIMUM_MS);
      publishNodeGraphSelection(dispatch, sceneRef.current.interactionDomain, { nodeIds });
      const openId = session.takePendingOpenInstanceId?.();
      if (openId) dispatch("openInstance", { instanceId: openId });
    } catch {}
    paintOverlays();
  }, [dispatch, paintOverlays, selectionReplies]);
  return { sessionRef, paintOverlays, onCanvasResize, emitInteractionState, dispatch, containerRef, sceneRef, windowInstanceId, mapContextMenu, shellContextMenuFallback, setContextMenu, sessionFactory, onSessionReady, labelCanvasRef, selectionBounds, marquee, gestureRecognizer, pinchLogScaleRef, sliderStateJson, overlaySize, sliderLane, contextMenuTitleLabel, contextMenu };
}

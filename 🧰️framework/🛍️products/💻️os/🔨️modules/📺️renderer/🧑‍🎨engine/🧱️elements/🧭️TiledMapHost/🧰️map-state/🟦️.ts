/** 🧰️ TiledMapHost state: the scene, shell scope and window instance, the container, canvas, renderer and popup refs, the marquee and context menu state, the labels, the parsed overlay index and hovered feature, the dispatchers and the camera, hit-query and container-size helpers. */
import { surfaceActionArgs } from "../../🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import { useCallback, useContext, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { useLabel, useShellScopeOptional, screenRectFromPoints, type SelectionMarqueeCoverage, type SelectionMarqueePoint, type SelectionMarqueeMethod } from "@semio-tech/ui-react";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
// 🐢️ Direct element-to-element imports — `World3dHost`/`🟦️Interpreter` already landed in a prior batch.
import { useMapContextMenuSpecs, useShellContextMenuFallback, type SurfaceContextMenuResult } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { useKeptViewV1 } from "../../💾️kept-view/🟦️.ts";
import { useViewSignsV1 } from "../../📚️DocumentLibrary/🧭️session/🪟️activity/🫀️view-signs/🟦️.ts";
import { useWindowUtilityV1 } from "../../🚦️input-order/🖱️viewport/window-utility.ts";
import { isKeptMapCameraV1, mapToolForUtility, parseMapEditing } from "../📐️map-parsing/🟦️.ts";
import { WindowInstanceIdContext } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { EMPTY_MAP_OVERLAY_INDEX, getTiledMapCameraLimits, type MapCamera, type MapHoveredFeature, type MapLayerIds, parseMapHoveredFeature, parseMapLayerIds, parseMapOverlayIndex } from "../📐️map-parsing/🟦️.ts";
import { EMPTY_MAP_TILE_STATUS, MapRenderer } from "../🖼️map-renderer/🟦️.ts";
import type { MapEditingControl } from "../🛠️map-editing/🟦️.tsx";

// #region TiledMapHost
/** 🧰️ Holds the refs, state, labels, parsed lanes and helper callbacks of the map window. */
export function useMapState({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const scene = node.tiledMap;
  const shellScope = useShellScopeOptional();
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const rendererRef = useRef<MapRenderer | null>(null);
  const panningRef = useRef(false);
  const userAdjustedCameraRef = useRef(false);
  const popupRef = useRef<HTMLDivElement>(null);
  const editingRef = useRef<MapEditingControl | null>(null);
  const frameListenersRef = useRef(new Set<() => void>());
  const [marqueeOverlay, setMarqueeOverlay] = useState<
    { coverage: SelectionMarqueeCoverage; shape: "rect"; rect: { x: number; y: number; width: number; height: number } } | { coverage: SelectionMarqueeCoverage; shape: "polygon"; points: readonly SelectionMarqueePoint[] } | null
  >(null);
  const [movePreview, setMovePreview] = useState<{ points: readonly (readonly [number, number])[]; holes: readonly (readonly (readonly [number, number])[])[]; offset: SelectionMarqueePoint } | null>(null);
  const [tileStatus, setTileStatus] = useState(EMPTY_MAP_TILE_STATUS);
  const [contextMenu, setContextMenu] = useState<(SurfaceContextMenuResult & { readonly position: { x: number; y: number } }) | null>(null);
  const contextMenuTitleLabel = useLabel(contextMenu?.titleKey ?? "ui.surfaceContextMenu.map");
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const sourceAvailableLabel = useLabel("ui.host.sourceAvailable");

  const overlayIndex = useMemo(() => (scene ? parseMapOverlayIndex(scene.mapDescriptorJson) : EMPTY_MAP_OVERLAY_INDEX), [scene?.mapDescriptorJson]);
  const hoveredFeature = useMemo(() => (scene ? parseMapHoveredFeature(scene.hoverJson) : null), [scene?.hoverJson]);
  const popupFeature = useMemo(() => (hoveredFeature && overlayIndex.layers.some((layer) => layer.granularity === hoveredFeature.kind && layer.geometry === "point") ? hoveredFeature : null), [hoveredFeature, overlayIndex]);
  const published = useMemo(() => parseMapEditing(scene?.mapDescriptorJson ?? "{}"), [scene?.mapDescriptorJson]);
  const sceneUtility = published.tool === "select" && scene?.selectionMethod === "lasso" ? "selectLasso" : published.tool;
  const readUtility = useWindowUtilityV1(containerRef, node.surfaceId, sceneUtility, "select");
  const utility = readUtility();
  const editing = useMemo(() => ({ tool: mapToolForUtility(utility), snap: published.snap }), [utility, published.snap]);
  const selectionMethod: SelectionMarqueeMethod = utility === "selectLasso" ? "lasso" : "rectangle";

  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>) => {
      onAction({ controllerId: node.controllerId, action, args: surfaceActionArgs(node.surfaceId, args) });
    },
    [node.controllerId, node.surfaceId, onAction],
  );

  const mapTiledContextMenu = useMapContextMenuSpecs(dispatch);
  const shellContextMenuFallback = useShellContextMenuFallback();

  const applyKeptViewRef = useRef<(camera: MapCamera) => void>(() => undefined);
  const rememberView = useKeptViewV1(windowInstanceId ?? node.surfaceId, isKeptMapCameraV1, (camera) => applyKeptViewRef.current(camera));

  const dispatchCamera = useCallback(
    (camera: MapCamera) => {
      rememberView(camera, userAdjustedCameraRef.current);
      dispatch("setCamera", { camera });
    },
    [dispatch, rememberView],
  );

  useViewSignsV1(shellScope?.rootRef ?? userAdjustedCameraRef, () => {
    const camera = rendererRef.current?.readCameraFromSession();
    if (camera) onAction({ controllerId: node.controllerId, action: "setCamera", args: { surfaceId: node.surfaceId, camera }, provenance: { windowId: null, causedBy: null, origin: "tick" } } as Parameters<typeof onAction>[0]);
  });

  const clampMapZoom = useCallback((zoom: number): number => {
    const { min, max } = getTiledMapCameraLimits(rendererRef.current?.session);
    return Math.min(max, Math.max(min, zoom));
  }, []);

  const clampCamera = useCallback((next: MapCamera): MapCamera => ({ x: next.x, y: next.y, zoom: clampMapZoom(next.zoom) }), [clampMapZoom]);

  const mirrorSessionCameraToReact = useCallback(() => {
    const renderer = rendererRef.current;
    if (!renderer) return;
    const camera = renderer.readCameraFromSession();
    if (!camera) return;
    renderer.camera = camera;
    renderer.invalidate();
    dispatchCamera(camera);
  }, [dispatchCamera]);

  const clientToLocal = useCallback((clientX: number, clientY: number): SelectionMarqueePoint => {
    const rect = canvasRef.current?.getBoundingClientRect();
    if (!rect) return { x: 0, y: 0 };
    return { x: clientX - rect.left, y: clientY - rect.top };
  }, []);

  const queryFeatureHits = useCallback(
    (points: readonly SelectionMarqueePoint[], crossing: boolean): MapLayerIds => {
      const session = rendererRef.current?.session;
      if (!session) return {};
      if (selectionMethod === "lasso" && points.length >= 3) {
        return parseMapLayerIds(session.featuresInPolygonJson(JSON.stringify(points.map((point) => [point.x, point.y])), crossing));
      }
      const rect = screenRectFromPoints(points);
      if (!rect) return {};
      return parseMapLayerIds(session.featuresInRectJson(rect.x, rect.y, rect.x + rect.width, rect.y + rect.height, crossing));
    },
    [selectionMethod],
  );

  const queryHit = useCallback((point: SelectionMarqueePoint): string => rendererRef.current?.session.hitTestFeatureJson(point.x, point.y) ?? "null", []);

  const queryHitFeature = useCallback((point: SelectionMarqueePoint): MapHoveredFeature | null => parseMapHoveredFeature(queryHit(point)), [queryHit]);

  const readContainerSize = useCallback((): { w: number; h: number } => {
    const container = containerRef.current;
    return { w: Math.max(1, container?.clientWidth ?? 0), h: Math.max(1, container?.clientHeight ?? 0) };
  }, []);

  const mirrorSessionCameraToReactRef = useRef(mirrorSessionCameraToReact);
  mirrorSessionCameraToReactRef.current = mirrorSessionCameraToReact;
  const dispatchCameraRef = useRef(dispatchCamera);
  dispatchCameraRef.current = dispatchCamera;
  return { applyKeptViewRef, canvasRef, clampCamera, clientToLocal, containerRef, contextMenu, contextMenuTitleLabel, dispatch, dispatchCameraRef, editing, editingRef, emptySceneLabel, frameListenersRef, mapTiledContextMenu, marqueeOverlay, mirrorSessionCameraToReact, mirrorSessionCameraToReactRef, movePreview, node, overlayIndex, panningRef, popupFeature, popupRef, queryFeatureHits, queryHit, queryHitFeature, readContainerSize, rendererRef, rememberView, requestContextMenu, scene, selectionMethod, setContextMenu, setMarqueeOverlay, setMovePreview, setTileStatus, shellContextMenuFallback, shellScope, sourceAvailableLabel, tileStatus, userAdjustedCameraRef, windowInstanceId };
}

export type MapCore1 = ReturnType<typeof useMapState>;
// #endregion TiledMapHost

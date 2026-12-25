// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/World3dHost/component.tsx
/** 🌐️ `World3dHost` — the 3D world viewport scene host: mesh/instance parsing, point-cloud and vortex-marker
 * layers, catalogue-drop and selection-preview stores, instance chrome, the transform gumball, and the full R3F
 * `World3dHost` component mounted inside a Mode window. The component body is split into seven hooks that
 * share one typed `core` bag (`🌍️scene-lanes`, `🧭️fit-and-presence`, `🏗️brush-mesh-and-menus`,
 * `👇️hover-and-placement`, `🔀️paint-and-projection`, `🎛️marquee-and-gumball`, `👆️pointer-and-drop`); this
 * file keeps the scene-less fallback and the JSX. */
// #endregion 🧲️Header

import { focusDrawingSurfaceV1 } from "../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { Suspense, useCallback, useEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { attachTouchContextMenuV1 } from "../👆️long-press/🟦️.ts";
import { useWorld3dToolPick } from "./🎯️tool-pick/🪝️use-tool-pick/🟦️.tsx";
import { localizedLabelTextV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

// #region 🔌️Adapters
import { ContextMenuController, glassClass, IconShotFrame, SelectionMarquee, SharedBorderRow, SharedBorderRowCell, sunPositionFromAzimuthElevation, chromePanelSafeAreaStyle, useLabel, windowChromeClearedTopOffset } from "@semio-tech/ui-react";
import { toolRunTraceDataAttributes } from "./⏯️tool-run-trace/🟦️.tsx";
import { GestureBarV1 } from "../🎛️gesture-bar/🟦️.tsx";
import { world3dArmedNavigationHint, world3dEngagedEverywhere, world3dPressEngages, world3dTouchClearableV1, world3dContextPickV1 } from "./📐️working-plane/🟦️.ts";
import { World3dAnnotationOverlay, World3dAnnotationProjector, World3dScalarLegendView, World3dSectionClip, world3dModellingDataAttributes, world3dModellingStrings } from "./📏️modelling/🟦️.tsx";
import { type ComponentSceneHostProps, type InteractionTarget,
  type MergeMode
} from "@semio-tech/framework";
import { DEFAULT_LOD_GRID_FACTOR, DEFAULT_MANUAL_LOD, WorldCanvas, WorldLodBridge, WorldOrbitGated, WorldOrbitViewControls, WorldOrbitViewSnapGateProvider, WorldProjectionRig, WorldReferenceLayer, WorldVolumeLayer } from "@semio-tech/framework/infinite/world/r3f";

import { createTerrainMeasureStore, createTerrainStatusStore, WorldTerrainLayer, WorldTerrainLegend, WorldTerrainMeasurePanel, WorldTerrainStatusLine } from "../🗺️WorldTerrainLayer/🟦️.tsx";
import { parseTerrainBrushAction } from "../🗺️WorldTerrainLayer/🖌️brush/🟦️.ts";
import type { TerrainBrushSample } from "../🗺️WorldTerrainLayer/🖌️brush/👆️stroke.ts";
import { parseTerrainMovePosition, type TerrainPositionMove } from "../🗺️WorldTerrainLayer/🗺️overlays/📍️move-position.ts";
import { parseTerrainOverlayDescriptor } from "../🗺️WorldTerrainLayer/🗺️overlays/🟦️.tsx";
import { world3dMarqueeOverlayShape } from "../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { NOTE_WORLD_NAVIGATION_ACTION_ID } from "../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";

import { suggestionSubmenuTarget, withSuggestionSubmenu } from "../🎣️suggestion-submenu/🟦️.ts";
import { CanvasPresenceOverlayV1, usePresenceRuntimeKeyV1 } from "../👕️canvas-presence/🟦️.tsx";

// #endregion 🔌️Adapters

import { isTransparentWorldBackground, WORLD3D_FRAME_BOUNDS_MARGIN, world3dCameraDomJson, world3dSunDomJson } from "./🔭️scene-schema/🟦️.ts";
import { WorldAcceptedFrameDiagnostics, WorldAutoFit, WorldProjectionContentFrame } from "./🎨️mesh-render/🟦️.tsx";
import { WorldViewFit } from "./🔍️view-fit/🎥️flight.tsx";
import { BrushMeshRegistrar, SourceLayerReporter } from "./🧩️glb-surface/🟦️.tsx";
import { type SourceLayerList } from "@semio-tech/ui-react";
import { world3dLeftPressOrbits, resolveWorldContextMenuTarget, world3dContextMenuSurfaceV1, WORLD3D_SUGGESTIONS_LABELS_V1, WORLD3D_SUGGESTIONS_LONG_PRESS_V1, world3dSuggestionsAltHeld, world3dSuggestionsGestureArmed, world3dSuggestionsGestureTarget, world3dSuggestionsKeyChord, world3dSuggestionsGestureConsumesContextMenu, worldInstancePickBlocked, worldSurfaceGuestSelectionDomV1, worldSurfaceSelectionDomV1 } from "./🔗️instance-selection/🟦️.ts";
import { isWorldTransformGumballMode } from "./🧮️gumball-math/🟦️.ts";
import { WorldInstancesLayer } from "./🧱️instance-layers/🟦️.tsx";
import { worldKeyboardCameraV1, type WorldKeyboardCameraV1 } from "./⌨️keyboard/🟦️.ts";
import { createWorldGumballReadoutStore } from "./🔐️gumball-lock/🟦️.ts";
import { WorldGumballReadoutLine } from "./🔐️gumball-lock/💬️readout-line/🟦️.tsx";
import { createWorldBatchStatusStore } from "./🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import { WorldBatchStatusLine } from "./🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx";
import { WorldPointCloudLayer } from "./🧱️instance-layers/☁️point-cloud-layer/🟦️.tsx";
import { WorldVortexMarkers } from "./🧱️instance-layers/🌪️vortex-markers/🟦️.tsx";
import { CameraRefBridge, EngagementPreviewLayer, World3dNavigationHint, IntroductionWorldResolverBridge, RaycasterPickTuning, WorldAttractionLines, WorldComputeStatusPane, WorldConnectRubberBand, WorldGumballHitStamp, WorldSurfaceStatusPane, WorldVortexHitStamp, WorldVoxelPreviewBox } from "./🎯️marquee-and-bridges/🟦️.tsx";
import { CatalogueDropGhost } from "./🗂️catalogue-drop/🟦️.tsx";
import { WorldOrbitProjectionSwitchPane } from "./🪟️window-view-store/🟦️.tsx";
import { openSurfaceContextMenu } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";

import { WorldToolRunTrace } from "./🛤️tool-run-trace-lane/🟦️.tsx";

import { useWorldSceneLanes } from "./🌍️scene-lanes/🟦️.ts";
import { useWorldFitAndPresence } from "./🧭️fit-and-presence/🟦️.ts";
import { useWorldBrushMeshAndMenus } from "./🏗️brush-mesh-and-menus/🟦️.ts";
import { useWorldHoverAndPlacement } from "./👇️hover-and-placement/🟦️.ts";
import { useWorldPaintAndProjection } from "./🔀️paint-and-projection/🟦️.ts";
import { useWorldMarqueeAndGumball } from "./🎛️marquee-and-gumball/🟦️.ts";
import { useWorldPointerAndDrop, type WorldCore7 } from "./👆️pointer-and-drop/🟦️.ts";

//#region 🔖️World3dHost
//#region World3dHost
/** 🚚️ `node.world3d` arrives ASSEMBLED. Its payload fields (`instancesJson`, `vorticesJson`, … — see
 * `WORLD3D_SCENE_LANES`) no longer ride inside the surface doc's 32 KiB `UiFixedBytes` blob, which
 * cannot page and refused a 57 KB Nakagin world outright; each is published as its own retained,
 * individually paged text carrier beside the surface node and reattached by the Interpreter's
 * `PagedSurfaceView` before this host ever sees it (ticket 26/09/02 wave P). Every `*Json` field is
 * therefore still a plain string here, and the per-lane `useMemo`s below stay the incremental seam:
 * a lane whose content did not change keeps its identical string, so its parse never re-runs. The three
 * modelling lanes (`annotations`, `scalarField`, `modellingOptions`) arrive already typed (`encoding: "json"`)
 * and keep their identity by lane hash (`useStableWorld3dLane`). */
export function World3dHost(props: ComponentSceneHostProps) {
  const core = {} as WorldCore7;
  Object.assign(core, useWorldSceneLanes(props));
  Object.assign(core, useWorldFitAndPresence(core));
  Object.assign(core, useWorldBrushMeshAndMenus(core));
  Object.assign(core, useWorldHoverAndPlacement(core));
  Object.assign(core, useWorldPaintAndProjection(core));
  Object.assign(core, useWorldMarqueeAndGumball(core));
  Object.assign(core, useWorldPointerAndDrop(core));
  const { dispatchWorldCameraDebounced, holdTouchPress, activeUtility, altHeldRef, publishWorldPresenceView, annotationLayer, annotationStore, attractions, autoFitBounds, autoFitKey, autoFitUserMoved, brushMeshRevisions, brushMeshUrls, brushMode, cameraRef, cameraSeedKey, cameraState, colors, computeStatus, connectDragHoverPosition, connectDragSource, contentBounds, contextMenu, contextMenuOpenEpochRef, contextMenuTitleLabel, dismissContextMenu, dispatch, emptySceneLabel, engagementPreview, environment, externalPendingProjectionSpec, faceDragSession, fit, fitProjectionContent, frame, geometryRevisionRef, gridFactor, gridSnapEnabled, gumballDragActive, gumballLiveDispatch, gumballTransformPreviewSourceId, handleAutoFitCameraChange, handleDragActive, handleBrushPlace, handleCameraChange, handleCameraNavigate, handleComponentHover, handleConnectDragDrop, handleConnectDragHover, handleEmptyClick, handleFaceDragStart, handleInstanceClick, handleGizmoCameraChange, handleGumballDrag, handleGumballDragCancel, handleGumballDragEnd, handleGumballDragStart, handleInstancePointerMove, handlePaintAt, handlePointerDown, handlePointerMove, handlePointerUp, handleProjectionContentFrame, handleProjectionKindChange, handleReferenceHover, handleReferenceSelect, handleRegisterBrushMesh, handleSuggestionClose, handleTargetVolumeRelocate, handleTargetVolumeSelect, handleVortexHover, handleVortexPointerArm, handleVortexPointerMove, handleVortexPointerUp, handleVortexSelect, handleWorldOrbitRightPointerDown, handleWorldPick, heatmap, hostRef, hoveredVortexFullIdRef, instances, instancesGroupRef, interaction, interactionDomainId, interactionGranularity, localPresenceActor, lod, lodRef, mapWorldContextMenuSpecs, marqueeCoverage, marqueeDown, marqueeDragActive, marqueeEnd, marqueePath, marqueeStart, meshStylePalette, meshVisuals, meshes, method, modellingOptions, node, onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop, overlayRailRef, overlayRailSafeArea, paintMode, pendingProjectionSpec, pendingProjectionSpecRef, persistentSelectionMode, presenceObjectWorldPositions, presenceWindowId, previewAttractions, previewVortices, projectionContentFrameMounted, projectionFramePending, publishHoverPaint, referenceHoveredId, referenceSelectedIds, references, releaseLocalHover, requestContextMenu, scalarField, scene, sceneCamera, sectionCapHex, sectionExtent, selection, selectionMode, setContextMenu, setExternalPendingProjectionSpec, setGumballDragActive, setPendingProjectionSpec, sharedGumballTransformPreview, shellContextMenuFallback, shellScope, subElementPaint, subscribeLocalHoverRelease, suggestionFocus, suggestionMenuTitleLabel, suggestionPopupOwnsThisWindow, suggestionRows, suggestionsRightDownDispatchedAtRef, targetVolumeSelectedIds, targetVolumes, toolRunTrace, visibleSelectionPreview, volumeBrushMode, volumeGumballConfig, volumeLayersInteractive, vortices, voxelHoverOrigin, windowInstanceId, worldOrbitConstraints, worldProjectionSpec , presenceRuntimeKey } = core;

  const viewportLabel = useLabel(shellScope ? "ui.host.viewport3d" : undefined);
  const [suggestionsAnnouncement, setSuggestionsAnnouncement] = useState("");
  const [terrainFeatureName, setTerrainFeatureName] = useState<string | null>(null);
  const terrainBrush = useMemo(() => parseTerrainBrushAction(interaction.terrainBrush), [interaction.terrainBrush]);
  const handleGumballHandleHit = useCallback((kind: string | null) => {
    if (kind) hostRef.current?.setAttribute("data-gumball-handle-hit", kind);
    else hostRef.current?.removeAttribute("data-gumball-handle-hit");
  }, [hostRef]);
  const applyTerrainBrush = useCallback((samples: readonly TerrainBrushSample[]) => {
    const first = samples[0];
    if (!terrainBrush || !first) return;
    const [column, row] = first;
    dispatch(terrainBrush.action, { ...terrainBrush.arguments, column, row, ...(samples.length > 1 ? { stroke: samples } : {}) });
  }, [terrainBrush, dispatch]);
  const terrainMovePosition = terrainBrush ? undefined : parseTerrainMovePosition(interaction.terrainMovePosition);
  const terrainCapturesPrimary = terrainBrush !== undefined || terrainMovePosition !== undefined;
  const moveTerrainPosition = useCallback((move: TerrainPositionMove) => {
    if (terrainMovePosition) dispatch(terrainMovePosition, move);
  }, [terrainMovePosition, dispatch]);
  const terrainFeatures = useMemo(() => parseTerrainOverlayDescriptor(scene?.terrainJson), [scene?.terrainJson]);
  const terrainHoverLabel = scene?.terrainJson ? terrainFeatureName : null;
  const scalarLegend = heatmap.status === "applied" ? scalarField : null;
  const scalarMismatch = Boolean(scalarField) && heatmap.status === "mismatch";
  const terrainCameraFrame = useMemo(() => scene?.cameraJson?.includes('"terrainFrame"') ? {} : null, [scene?.cameraJson]);
  const elevatedTerrainFrame = useRef<object | null>(null);
  const reportSourceLayers = useCallback(
    (token: string, list: SourceLayerList, bounds: number[]) => {
      void props.onAction({ controllerId: node.controllerId, action: "registerSourceLayers", args: { surfaceId: node.surfaceId, windowId: windowInstanceId ?? node.surfaceId, token, layers: list.layers, truncated: list.truncated, bounds } });
    },
    [node.controllerId, node.surfaceId, props.onAction, windowInstanceId],
  );
  const { adoptViewportCamera, cameraNavigating, relocateDragActive } = core;
  const elevateTerrainFrame = useCallback((elevation: number) => {
    if (!terrainCameraFrame || elevatedTerrainFrame.current === terrainCameraFrame || autoFitUserMoved || cameraNavigating) return;
    elevatedTerrainFrame.current = terrainCameraFrame;
    const offset = elevation - cameraState.target[2];
    if (offset <= 0) return;
    const [px, py, pz] = cameraState.position;
    const [tx, ty, tz] = cameraState.target;
    adoptViewportCamera({ ...cameraState, position: [px, py, pz + offset], target: [tx, ty, tz + offset] }, true);
  }, [adoptViewportCamera, autoFitUserMoved, cameraNavigating, cameraState, terrainCameraFrame]);
  const [batchStatusStore] = useState(createWorldBatchStatusStore);
  const [gumballReadoutStore] = useState(createWorldGumballReadoutStore);
  const lastPickedGranularityRef = useRef<string | null>(null);
  const [terrainStatusStore] = useState(createTerrainStatusStore);
  const [terrainMeasureStore] = useState(createTerrainMeasureStore);
  const terrainMeasure = interaction.activeUtility === "terrainMeasure" ? terrainMeasureStore : undefined;
  const suggestionsLocale = typeof document !== "undefined" && document.documentElement.lang !== "" ? document.documentElement.lang : "en";
  const openSuggestionsAt = (x: number, y: number): void => {
    const fullId = world3dSuggestionsGestureTarget(hoveredVortexFullIdRef.current);
    if (fullId === null) {
      setSuggestionsAnnouncement(localizedLabelTextV1(WORLD3D_SUGGESTIONS_LABELS_V1.noTarget, suggestionsLocale));
      return;
    }
    setSuggestionsAnnouncement("");
    dispatch("openVortexSuggestions", { fullId, x, y, windowId: windowInstanceId ?? undefined });
  };
  const openSuggestionsAtRef = useRef(openSuggestionsAt);
  openSuggestionsAtRef.current = openSuggestionsAt;
  const toolPick = useWorld3dToolPick({ request: selection.toolPick, instances, meshes, cameraRef, hostRef, dispatch, surfaceId: node.surfaceId, locale: suggestionsLocale });
  const claimTouchPressRef = useRef((_x: number, _y: number): boolean => false);
  claimTouchPressRef.current = (x, y) => {
    if (selection.interactive === false || terrainCapturesPrimary) return true;
    if (requestContextMenu && world3dSuggestionsGestureTarget(hoveredVortexFullIdRef.current) === null) return false;
    openSuggestionsAtRef.current(x, y);
    return true;
  };
  const holdTouchPressRef = useRef(holdTouchPress);
  holdTouchPressRef.current = () => {
    toolPick.cancel();
    holdTouchPress();
  };
  const hasScene = Boolean(scene);
  useEffect(() => hostRef.current ? attachTouchContextMenuV1(hostRef.current, { ...WORLD3D_SUGGESTIONS_LONG_PRESS_V1, claim: (x, y) => claimTouchPressRef.current(x, y), held: () => holdTouchPressRef.current() }) : undefined, [hasScene, hostRef]);

  if (!scene) return <div className="semio-world-3d-empty">{emptySceneLabel}</div>;

  return (
    <div
      ref={hostRef}
      className="semio-world-3d-host relative h-full min-h-0 w-full touch-none overflow-hidden"
      data-surface-id={node.surfaceId}
      data-window-instance-id={windowInstanceId || undefined}
      data-drawing-surface=""
      data-engagement-viewport=""
      onPointerDownCapture={(event) => focusDrawingSurfaceV1(event.currentTarget)}
      data-selection-json={JSON.stringify(worldSurfaceSelectionDomV1(selection, interaction))}
      data-guest-selection-json={JSON.stringify(worldSurfaceGuestSelectionDomV1(scene.selectionJson))}
      data-orbit-view-gizmo=""
      data-meshes-json={scene.meshesJson ?? undefined}
      data-world-geometry-revision={geometryRevisionRef.current.revision}
      data-instances-json={scene.instancesJson ?? undefined}
      data-target-volumes-json={scene.targetVolumesJson ?? undefined}
      data-engagement-preview-json={scene.engagementPreviewJson ?? undefined}
      data-camera-json={world3dCameraDomJson(sceneCamera)}
      data-viewport-camera-json={world3dCameraDomJson(cameraState)}
      data-vortices-json={scene.vorticesJson ?? undefined}
      data-suggestion-menu-json={interaction.suggestionMenu ? JSON.stringify(interaction.suggestionMenu) : ""}
      data-suggestion-focus={suggestionFocus === null ? undefined : String(suggestionFocus)}
      data-interaction-json={JSON.stringify(interaction)}
      data-status-json={scene.statusJson ?? undefined}
      data-sun-json={world3dSunDomJson(environment)}
      {...world3dModellingDataAttributes({ pickFilter: modellingOptions?.pickFilter, section: modellingOptions?.section, scalarField, scalarStatus: heatmap.status, annotationCount: annotationLayer?.items.length })}
      {...toolRunTraceDataAttributes(toolRunTrace.store)}
      onContextMenu={(event) => {
        const alt = world3dSuggestionsAltHeld(event.altKey, altHeldRef.current);
        const brushArmed = Boolean(brushMode && hoveredVortexFullIdRef.current);
        if (world3dSuggestionsGestureConsumesContextMenu(alt) || brushArmed) {
          event.preventDefault();
          event.stopPropagation();
          if (performance.now() - suggestionsRightDownDispatchedAtRef.current < 80) return;
          if (world3dSuggestionsGestureArmed(alt, hoveredVortexFullIdRef.current) || brushArmed) {
            dispatch("openVortexSuggestions", { fullId: hoveredVortexFullIdRef.current, x: event.clientX, y: event.clientY, windowId: windowInstanceId ?? undefined });
          }
          return;
        }
        if (!requestContextMenu) return;
        const pointed = world3dContextPickV1(event, { domainId: interactionDomainId, granularity: interactionGranularity, selection, instances, meshes, rect: event.currentTarget.getBoundingClientRect(), camera: cameraRef.current });
        const target = pointed.id ? { kind: "object" as const, id: pointed.id } : resolveWorldContextMenuTarget(interaction, selection);
        event.preventDefault();
        event.stopPropagation();
        const epoch = contextMenuOpenEpochRef.current + 1;
        contextMenuOpenEpochRef.current = epoch;
        setContextMenu(null);
        void (async () => {
          if (pointed.pick) await dispatch(pointed.pick.action, { ...pointed.pick.args });
          if (contextMenuOpenEpochRef.current !== epoch) return;
          const surface = world3dContextMenuSurfaceV1(target, pointed.pick ? { ids: [pointed.id!] } : selection);
          const suggest = { target: null as string | null };
          const menu = await openSurfaceContextMenu(
            requestContextMenu,
            {
              menu: { id: "world3d", args: null },
              surface: { surfaceId: node.surfaceId, kind: "world3d", hits: [...surface.hits], selection: surface.selection.map((group) => ({ domain: group.domain, ids: [...group.ids] })) },
              windowInstanceId: windowInstanceId ?? undefined,
              point: { x: event.clientX, y: event.clientY },
            },
            (specs) => {
              suggest.target = suggestionSubmenuTarget(specs);
              return mapWorldContextMenuSpecs(specs);
            },
            shellContextMenuFallback,
          );
          if (contextMenuOpenEpochRef.current !== epoch) return;
          setContextMenu({ x: event.clientX, y: event.clientY, ...menu, suggestTarget: suggest.target });
        })();
      }}
      tabIndex={0}
      role="group"
      aria-label={viewportLabel}
      aria-description={localizedLabelTextV1(WORLD3D_SUGGESTIONS_LABELS_V1.hint, suggestionsLocale)}
      aria-keyshortcuts="ContextMenu Shift+F10 ArrowLeft ArrowRight ArrowUp ArrowDown Shift+ArrowLeft Shift+ArrowRight Shift+ArrowUp Shift+ArrowDown + -"
      onKeyDown={(event) => {
        if (event.target === event.currentTarget && !event.ctrlKey && !event.metaKey && !event.altKey && !event.defaultPrevented) {
          const moved = worldKeyboardCameraV1(cameraState as WorldKeyboardCameraV1, event.key, event.shiftKey);
          if (moved) {
            event.preventDefault();
            event.stopPropagation();
            const next = { ...cameraState, ...moved };
            adoptViewportCamera(next, true);
            dispatchWorldCameraDebounced(next);
            return;
          }
        }
        if (!world3dSuggestionsKeyChord(event.nativeEvent)) return;
        const rect = event.currentTarget.getBoundingClientRect();
        const centre = { clientX: rect.left + rect.width / 2, clientY: rect.top + rect.height / 2 };
        event.preventDefault();
        event.stopPropagation();
        if (requestContextMenu && world3dSuggestionsGestureTarget(hoveredVortexFullIdRef.current) === null) event.currentTarget.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 0, ...centre }));
        else openSuggestionsAt(centre.clientX, centre.clientY);
      }}
      onPointerDown={(event) => { if (selection.interactive !== false && !terrainCapturesPrimary) { if (event.isPrimary === false) toolPick.cancel(); handlePointerDown(event, () => toolPick.down(event)); } }}
      onPointerMove={(event) => { if (selection.interactive !== false && !terrainCapturesPrimary) { toolPick.move(event); handlePointerMove(event); } }}
      onPointerUp={(event) => { if (selection.interactive !== false) { toolPick.up(event); handlePointerUp(event); } }}
      onPointerCancel={(event) => { if (selection.interactive !== false) { toolPick.up(event); handlePointerUp(event); } }}
      onDoubleClick={() => { if (selection.doubleClickAction && (lastPickedGranularityRef.current === "edge" || lastPickedGranularityRef.current === "face")) void dispatch(selection.doubleClickAction); }}
      onPointerLeave={() => { toolPick.leave(); setTerrainFeatureName(null); releaseLocalHover(); publishWorldPresenceView(null); }}
      onDragEnter={onCatalogueDragEnter}
      onDragLeave={onCatalogueDragLeave}
      onDragOver={onCatalogueDragOver}
      onDrop={onCatalogueDrop}
    >
      <span role="status" aria-live="polite" className="sr-only">{suggestionsAnnouncement}</span>
      <span role="status" aria-live="polite" data-slot="tool-pick-refusal" className={toolPick.refusal ? "pointer-events-none absolute inset-x-2 top-2 z-50 bg-background/90 px-2 py-1 text-sm text-foreground" : "sr-only"}>{toolPick.refusal}</span>
      <WorldBatchStatusLine store={batchStatusStore} locale={suggestionsLocale} />
      <WorldGumballReadoutLine store={gumballReadoutStore} locale={suggestionsLocale} />
      <WorldTerrainStatusLine store={terrainStatusStore} locale={shellScope?.i18n.language ?? suggestionsLocale} />
      <WorldTerrainLegend terrainJson={scene?.terrainJson} locale={shellScope?.i18n.language ?? suggestionsLocale} />
      {terrainMeasure ? <WorldTerrainMeasurePanel terrainJson={scene?.terrainJson} store={terrainMeasure} locale={shellScope?.i18n.language ?? suggestionsLocale} /> : null}
      <WorldCanvas
        className="h-full w-full"
        cameraUp={(cameraState.up as [number, number, number] | undefined) ?? [0, 0, 1]}
        cameraFov={cameraState.fov}
        background={environment && !isTransparentWorldBackground(environment.background) ? environment.background : undefined}
        gl={environment && isTransparentWorldBackground(environment.background) ? { antialias: true, alpha: true, stencil: true } : undefined}
        shadows={environment?.shadow?.enabled === true ? true : undefined}
        onPointerMissed={terrainCapturesPrimary || selection.interactive === false ? undefined : handleEmptyClick}
        overlay={
          <>
            {frame ? <IconShotFrame width={frame.width} height={frame.height} shape={frame.shape === "ellipse" ? "ellipse" : "rectangle"} badge={frame.badge !== false} background={frame.background} /> : null}
            {annotationLayer ? <World3dAnnotationOverlay layer={annotationLayer} store={annotationStore} locale={shellScope?.i18n.language} /> : null}
            {terrainFeatures.overlays ? (
              <ul className="sr-only" data-slot="terrain-feature-list">
                {(["positions", "routes", "regions"] as const).flatMap((kind) => terrainFeatures.overlays![kind].map((feature) => <li key={`${kind}:${feature.id}`}>{feature.name}</li>))}
              </ul>
            ) : null}
            {terrainFeatures.attribution || terrainHoverLabel || scalarLegend || scalarMismatch ? (
              <SharedBorderRow
                orientation="vertical"
                data-world-lower-overlay-rail=""
                overlay="chip"
                className="pointer-events-none absolute left-single z-40 max-w-[calc(100%_-_2*var(--spacing-single))] text-xs"
                style={{ bottom: "calc(var(--window-frame-bottom-clearance, 0px) + var(--spacing-single))" }}
              >
                {scalarLegend ? (
                  <SharedBorderRowCell><World3dScalarLegendView field={scalarLegend} locale={shellScope?.i18n.language} /></SharedBorderRowCell>
                ) : scalarMismatch ? (
                  <SharedBorderRowCell role="status" data-slot="world-scalar-field-mismatch">
                    {world3dModellingStrings(shellScope?.i18n.language).mismatch}
                  </SharedBorderRowCell>
                ) : null}
                {terrainHoverLabel ? <SharedBorderRowCell>{terrainHoverLabel}</SharedBorderRowCell> : null}
                {terrainFeatures.attribution ? (
                  <SharedBorderRowCell className="p-0">
                    <a className="pointer-events-auto block w-full px-single py-1 underline focus-visible:outline focus-visible:-outline-offset-2" href={terrainFeatures.attribution.url} target="_blank" rel="noopener noreferrer">{terrainFeatures.attribution.label}</a>
                  </SharedBorderRowCell>
                ) : null}
              </SharedBorderRow>
            ) : null}
            <WorldOrbitProjectionSwitchPane spec={worldProjectionSpec} onSpecChange={handleProjectionKindChange} windowElementSegment={windowInstanceId ?? node.surfaceId} />
            <div
              ref={overlayRailRef}
              data-slot="world-view-overlay-rail"
              data-safe-area-block={overlayRailSafeArea.blockPx || undefined}
              data-safe-area-inline={overlayRailSafeArea.inlinePx || undefined}
              className="pointer-events-none absolute z-40 flex flex-col items-end gap-single"
              style={chromePanelSafeAreaStyle("top-right", overlayRailSafeArea, { block: windowChromeClearedTopOffset })}
            >
              <WorldSurfaceStatusPane visuals={meshVisuals} locale={shellScope?.i18n.language} glassClass={glassClass} />
              <WorldComputeStatusPane status={computeStatus} glassClass={glassClass} locale={shellScope?.i18n.language} onCancel={() => dispatch(computeStatus.cancelAction, computeStatus.cancelArgs)} />
            </div>
            {world3dEngagedEverywhere(selection) ? (
              <div className="pointer-events-none absolute left-single z-40" style={{ bottom: "calc(var(--window-frame-bottom-clearance, 0px) + 4 * var(--chip-row-height))" }}>
                <World3dNavigationHint text={world3dArmedNavigationHint(shellScope?.i18n.language)} camera={cameraState} className={`${glassClass} max-w-xs px-single py-1 text-left text-xs`} />
              </div>
            ) : null}
            <CanvasPresenceOverlayV1
              runtimeKey={presenceRuntimeKey}
              windowId={presenceWindowId}
              space="world"
              myActor={localPresenceActor ?? ""}
              locale={shellScope?.i18n.language}
              localOrbit={{
                position: cameraState.position as [number, number, number],
                target: cameraState.target as [number, number, number],
                up: (cameraState.up as [number, number, number] | undefined) ?? [0, 0, 1],
                fov: cameraState.fov ?? 45,
              }}
              localSizePx={hostRef.current ? [hostRef.current.clientWidth, hostRef.current.clientHeight] : [1, 1]}
              objectWorldPositions={presenceObjectWorldPositions}
              scenePath={`world/${presenceWindowId}`}
              domain={interactionDomainId}
              domainWideMarks
              selectedIds={selection.ids}
            />
          </>
        }
      >
        <WorldOrbitViewSnapGateProvider>
          <WorldProjectionRig spec={worldProjectionSpec} state={cameraState} seedKey={cameraSeedKey} pendingSpec={pendingProjectionSpec} />
          {projectionContentFrameMounted ? (
            <WorldProjectionContentFrame
              enabled={fitProjectionContent || projectionFramePending}
              spec={pendingProjectionSpecRef.current ?? worldProjectionSpec}
              bounds={contentBounds}
              fov={cameraState.fov}
              onFramed={handleProjectionContentFrame}
            />
          ) : null}
          <WorldOrbitGated
            controlsGate={marqueeDown || gumballDragActive || handleDragActive || relocateDragActive || connectDragSource !== null || faceDragSession !== null}
            reservePrimaryTouch={terrainCapturesPrimary}
            onCamera={handleCameraChange}
            onCameraNavigate={handleCameraNavigate}
            zoom={cameraState.zoom}
            projection={cameraState.explicitProjection ? cameraState.projection : undefined}
            constraints={worldOrbitConstraints}
            onRightPointerDown={handleWorldOrbitRightPointerDown}
            onLeftPointerDown={(event) => world3dLeftPressOrbits(event, { activeUtility: interaction.activeUtility, paintMode, engagementSessionActive: world3dEngagedEverywhere(selection) || (!!hostRef.current && !!cameraRef.current && world3dPressEngages(event, selection, instances, meshes, hostRef.current.getBoundingClientRect(), cameraRef.current)) })}
            onNavigationGestures={(gestures) => dispatch(NOTE_WORLD_NAVIGATION_ACTION_ID, { windowId: windowInstanceId ?? node.surfaceId, gestures })}
          />
          <WorldOrbitViewControls
            projectionSpec={worldProjectionSpec}
            externalPendingSpec={externalPendingProjectionSpec}
            onExternalPendingSpecClear={() => setExternalPendingProjectionSpec(null)}
            onCameraChange={handleGizmoCameraChange}
            onPendingSpecChange={setPendingProjectionSpec}
          />
          <WorldLodBridge
            lodRef={lodRef}
            distanceReference={100}
            gridFactor={lod.gridFactor ?? DEFAULT_LOD_GRID_FACTOR}
            gridSnapEnabled={lod.gridSnapEnabled ?? false}
            showLodGrid={lod.showLodGrid ?? true}
            automaticLod={lod.automaticLod ?? true}
            depthVariableLod={lod.depthVariableLod ?? false}
            manualLod={lod.manualLod ?? DEFAULT_MANUAL_LOD}
            gridDatum={[0, 0, 0]}
          >
            <WorldAcceptedFrameDiagnostics
              surfaceId={node.surfaceId}
              windowInstanceId={windowInstanceId}
              projection={worldProjectionSpec}
              cameraTarget={cameraState.target as [number, number, number]}
              contentBounds={contentBounds}
              references={references}
              lod={lod}
            />
            <ambientLight color={environment?.ambient?.color ?? "#ffffff"} intensity={environment?.ambient?.intensity ?? 1.15} />
            {environment?.sun?.enabled === true ? (
              <directionalLight
                color={environment.sun?.color ?? "#ffffff"}
                intensity={environment.sun?.intensity ?? 0.85}
                position={sunPositionFromAzimuthElevation(environment.sun?.azimuth ?? 45, environment.sun?.elevation ?? 35)}
                castShadow={environment.shadow?.enabled === true}
              />
            ) : (
              <>
                <hemisphereLight color="#ffffff" groundColor="#9aa0ab" intensity={1.35} position={[0, 0, 1]} />
                <directionalLight position={[12, 18, 10]} intensity={2.4} />
                <directionalLight position={[-14, -10, 6]} intensity={1.2} />
                <directionalLight position={[0, 0, -16]} intensity={0.75} />
              </>
            )}
            {fit?.enabled ? (
              <WorldAutoFit
                groupRef={instancesGroupRef}
                fitKey={autoFitKey}
                padding={fit.padding ?? WORLD3D_FRAME_BOUNDS_MARGIN}
                camera={cameraState}
                bounds={autoFitBounds}
                userMoved={autoFitUserMoved}
                onFitted={handleAutoFitCameraChange}
              />
            ) : null}
            <CameraRefBridge cameraRef={cameraRef} />
            <WorldViewFit hostRef={hostRef} groupRef={instancesGroupRef} instances={instances} meshes={meshes} selectedIds={selection.ids ?? []} camera={cameraState} onFitted={handleCameraChange} />
            <RaycasterPickTuning />
            <WorldVortexHitStamp vortices={previewVortices} hostRef={hostRef} />
            <WorldGumballHitStamp target={selection.gumballTarget} active={Boolean(selection.gumballActive) && isWorldTransformGumballMode(selection.transformMode)} hostRef={hostRef} />
            {windowInstanceId ? (
              <IntroductionWorldResolverBridge windowInstanceId={windowInstanceId} vortices={vortices} instances={instances} attractions={attractions} />
            ) : null}
            {brushMeshUrls.map((url) => (
              <Suspense key={url} fallback={null}>
                <BrushMeshRegistrar url={url} revision={brushMeshRevisions.generation + (brushMeshRevisions.urls[url] ?? 0)} onRegister={handleRegisterBrushMesh} />
              </Suspense>
            ))}
            <WorldTerrainLayer terrainJson={scene?.terrainJson} statusStore={terrainStatusStore} measure={terrainMeasure} cameraPosition={cameraState.position} cameraTarget={cameraState.target} onFeatureHover={setTerrainFeatureName} onOriginElevation={terrainCameraFrame ? elevateTerrainFrame : undefined} brush={terrainBrush && { radius: terrainBrush.arguments.radius, key: JSON.stringify(terrainBrush) }} onElevationStroke={applyTerrainBrush} movePosition={terrainMovePosition} onPositionMoved={moveTerrainPosition} />
            <WorldPointCloudLayer pointsJson={scene?.pointsJson} />
            {meshes.map((mesh) =>
              mesh.url && mesh.layersToken ? (
                <Suspense key={mesh.layersToken} fallback={null}>
                  <SourceLayerReporter url={mesh.url} token={mesh.layersToken} onReport={reportSourceLayers} />
                </Suspense>
              ) : null,
            )}
            <group ref={instancesGroupRef}>
              <WorldInstancesLayer
                meshVisuals={meshVisuals}
                instances={instances}
                meshes={meshes}
                selection={selection}
                persistentSelectionMode={persistentSelectionMode}
                palette={meshStylePalette}
                projectionSpec={worldProjectionSpec}
                onInstancePointerDown={handleInstanceClick}
                onInstancePointerMove={handleInstancePointerMove}
                windowInstanceId={windowInstanceId}
                interactionDomainId={interactionDomainId}
                onLocalHoverRelease={subscribeLocalHoverRelease}
                onHoverPaint={publishHoverPaint}
                onWorldPick={(args) => {
                  lastPickedGranularityRef.current = args.granularity;
                  handleWorldPick(args);
                }}
                onComponentHover={handleComponentHover}
                onPaintAt={paintMode ? handlePaintAt : undefined}
                gumballDragActive={gumballDragActive}
                controllerId={node.controllerId}
                gumballPreviewSourceId={gumballTransformPreviewSourceId}
                sharedGumballPreview={sharedGumballTransformPreview}
                onGumballDraggingChanged={setGumballDragActive}
                onGumballHandleHit={handleGumballHandleHit}
                onGumballReadout={gumballReadoutStore.publish}
                gumballLiveDispatch={gumballLiveDispatch}
                onGumballDragStart={handleGumballDragStart}
                onGumballDrag={handleGumballDrag}
                onGumballDragEnd={handleGumballDragEnd}
                onGumballDragCancel={handleGumballDragCancel}
                onFaceDragStart={handleFaceDragStart}
                mergedComponentIds={visibleSelectionPreview.mergedComponentIds}
                mergedInstanceIds={visibleSelectionPreview.mergedInstanceIds}
                mergedComponentTargets={visibleSelectionPreview.mergedComponentTargets}
                blockPick={relocateDragActive || worldInstancePickBlocked(activeUtility)}
                environment={environment}
                subElementPaint={subElementPaint}
                onBatchStatus={batchStatusStore.publish}
              />
            </group>
            {annotationLayer ? <World3dAnnotationProjector layer={annotationLayer} store={annotationStore} /> : null}
            {modellingOptions?.section ? <World3dSectionClip section={modellingOptions.section} groupRef={instancesGroupRef} capHex={sectionCapHex} extent={sectionExtent} /> : null}
            <WorldVortexMarkers
              vortices={previewVortices}
              palette={meshStylePalette}
              brushMode={brushMode}
              selectionMode={selectionMode}
              connectSourceFullId={connectDragSource?.fullId}
              onHover={handleVortexHover}
              onVortexSelect={handleVortexSelect}
              onBrushPlace={handleBrushPlace}
              onVortexPointerArm={handleVortexPointerArm}
              onVortexPointerMove={handleVortexPointerMove}
              onVortexPointerUp={handleVortexPointerUp}
              onConnectDragHover={handleConnectDragHover}
              onConnectDragDrop={handleConnectDragDrop}
            />
            {connectDragSource && connectDragHoverPosition ? <WorldConnectRubberBand color={meshStylePalette.highlighted.lineColor} from={connectDragSource.position} to={connectDragHoverPosition} /> : null}
            <WorldAttractionLines color={meshStylePalette.neutral.lineColor} attractions={previewAttractions} />
            <CatalogueDropGhost controllerId={node.controllerId} hostRef={hostRef} meshVisuals={meshVisuals} palette={meshStylePalette} />
            <WorldToolRunTrace lane={scene.toolRunTrace} meshes={meshes} trace={toolRunTrace} focus={suggestionFocus} />
            {engagementPreview.length > 0 ? <EngagementPreviewLayer items={engagementPreview} color={colors.hover} /> : null}
            {toolPick.picked.length > 0 ? <EngagementPreviewLayer items={toolPick.picked} color={subElementPaint.edgeSelect} /> : null}
            {toolPick.hovered.length > 0 ? <EngagementPreviewLayer items={toolPick.hovered} color={colors.hover} /> : null}
            <WorldVolumeLayer
              volumes={targetVolumes
                .filter((volume) => !volume.hidden)
                .map((volume) => ({
                  id: volume.id,
                  origin: volume.origin as [number, number, number],
                  orientation: volume.orientation as [number, number, number, number] | undefined,
                  scale: volume.scale,
                  color: volume.color,
                  hidden: volume.hidden,
                  locked: volume.locked,
                }))}
              selectedIds={targetVolumeSelectedIds}
              interactive={volumeLayersInteractive}
              gumballConfig={volumeGumballConfig}
              relocateActive={activeUtility === "transform"}
              translationSnap={gridSnapEnabled ? gridFactor : undefined}
              onSelect={handleTargetVolumeSelect}
              onRelocate={handleTargetVolumeRelocate}
            />
            {volumeBrushMode && voxelHoverOrigin ? <WorldVoxelPreviewBox color={meshStylePalette.provisional.meshColor} origin={voxelHoverOrigin} dims={interaction.voxelDims ?? [1, 1, 1]} gridFactor={interaction.gridFactor ?? DEFAULT_LOD_GRID_FACTOR} /> : null}
            <WorldReferenceLayer
              references={references
                .filter((reference) => !reference.hidden)
                .map((reference) => ({
                  id: reference.id,
                  source: { url: reference.url, mediaKind: "image" as const },
                  origin: reference.origin as [number, number, number],
                  widthWorld: reference.widthWorld,
                  locked: reference.locked,
                  opacity: reference.opacity,
                }))}
              selectedIds={referenceSelectedIds}
              hoveredId={referenceHoveredId}
              onSelect={(id) => handleReferenceSelect(id)}
              onHover={handleReferenceHover}
            />
          </WorldLodBridge>
        </WorldOrbitViewSnapGateProvider>
      </WorldCanvas>
      {marqueeDragActive && marqueeStart && marqueeEnd && world3dMarqueeOverlayShape(method) === "polygon" ? (
        <SelectionMarquee className="z-50" coverage={marqueeCoverage} shape="polygon" points={marqueePath} />
      ) : marqueeDragActive && marqueeStart && marqueeEnd && world3dMarqueeOverlayShape(method) === "rect" ? (
          <SelectionMarquee
            className="z-50"
            coverage={marqueeCoverage}
            shape="rect"
            rect={{
              x: Math.min(marqueeStart.x, marqueeEnd.x),
              y: Math.min(marqueeStart.y, marqueeEnd.y),
              width: Math.abs(marqueeEnd.x - marqueeStart.x),
              height: Math.abs(marqueeEnd.y - marqueeStart.y),
            }}
          />
      ) : null}
      <GestureBarV1 windowId={windowInstanceId} running={selection.engagementGesture === true} cycle={selection.engagementCycle === true} clear={world3dTouchClearableV1(interaction.activeUtility, selection) ? () => void (interactionDomainId ? dispatch("clearSelection") : dispatch("worldPick", { granularity: selectionMode, id: null, merge: "replace" })) : undefined} surface={hostRef} />
      <ContextMenuController
        focusOwnerRef={hostRef}
        title={contextMenuTitleLabel}
        open={contextMenu != null && (contextMenu.items?.length ?? 0) > 0 && !suggestionPopupOwnsThisWindow}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.suggestTarget ? withSuggestionSubmenu(contextMenu.items, suggestionRows) : (contextMenu?.items ?? [])}
        onOpenChange={(open) => {
          if (!open) dismissContextMenu();
        }}
      />
      {suggestionPopupOwnsThisWindow ? (
        <ContextMenuController
          focusOwnerRef={hostRef}
          title={suggestionMenuTitleLabel}
          open
          closeOnSelect={false}
          position={{ x: interaction.suggestionMenu!.x, y: interaction.suggestionMenu!.y }}
          items={suggestionRows}
          onOpenChange={(open) => {
            if (!open) handleSuggestionClose();
          }}
        />
      ) : null}
    </div>
  );
}
//#endregion World3dHost
//#endregion 🔖️World3dHost

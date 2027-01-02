// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/World3dHost/component.tsx
/** 🌐️ `World3dHost` — the 3D world viewport scene host: mesh/instance parsing, point-cloud and vortex-marker
 * layers, catalogue-drop and selection-preview stores, instance chrome, the transform gumball, and the full R3F
 * `World3dHost` component mounted inside a Mode window. The component body is split into seven hooks that
 * share one typed `core` bag (`🌍️scene-lanes`, `🧭️fit-and-presence`, `🏗️brush-mesh-and-menus`,
 * `👇️hover-and-placement`, `🔀️paint-and-projection`, `🎛️marquee-and-gumball`, `👆️pointer-and-drop`); this
 * file keeps the scene-less fallback and the JSX. */
// #endregion 🧲️Header

import { pointerPressButtonV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { editorMenuAnchor } from "../⌨️editor-input/menu.ts";
import { captureEditorSurfaceOwner, isEditorControlTarget } from "../⌨️editor-input/🟦️.ts";
import { focusDrawingSurfaceV1 } from "../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { SelectionOutlineV1, selectionOutlineV1 } from "../📐️Canvas2dHost/🌳️outline/🟦️.tsx";
import { GpuUnavailableNotice, ShellFaultBoundary } from "../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { shellLabel } from "../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { PendingWorldMeshV1, usePendingWorldMeshV1 } from "./🧊️pending-mesh/🟦️.tsx";
import { useWorldCanvasDeviceV1 } from "./🎮️canvas-device/🟦️.ts";
import { createWorldPickGateV1 } from "./🛑️pick-gate/🟦️.ts";
import { WorldPickGateContext } from "./🛑️pick-gate/🟦️.tsx";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, useContext, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";
import { attachTouchContextMenuV1 } from "../👆️long-press/🟦️.ts";
import { useWorld3dToolPick } from "./🎯️tool-pick/🪝️use-tool-pick/🟦️.tsx";
import { localizedLabelTextV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

// #region 🔌️Adapters
import { ESCAPE_OWNING_POPUPS_V1, registerEscapeKeeperV1 } from "@semio-tech/ui/modules/window-pane-exclusivity";
import { ContextMenuController, glassClass, IconShotFrame, SelectionMarquee, SharedBorderRow, SharedBorderRowCell, sunPositionFromAzimuthElevation, chromePanelSafeAreaStyle, useLabel, windowChromeClearedTopOffset, useWindowChromeInsetVariables } from "@semio-tech/ui-react";
import { toolRunTraceDataAttributes } from "../⏯️tool-run-trace/🟦️.tsx";
import { SurfaceEmptyStateOverlayV1, surfaceEmptyStateV1 } from "../🈳️empty-state/🟦️.tsx";
import { GestureBarV1 } from "../🎛️gesture-bar/🟦️.tsx";
import { world3dArmedNavigationHint, world3dEngagedEverywhere, world3dPressEngages, world3dPressHitsModel, world3dTouchClearableV1, world3dContextPickV1 } from "./📐️working-plane/🟦️.ts";
import { World3dAnnotationOverlay, World3dAnnotationProjector, World3dScalarLegendView, World3dSectionClip, world3dModellingDataAttributes, world3dModellingStrings, world3dSectionPlane } from "./📏️modelling/🟦️.tsx";
import { createBrowserStoragePort, type ComponentSceneHostProps, type InteractionTarget,
  type MergeMode
} from "@semio-tech/framework";
import { DEFAULT_LOD_GRID_FACTOR, DEFAULT_MANUAL_LOD, WorldCanvas, WorldLodBridge, WorldOrbitGated, WorldOrbitViewControls, WorldOrbitViewSnapGateProvider, WorldProjectionRig, WorldReferenceLayer, WorldVolumeLayer } from "@semio-tech/framework/infinite/world/r3f";

import { createTerrainCompassStore, createTerrainMeasureStore, createTerrainReadoutStore, createTerrainStatusStore, useTerrainWaterV1, WorldTerrainCompass, WorldTerrainCompassFlight, WorldTerrainHud, WorldTerrainLayer, WorldTerrainLegend, WorldTerrainMeasurePanel, WorldTerrainReadoutLine, WorldTerrainStatusLine, WorldTerrainWaterControl } from "../🗺️WorldTerrainLayer/🟦️.tsx";
import { parseTerrainBrushAction } from "../🗺️WorldTerrainLayer/🖌️brush/🟦️.ts";
import { asPersonChoice } from "../🗣️Interpreter/🙋️person-choice/🟦️.ts";
import { TerrainSelectionStatus } from "../🗺️WorldTerrainLayer/🕹️selection/🟦️.tsx";
import type { TerrainBrushSample } from "../🗺️WorldTerrainLayer/🖌️brush/👆️stroke.ts";
import { parseTerrainMovePosition, type TerrainPositionMove } from "../🗺️WorldTerrainLayer/🗺️overlays/📍️move-position.ts";
import { parseTerrainOverlayDescriptor } from "../🗺️WorldTerrainLayer/🗺️overlays/🟦️.tsx";
import { world3dMarqueeOverlayShape } from "../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { NOTE_WORLD_NAVIGATION_ACTION_ID } from "../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";

import { suggestionSubmenuTarget, withSuggestionSubmenu } from "../🎣️suggestion-submenu/🟦️.ts";
import { CanvasPresenceOverlayV1, usePresenceRuntimeKeyV1 } from "../👕️canvas-presence/🟦️.tsx";
import { useSurfaceNameV1 } from "../🗣️Interpreter/🏷️surface-name/🟦️.ts";

// #endregion 🔌️Adapters

import { isTransparentWorldBackground, WORLD3D_FRAME_BOUNDS_MARGIN, world3dCameraDomJson, world3dSunDomJson, worldGridShown } from "./🔭️scene-schema/🟦️.ts";
import { useWorldShotViewportReportV1, worldShotZoomAtViewportV1 } from "./🔲️shot-frame/🟦️.ts";
import { WorldAcceptedFrameDiagnostics, WorldAutoFit, WorldProjectionContentFrame } from "./🎨️mesh-render/🟦️.tsx";
import { WorldViewFit } from "./🔍️view-fit/🎥️flight.tsx";
import { worldMenuOffersFocusV1, worldViewMenuRowsV1 } from "./🔍️view-fit/🟦️.ts";
import { parseWorldViewOptions, worldWebglAvailable } from "./🌤️view-environment/🟦️.ts";
import { WorldCanvasFaultNotice, WorldImageLight, WorldToneMapping } from "./🌤️view-environment/🟦️.tsx";
import { BrushMeshRegistrar, worldGlbProgress, resetWorldGlbCache, retainWorldGlbSource, worldGlbSourceCanCancel, openWorldGlbSource, SourceLayerReporter } from "./🧩️glb-surface/🟦️.tsx";
import { type SourceLayerList } from "@semio-tech/ui-react";
import { world3dLeftPressOrbits, resolveWorldContextMenuTarget, world3dContextMenuSurfaceV1, WORLD3D_SUGGESTIONS_LABELS_V1, WORLD3D_SUGGESTIONS_LONG_PRESS_V1, world3dSuggestionsAltHeld, world3dSuggestionsGestureArmed, world3dSuggestionsGestureTarget, world3dSuggestionsKeyChord, world3dSuggestionsGestureConsumesContextMenu, worldInstancePickBlocked, worldSurfaceGuestSelectionDomV1, worldSurfaceSelectionDomV1 } from "./🔗️instance-selection/🟦️.ts";
import { isWorldTransformGumballMode } from "./🧮️gumball-math/🟦️.ts";
import { WorldBrandContext } from "./🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { WorldInstanceCelebrationsContext } from "./🎨️mesh-render/🎊️instance-celebration/🟦️.ts";
import { retryWorldTextures, WorldInstancesLayer } from "./🧱️instance-layers/🟦️.tsx";
import { WORLD_CAMERA_KEYBOARD_HINT_V1, worldKeyboardCameraV1, type WorldKeyboardCameraV1 } from "./⌨️keyboard/🟦️.ts";
import { createWorldGumballReadoutStore } from "./🔐️gumball-lock/🟦️.ts";
import { WorldGumballReadoutLine } from "./🔐️gumball-lock/💬️readout-line/🟦️.tsx";
import { createWorldBatchStatusStore } from "./🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import { WorldBatchStatusLine } from "./🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx";
import { WorldPointCloudLayer } from "./🧱️instance-layers/☁️point-cloud-layer/🟦️.tsx";
import { WorldDrawingPlanesV1 } from "./✏️drawing-planes/🟦️.tsx";
import { mergeWorldDrawingBoundsV1, type WorldDrawingBoundsV1 } from "../../../../../../../🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🟦️.ts";
import { worldAutoFitBoundsV1 } from "./⏳️fit-arrival/🟦️.ts";
import { world3dSelectionActionArgs } from "./🖱️interaction-domain-args/🟦️.ts";
import { WorldVortexMarkers } from "./🧱️instance-layers/🌪️vortex-markers/🟦️.tsx";
import { worldMarkersWithMarqueeV1 } from "./🔗️instance-selection/🟦️.ts";
import { WORLD_MARKER_SURFACE_LABELS_V1, worldMarkersWithSurfaceDragV1 } from "./🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts";
import { useWorldMarkerSurfaceDrag } from "./🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🪝️use-surface-drag.tsx";
import { WORLD_SURFACE_BRUSH_LABELS_V1, WORLD_SURFACE_BRUSH_UTILITY_V1 } from "./🖌️surface-brush/🟦️.ts";
import { useWorldSurfaceBrush } from "./🖌️surface-brush/🪝️use-surface-brush.tsx";
import { CameraRefBridge, EngagementPreviewLayer, World3dNavigationHint, IntroductionWorldResolverBridge, RaycasterPickTuning, WorldAttractionLines, WorldComputeStatusPane, WorldConnectRubberBand, WorldGumballHitStamp, WorldSurfaceStatusPane, WorldVortexHitStamp, WorldVoxelPreviewBox } from "./🎯️marquee-and-bridges/🟦️.tsx";
import { createWorldMeshLoading } from "./⏳️mesh-loading/🟦️.ts";
import { WorldStatusRail } from "./🪟️status-rail/🟦️.tsx";
import { WorldMeshAsset, WorldMeshLoadingContext, WorldMeshLoadingPane } from "./⏳️mesh-loading/🟦️.tsx";
import { usePreviewChannel } from "../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import { CatalogueDropGhost } from "./🗂️catalogue-drop/🟦️.tsx";
import { WorldOrbitProjectionSwitchPane } from "./🪟️window-view-store/🟦️.tsx";
import { AppArgumentKeybindingsContext, useWindowSurfaceMenuV1 } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { useUiKeybindingsByControlId } from "@semio-tech/ui-react";
import { editorBindsKeyV1 } from "./⌨️keyboard/🟦️.ts";

import { WorldToolRunTrace } from "./🛤️tool-run-trace-lane/🟦️.tsx";
import { surfaceControlProps } from "../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { SurfaceControlStack } from "../🛠️ShellHelpers/🎛️surface-controls/🟦️.tsx";
import { WorldRig } from "./🎞️rig/🟦️.tsx";
import { WorldPictureRequest, type WorldPictureStatus } from "./🖼️picture/🟦️.tsx";
import { HostActivity } from "../⏳️HostActivity/🟦️.tsx";

import { useWorldSceneLanes } from "./🌍️scene-lanes/🟦️.ts";
import { useWorldFitAndPresence } from "./🧭️fit-and-presence/🟦️.ts";
import { useWorldBrushMeshAndMenus } from "./🏗️brush-mesh-and-menus/🟦️.ts";
import { useWorldHoverAndPlacement } from "./👇️hover-and-placement/🟦️.ts";
import { useWorldPaintAndProjection } from "./🔀️paint-and-projection/🟦️.ts";
import { useWorldMarqueeAndGumball } from "./🎛️marquee-and-gumball/🟦️.ts";
import { useWorldPointerAndDrop, type WorldCore7 } from "./👆️pointer-and-drop/🟦️.ts";
import { WORLD3D_TONE_MAPPING_NONE, world3dGroundDatumV1, world3dLightRigV1, world3dSceneBoundsV1, world3dSceneCastsV1 } from "./☀️lighting/🟦️.ts";
import { World3dLightingV1 } from "./☀️lighting/💡️scene/🟦️.tsx";
import { useWorldMeshOpeningV1, WorldMeshOpeningHandoverV1, worldOpeningMeshUrlsV1 } from "./⏳️mesh-loading/🛫️opening/🟦️.ts";
import { useWorld3dRenderQualityV1, World3dFrameSampler, World3dRenderQualityPane } from "./🎚️render-quality/🎛️control/🟦️.tsx";
import { world3dAmbientOcclusionRadiusV1 } from "./🌘️ambient-occlusion/🟦️.ts";
import { World3dAmbientOcclusion } from "./🌘️ambient-occlusion/🎬️scene/🟦️.tsx";
import { useStableHandlersV1 } from "./🪝️stable-handlers/🟦️.ts";
import { hasWorldGlbDrawV1, subscribeWorldGlbDrawV1, watchWorldGlbDrawV1 } from "./🧱️instance-layers/🧾️draw-receipts/🟦️.ts";
import { useShownWorld3dV1, World3dPaintedProbe } from "./🖼️last-picture/🪞️shown/🟦️.ts";
import { useWorld3dHeldInputV1 } from "./🚦️held-input/🟦️.ts";
import { inputBarrierForRootV1 } from "../🚦️input-order/🟦️.ts";
import { createNudgeBurstV1, worldNudgeDeltaV1, worldKeyboardEligibleV1 } from "./⌨️keyboard/🟦️.ts";
import { world3dGumballSelectionArgsV1 } from "./🧮️gumball-math/🟦️.ts";
import { worldCommandSelectionV1 } from "./🔗️instance-selection/🟦️.ts";
import { world3dMemberPickV1 } from "./🖱️interaction-domain-args/🟦️.ts";
import { world3dSelectionTargetsActionArgs } from "./🖱️interaction-domain-args/🟦️.ts";
import { resolveWorldMergeMode } from "./🎯️marquee-and-bridges/🟦️.tsx";

const WORLD3D_GL = { antialias: true, stencil: true, alpha: true, toneMapping: WORLD3D_TONE_MAPPING_NONE } as const;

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
  const meshLoading = useMemo(createWorldMeshLoading, []);
  const pickGate = useMemo(createWorldPickGateV1, []);
  const pickProgress = useSyncExternalStore(pickGate.subscribeStatus, pickGate.progress, pickGate.progress);
  const pickCanCancel = useSyncExternalStore(pickGate.subscribeStatus, pickGate.canCancel, pickGate.canCancel);
  const pendingMesh = usePendingWorldMeshV1();
  const core = {} as WorldCore7;
  Object.assign(core, useWorldSceneLanes(props));
  Object.assign(core, useWorldFitAndPresence(core));
  Object.assign(core, useWorldBrushMeshAndMenus(core));
  Object.assign(core, useWorldHoverAndPlacement(core));
  Object.assign(core, useWorldPaintAndProjection(core));
  Object.assign(core, useWorldMarqueeAndGumball(core));
  Object.assign(core, useWorldPointerAndDrop(core));
  const { committedRevision, reportShotViewport, dispatchWorldCameraDebounced, terrainPicks, holdTouchPress, activeUtility, altHeldRef, publishWorldPresenceView, annotationLayer, annotationStore, attractions, autoFitBounds, autoFitKey, autoFitUserMoved, brushMeshRevisions, brushMeshUrls, brushMode, cameraRef, cameraSeedKey, cameraState, colors, computeStatus, connectDragHoverPosition, connectDragSource, contentBounds, contextMenu, contextMenuTitleLabel, dismissContextMenu, dispatch, emptySceneLabel, engagementPreview, environment, externalPendingProjectionSpec, faceDragSession, fit, fitFramesCamera, fitProjectionContent, frame, geometryRevisionRef, gridFactor, gridSnapEnabled, gumballDragActive, gumballLiveDispatch, gumballTransformPreviewSourceId, handleAutoFitCameraChange, handleDragActive, handleBrushPlace, handleCameraChange, handleCameraNavigate, handleComponentHover, handleConnectDragDrop, handleConnectDragHover, handleEmptyClick, handleFaceDragStart, handleInstanceClick, handleGizmoCameraChange, handleGumballDrag, handleGumballDragCancel, handleGumballDragEnd, handleGumballDragStart, handleInstancePointerMove, handlePaintAt, handlePointerDown, handlePointerMove, handlePointerUp, handleProjectionContentFrame, handleProjectionKindChange, handleReferenceHover, handleReferenceSelect, handleRegisterBrushMesh, handleSuggestionClose, handleTargetVolumeRelocate, handleTargetVolumeSelect, handleVortexHover, handleVortexPointerArm, handleVortexPointerMove, handleVortexPointerUp, handleVortexSelect, handleWorldOrbitRightPointerDown, handleWorldPick, heatmap, hostRef, hoveredVortexFullIdRef, instances, instancesGroupRef, interaction, interactionDomainId, interactionGranularity, localPresenceActor, lod, lodRef, mapWorldContextMenuSpecs, marqueeCoverage, marqueeDown, marqueeDragActive, marqueeEnd, marqueePath, marqueeStart, meshStylePalette, meshVisuals, meshes, method, modellingOptions, node, noteUserMovedCamera, onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop, overlayRailRef, overlayRailSafeArea, paintMode, pendingProjectionSpec, pendingProjectionSpecRef, persistentSelectionMode, presenceObjectWorldPositions, presenceWindowId, previewAttractions, previewVortices, projectionContentFrameMounted, projectionFramePending, publishHoverPaint, referenceHoveredId, referenceSelectedIds, references, releaseLocalHover, requestContextMenu, scalarField, scene, sceneCamera, sectionCapHex, sectionExtent, selection, selectionMode, setContextMenu, setExternalPendingProjectionSpec, setGumballDragActive, setPendingProjectionSpec, sharedGumballTransformPreview, shellContextMenuFallback, shellScope, subElementPaint, subscribeLocalHoverRelease, suggestionFocus, suggestionMenuTitleLabel, suggestionPopupOwnsThisWindow, suggestionRows, suggestionsRightDownDispatchedAtRef, targetVolumeSelectedIds, targetVolumes, toolRunTrace, visibleSelectionPreview, volumeBrushMode, volumeGumballConfig, volumeLayersInteractive, vortices, voxelHoverOrigin, windowInstanceId, worldOrbitConstraints, worldProjectionSpec , presenceRuntimeKey, hoveredInstanceInteractionTargetRef, guestSelectionIds } = core;
  const toolOwnsViewport = world3dEngagedEverywhere(selection);
  const allowKeyboardNudge = selection.interactive !== false && !toolOwnsViewport;
  const nudge = useRef<ReturnType<typeof createNudgeBurstV1<ReturnType<typeof world3dGumballSelectionArgsV1>>> | null>(null);
  const [drawingBounds, setDrawingBounds] = useState<ReadonlyMap<string, WorldDrawingBoundsV1>>(() => new Map());
  const reportDrawingBounds = useCallback((id: string, bounds: WorldDrawingBoundsV1 | null) => {
    setDrawingBounds((previous) => {
      if (JSON.stringify(previous.get(id) ?? null) === JSON.stringify(bounds)) return previous;
      const next = new Map(previous);
      if (bounds) next.set(id, bounds); else next.delete(id);
      return next;
    });
  }, []);
  const drawingFitBounds = useMemo<readonly [readonly number[], readonly number[]] | null>(() => {
    if (!drawingBounds.size) return autoFitBounds;
    return mergeWorldDrawingBoundsV1(autoFitBounds ?? worldAutoFitBoundsV1(instances, meshes), [...drawingBounds.values()]);
  }, [autoFitBounds, drawingBounds, instances, meshes]);
  const dispatchRef = useRef(dispatch);
  dispatchRef.current = dispatch;
  useEffect(() => () => nudge.current?.flush(), []);
  useLayoutEffect(() => {
    if (!allowKeyboardNudge) nudge.current?.cancel();
  }, [allowKeyboardNudge]);
  const viewFitRef = useRef<((scope: "all" | "selection") => boolean) | null>(null);
  const markerDrag = useWorldMarkerSurfaceDrag({
    hostRef,
    cameraRef,
    surfaces: () => ({ root: instancesGroupRef.current, cut: modellingOptions?.section ? world3dSectionPlane(modellingOptions.section) : null }),
    dispatch: (action, args) => core.dispatchSettled(action, args),
    onTap: handleVortexSelect,
    windowId: windowInstanceId ?? undefined,
  });
  const brushing = activeUtility === WORLD_SURFACE_BRUSH_UTILITY_V1 && selection.interactive !== false;
  const surfaceBrush = useWorldSurfaceBrush({
    active: brushing,
    hostRef,
    cameraRef,
    surfaces: () => ({ root: instancesGroupRef.current, cut: modellingOptions?.section ? world3dSectionPlane(modellingOptions.section) : null }),
    dispatch: (action, args) => core.dispatchSettled(action, args),
  });

  const appKeybindings = useContext(AppArgumentKeybindingsContext);
  const controlKeybindings = useUiKeybindingsByControlId();
  const keyBound = useCallback((event: KeyboardEvent) => editorBindsKeyV1(event, appKeybindings, controlKeybindings), [appKeybindings, controlKeybindings]);
  const viewportLabel = useSurfaceNameV1(useLabel(shellScope ? "ui.host.viewport3d" : undefined));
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
    asPersonChoice(() => dispatch(terrainBrush.action, { ...terrainBrush.arguments, column, row, ...(samples.length > 1 ? { stroke: samples } : {}) }));
  }, [terrainBrush, dispatch]);
  const terrainMovePosition = terrainBrush ? undefined : parseTerrainMovePosition(interaction.terrainMovePosition);
  const terrainCapturesPrimary = terrainBrush !== undefined || terrainMovePosition !== undefined;
  const moveTerrainPosition = useCallback((move: TerrainPositionMove) => {
    if (terrainMovePosition) asPersonChoice(() => dispatch(terrainMovePosition, move));
  }, [terrainMovePosition, dispatch]);
  const previewChannel = usePreviewChannel(node.controllerId);
  const editorLocale = shellScope?.i18n.language ?? "";
  const armedNavigationHint = toolOwnsViewport ? world3dArmedNavigationHint(editorLocale) : undefined;
  const menuHint = localizedLabelTextV1(WORLD3D_SUGGESTIONS_LABELS_V1.hint, editorLocale);
  const cameraHint = localizedLabelTextV1(WORLD_CAMERA_KEYBOARD_HINT_V1, editorLocale);
  const terrainFeatures = useMemo(() => parseTerrainOverlayDescriptor(scene?.terrainJson, editorLocale), [scene?.terrainJson, editorLocale]);
  const terrainOverlayFeatures = useMemo(() => terrainFeatures.overlays ? [...terrainFeatures.overlays.positions, ...terrainFeatures.overlays.routes, ...terrainFeatures.overlays.regions] : [], [terrainFeatures]);
  const selectTerrainFeature = useCallback((id: string, event: MouseEvent) => {
    if (interactionDomainId) dispatch("interactionSelect", world3dSelectionActionArgs(interactionDomainId, interactionGranularity, [id], resolveWorldMergeMode(selection.selectionMergeMode, event, persistentSelectionMode)));
  }, [dispatch, interactionDomainId, interactionGranularity, persistentSelectionMode, selection.selectionMergeMode]);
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
  useWorldShotViewportReportV1(hostRef, Boolean(frame) && !(fit?.enabled && !autoFitUserMoved), reportShotViewport);
  const elevateTerrainFrame = useCallback((elevation: number) => {
    if (!terrainCameraFrame || elevatedTerrainFrame.current === terrainCameraFrame || autoFitUserMoved || cameraNavigating) return;
    elevatedTerrainFrame.current = terrainCameraFrame;
    const offset = elevation - cameraState.target[2];
    if (offset <= 0) return;
    const [px, py, pz] = cameraState.position;
    const [tx, ty, tz] = cameraState.target;
    adoptViewportCamera({ ...cameraState, position: [px, py, pz + offset], target: [tx, ty, tz + offset] }, true);
  }, [adoptViewportCamera, autoFitUserMoved, cameraNavigating, cameraState, terrainCameraFrame]);
  core.liveViewportRef.current = () => {
    const host = hostRef.current;
    return host?.clientWidth && host.clientHeight ? [host.clientWidth, host.clientHeight] : undefined;
  };
  core.applyKeptViewRef.current = (view) => {
    const now = core.liveViewportRef.current();
    const zoom = frame && view.viewport && now ? worldShotZoomAtViewportV1(view.projection ?? "perspective", view.zoom, { width: view.viewport[0], height: view.viewport[1] }, { width: now[0], height: now[1] }, frame) : null;
    const camera = zoom === null ? view : { ...view, zoom };
    adoptViewportCamera(camera, true);
    core.reopenKeptView(view);
    dispatchWorldCameraDebounced(camera);
  };
  const [batchStatusStore] = useState(createWorldBatchStatusStore);
  const [gumballReadoutStore] = useState(createWorldGumballReadoutStore);
  const lastPickedGranularityRef = useRef<string | null>(null);
  const [terrainStatusStore] = useState(createTerrainStatusStore);
  const [terrainMeasureStore] = useState(createTerrainMeasureStore);
  const terrainMeasure = interaction.activeUtility === "terrainMeasure" ? terrainMeasureStore : undefined;
  const [terrainReadoutStore] = useState(createTerrainReadoutStore);
  const [terrainCompassStore] = useState(createTerrainCompassStore);
  const [terrainWater, setTerrainWater] = useTerrainWaterV1(windowInstanceId ?? null);
  /** 🌪️ The hovered marker that offers suggestions. A scene whose markers are selectable items has none: there a marker has its context menu. */
  const suggestionMarker = (): string | null => (vortices.some((vortex) => vortex.interactionId !== undefined) ? null : hoveredVortexFullIdRef.current);
  const openSuggestionsAt = (x: number, y: number): void => {
    const fullId = world3dSuggestionsGestureTarget(suggestionMarker());
    if (fullId === null) {
      setSuggestionsAnnouncement(localizedLabelTextV1(WORLD3D_SUGGESTIONS_LABELS_V1.noTarget, editorLocale));
      return;
    }
    setSuggestionsAnnouncement("");
    dispatch("openVortexSuggestions", { fullId, x, y, windowId: windowInstanceId ?? undefined });
  };
  const openSuggestionsAtRef = useRef(openSuggestionsAt);
  openSuggestionsAtRef.current = openSuggestionsAt;
  useWindowChromeInsetVariables(hostRef);
  const toolPick = useWorld3dToolPick({ request: selection.toolPick, instances, meshes, cameraRef, hostRef, dispatch, surfaceId: node.surfaceId, locale: editorLocale });
  useEffect(() => {
    pickGate.setCancelCapture((id, event, kind) => {
      const targets = [event.target, hostRef.current];
      const target = targets.find((value): value is Element => value instanceof Element && typeof value.hasPointerCapture === "function" && value.hasPointerCapture(id));
      if (!target && kind === "onPointerMove" && event.buttons === 0) return false;
      core.handlePointerCaptureLost(id);
      toolPick.cancel();
      surfaceBrush.cancel();
      markerDrag.cancel();
      if (!target) return false;
      try { target.releasePointerCapture(id); } catch { return true; }
      return true;
    });
    return () => pickGate.setCancelCapture(() => false);
  }, [pickGate, core.handlePointerCaptureLost, toolPick.cancel, surfaceBrush.cancel, markerDrag.cancel, hostRef]);
  useWorld3dHeldInputV1(hostRef, cameraRef, shellScope?.i18n.language, inputBarrierForRootV1(shellScope?.rootRef ?? hostRef));
  const layer = useStableHandlersV1({
    onInstancePointerDown: handleInstanceClick,
    onInstancePointerMove: handleInstancePointerMove,
    onLocalHoverRelease: subscribeLocalHoverRelease,
    onHoverPaint: publishHoverPaint,
    onWorldPick: (args: Parameters<typeof handleWorldPick>[0]) => {
      lastPickedGranularityRef.current = args.granularity;
      handleWorldPick(args);
    },
    onComponentHover: handleComponentHover,
    onPaintAt: paintMode ? handlePaintAt : undefined,
    onGumballDraggingChanged: setGumballDragActive,
    onGumballHandleHit: handleGumballHandleHit,
    onGumballReadout: gumballReadoutStore.publish,
    onGumballDragStart: handleGumballDragStart,
    onGumballDrag: handleGumballDrag,
    onGumballDragEnd: handleGumballDragEnd,
    onGumballDragCancel: handleGumballDragCancel,
    onFaceDragStart: handleFaceDragStart,
    onBatchStatus: batchStatusStore.publish,
  });
  const claimTouchPressRef = useRef((_x: number, _y: number): boolean => false);
  claimTouchPressRef.current = (x, y) => {
    if (selection.interactive === false || terrainCapturesPrimary) return true;
    if (requestContextMenu && world3dSuggestionsGestureTarget(suggestionMarker()) === null) return false;
    openSuggestionsAtRef.current(x, y);
    return true;
  };
  const holdTouchPressRef = useRef(holdTouchPress);
  holdTouchPressRef.current = () => {
    toolPick.cancel();
    holdTouchPress();
  };
  const viewOptions = useMemo(() => parseWorldViewOptions(environment), [environment]);
  const [webglAvailable] = useState(worldWebglAvailable);
  const [qualityStorage] = useState(() => shellScope?.storage ?? createBrowserStoragePort());
  const quality = useWorld3dRenderQualityV1(qualityStorage, cameraNavigating);
  const sceneBounds = useMemo(() => world3dSceneBoundsV1(instances, meshes), [instances, meshes]);
  const openingMeshUrls = useMemo(() => worldOpeningMeshUrlsV1(instances, meshes), [instances, meshes]);
  const handOverMeshOpening = useWorldMeshOpeningV1(openingMeshUrls, meshLoading, openWorldGlbSource, resetWorldGlbCache);
  const lightRig = useMemo(() => world3dLightRigV1(environment), [environment]);
  const sceneCasts = useMemo(() => world3dSceneCastsV1(instances, meshes), [instances, meshes]);
  const shadows = quality.profile.shadows && lightRig.shadow.enabled;
  const drawnEnvironment = useMemo(() => ({ ...environment, shadow: { ...environment?.shadow, enabled: shadows } }), [environment, shadows]);
  const drawnSelection = useMemo(() => (quality.profile.edges ? selection : { ...selection, showEdges: false }), [selection, quality.profile.edges]);
  const groundDatum = world3dGroundDatumV1(sceneBounds);
  const gridDatum = useMemo<[number, number, number]>(() => [0, 0, groundDatum], [groundDatum]);
  const hasScene = Boolean(scene);
  const canvasDevice = useWorldCanvasDeviceV1(hasScene, core.retireImageGpu);
  const glbOpening = useMemo(() => {
    if (openingMeshUrls.length === 0) return null;
    const records = new Map(meshes.map(mesh => [mesh.id, mesh]));
    const one = instances.length === 1 ? instances[0] : undefined;
    if (one) {
      const mesh = records.get(one.meshId ?? one.id);
      return mesh?.url && !mesh.data ? { target: { instance: one.id, mesh: mesh.id, source: mesh.url } } : null;
    }
    return instances.every(instance => {
      const mesh = records.get(instance.meshId ?? instance.id);
      return Boolean(mesh?.url && !mesh.data);
    }) ? {} : null;
  }, [openingMeshUrls, instances, meshes]);
  const paintedRef = useRef<object | null>(null);
  const exactDrawn = useRef<object | null>(null);
  const { canvas, ready: viewReady, requestFrame } = canvasDevice;
  const geometryRevision = geometryRevisionRef.current.revision;
  const paintedScene = useMemo(() => ({}), [instances, canvas, canvasDevice.contextGeneration, geometryRevision]);
  const subscribeDrawn = useCallback((listener: () => void) => {
    const stopBatches = batchStatusStore.subscribeDrawn(listener);
    const surface = hostRef.current;
    let stopGlb: (() => void) | undefined;
    if (viewReady && canvas && surface && glbOpening) {
      if (!glbOpening.target) stopGlb = subscribeWorldGlbDrawV1(canvas, listener);
      else if (exactDrawn.current !== paintedScene) {
        stopGlb = watchWorldGlbDrawV1(canvas, { ...glbOpening.target, surface, revision: String(geometryRevision), committedRevision }, () => {
          exactDrawn.current = paintedScene;
          listener();
        });
        requestFrame(canvas);
      }
    }
    listener();
    return () => { stopBatches(); stopGlb?.(); };
  }, [batchStatusStore, canvas, committedRevision, geometryRevision, glbOpening, hostRef, paintedScene, requestFrame, viewReady]);
  const shownWorld = useShownWorld3dV1({
    windowId: windowInstanceId,
    surfaceId: node.surfaceId,
    controllerId: node.controllerId,
    scene,
    camera: cameraState,
    hostRef,
    drawn: () => viewReady && !!canvas && paintedRef.current === paintedScene && meshVisuals.size === meshes.length && batchStatusStore.drawn() &&
      (!glbOpening || (glbOpening.target
        ? exactDrawn.current === paintedScene
        : !!hostRef.current && hasWorldGlbDrawV1(canvas, hostRef.current, String(geometryRevision)))),
    subscribeDrawn,
    adopt: (camera) => {
      core.noteUserMovedCamera();
      adoptViewportCamera(camera, true);
      dispatchWorldCameraDebounced(camera);
    },
  });
  const notePainted = useCallback((of: object) => {
    paintedRef.current = of;
    shownWorld.touch();
  }, [shownWorld]);
  const outlineJson = scene?.selectionOutlineJson ?? undefined;
  const selectionOutline = useMemo(() => selectionOutlineV1(outlineJson), [outlineJson]);
  const [pictureStatus, setPictureStatus] = useState<WorldPictureStatus | null>(null);
  const pictureLoadingLabel = useLabel("ui.common.loading");
  const pictureErrorLabel = useLabel("ui.common.error");
  const pictureCancelLabel = useLabel("ui.common.cancel");
  const focusViewport = () => { if (hostRef.current) focusDrawingSurfaceV1(hostRef.current); };
  const retryCanvas = () => { canvasDevice.retry(); focusViewport(); };
  const canvasBoundary = `world-canvas-${windowInstanceId ?? node.surfaceId}`;
  useEffect(() => hostRef.current ? attachTouchContextMenuV1(hostRef.current, { ...WORLD3D_SUGGESTIONS_LONG_PRESS_V1, claim: (x, y) => claimTouchPressRef.current(x, y), held: () => holdTouchPressRef.current() }) : undefined, [hasScene, hostRef]);

  const clearSelection = selection.interactive !== false && world3dTouchClearableV1(interaction.activeUtility, selection)
    ? () => void (interactionDomainId ? dispatch("clearSelection") : dispatch("worldPick", { granularity: selectionMode, id: null, merge: "replace" }))
    : undefined;
  const selectionOwnsEscape = clearSelection !== undefined && !selection.engagementGesture && !selection.engagementCycle;
  const viewportKeepsSelectionEscape = useCallback((event: KeyboardEvent) => {
    const host = hostRef.current;
    return selectionOwnsEscape && host !== null && event.target === host && event.key === "Escape"
      && !event.defaultPrevented && !event.isComposing && !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey
      && host.ownerDocument.querySelector(ESCAPE_OWNING_POPUPS_V1) === null;
  }, [selectionOwnsEscape, hostRef]);
  useEffect(() => selectionOwnsEscape ? registerEscapeKeeperV1(viewportKeepsSelectionEscape) : undefined, [selectionOwnsEscape, viewportKeepsSelectionEscape]);

  const startMenu = useWindowSurfaceMenuV1(node.controllerId, node.surfaceId, !!scene && !!requestContextMenu, dismissContextMenu);
  const openWorldMenu = (host: HTMLElement, point: { x: number; y: number }, outlineElement: Element | null, pointed: ReturnType<typeof world3dContextPickV1> | null, focusTarget?: HTMLElement) => {
    if (!requestContextMenu) return;
    const outlineTarget = outlineElement?.closest("[data-outline-target]")?.getAttribute("data-outline-target");
    const targetId = outlineTarget || pointed?.id;
    const items = vortices.some((vortex) => vortex.interactionId !== undefined);
    const hovered = outlineElement || items ? null : resolveWorldContextMenuTarget(interaction, selection);
    const onNothing = pointed?.empty === true && Boolean(interactionDomainId);
    const target = targetId ? { kind: outlineTarget ? ("object" as const) : pointed!.kind, id: targetId } : onNothing && hovered?.kind !== "reference" ? null : hovered;
    void startMenu(host, async (openMenu, isCurrent, bind) => {
      const pick = selection.interactive === false || (onNothing && target) ? null : pointed?.pick;
      if (pick) {
        try {
          await core.dispatchSettled(pick.action, { ...pick.args });
        } catch {
          return;
        }
      }
      if (!isCurrent()) return;
      const surface = world3dContextMenuSurfaceV1(target, pick ? { ids: targetId ? [targetId] : [] } : selection);
      const suggest = { target: null as string | null };
      let appFocuses = false;
      const menu = await openMenu(
        requestContextMenu,
        {
          menu: { id: "world3d", args: null },
          surface: { surfaceId: node.surfaceId, kind: "world3d", hits: [...surface.hits], selection: surface.selection.map((group) => ({ domain: group.domain, ids: [...group.ids] })) },
          point,
        },
        (specs) => {
          suggest.target = suggestionSubmenuTarget(specs);
          appFocuses = worldMenuOffersFocusV1(specs);
          return mapWorldContextMenuSpecs(specs);
        },
        shellContextMenuFallback,
      );
      if (!menu) return;
      const view = worldViewMenuRowsV1(editorLocale, (scope) => void viewFitRef.current?.(scope), (selection.ids?.length ?? 0) > 0, appFocuses);
      setContextMenu({ ...point, ...menu, items: [...menu.items, ...bind(view)], suggestTarget: suggest.target });
    }, focusTarget);
  };

  if (!scene) return <div className="semio-world-3d-empty">{emptySceneLabel}</div>;

  const emptyState = surfaceEmptyStateV1(selection.emptyState);
  const feedback = (
    <WorldStatusRail
      ref={overlayRailRef}
      framed={!scene.terrainJson}
      data-shared-border-cell={scene.terrainJson ? "" : undefined}
      floating={!scene.terrainJson}
      data-safe-area-block={overlayRailSafeArea.blockPx || undefined}
      data-safe-area-inline={overlayRailSafeArea.inlinePx || undefined}
      style={scene.terrainJson ? undefined : chromePanelSafeAreaStyle("top-right", overlayRailSafeArea, { block: windowChromeClearedTopOffset, inline: "0px" })}
    >
      <WorldMeshLoadingPane loading={meshLoading} progress={worldGlbProgress} locale={editorLocale} />
      <WorldSurfaceStatusPane visuals={meshVisuals} locale={editorLocale} onRetry={() => retryWorldTextures(meshVisuals)} />
      <WorldComputeStatusPane status={computeStatus} locale={editorLocale} onCancel={() => dispatch(computeStatus.cancelAction, computeStatus.cancelArgs)} />
    </WorldStatusRail>
  );
  const lowerRail = terrainFeatures.attribution || terrainHoverLabel || scalarLegend || scalarMismatch ? (
    <SharedBorderRow orientation="vertical" data-world-lower-overlay-rail="" framed={false} data-shared-border-cell="" className="min-h-0 max-w-full shrink-0 text-xs">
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
  ) : null;
  return (
    <div
      ref={hostRef}
      className="semio-world-3d-host relative h-full min-h-0 w-full touch-none overflow-hidden"
      data-surface-id={node.surfaceId}
      data-controller-id={node.controllerId}
      data-window-instance-id={windowInstanceId || undefined}
      data-drawing-surface=""
      data-engagement-viewport=""
      onPointerDownCapture={(event) => {
        if (isEditorControlTarget(event.target, event.currentTarget) ||
            (event.target instanceof Element && event.target.closest("[data-canvas-outline], [data-shell-fault-boundary]"))) return;
        focusDrawingSurfaceV1(event.currentTarget);
      }}
      data-selection-json={JSON.stringify(worldSurfaceSelectionDomV1(selection, interaction))}
      data-guest-selection-json={JSON.stringify(worldSurfaceGuestSelectionDomV1(scene.selectionJson))}
      data-orbit-view-gizmo=""
      data-meshes-json={scene.meshesJson ?? undefined}
      data-world-geometry-revision={geometryRevisionRef.current.revision}
      data-instances-json={scene.instancesJson ?? undefined}
      data-target-volumes-json={scene.targetVolumesJson ?? undefined}
      data-gesture-open={selection.engagementGesture === true ? "" : undefined}
      data-engagement-preview-json={scene.engagementPreviewJson ?? undefined}
      data-camera-json={world3dCameraDomJson(sceneCamera)}
      data-viewport-camera-json={world3dCameraDomJson(cameraState)}
      data-vortices-json={scene.vorticesJson ?? undefined}
      data-suggestion-menu-json={interaction.suggestionMenu ? JSON.stringify(interaction.suggestionMenu) : ""}
      data-suggestion-focus={suggestionFocus === null ? undefined : String(suggestionFocus)}
      data-interaction-json={JSON.stringify(interaction)}
      data-status-json={scene.statusJson ?? undefined}
      data-sun-json={world3dSunDomJson(environment)}
      data-render-quality={`${quality.level}:${quality.tier}`}
      data-shadows={shadows ? "on" : "off"}
      data-ambient-occlusion={quality.profile.ambientOcclusion ? "on" : "off"}
      data-ground-datum={groundDatum}
      {...world3dModellingDataAttributes({ pickFilter: modellingOptions?.pickFilter, section: modellingOptions?.section, scalarField, scalarStatus: heatmap.status, annotationCount: annotationLayer?.items.length })}
      {...toolRunTraceDataAttributes(toolRunTrace.store)}
      onContextMenu={(event) => {
        if (event.target instanceof Element && event.target.closest("[data-shell-fault-boundary]")) return;
        const outlineElement = event.target instanceof Element ? event.target.closest("[data-canvas-outline]") : null;
        if (!outlineElement && isEditorControlTarget(event.target, event.currentTarget)) return;
        if (!outlineElement && !pickGate.allow("onContextMenu", event.nativeEvent)) return;
        const alt = world3dSuggestionsAltHeld(event.altKey, altHeldRef.current);
        const brushArmed = Boolean(brushMode && hoveredVortexFullIdRef.current);
        const suggesting = suggestionMarker();
        if (!outlineElement && (world3dSuggestionsGestureConsumesContextMenu(alt) || brushArmed)) {
          event.preventDefault();
          event.stopPropagation();
          if (performance.now() - suggestionsRightDownDispatchedAtRef.current < 80) return;
          if (world3dSuggestionsGestureArmed(alt, suggesting) || brushArmed) {
            dispatch("openVortexSuggestions", { fullId: hoveredVortexFullIdRef.current, x: event.clientX, y: event.clientY, windowId: windowInstanceId ?? undefined });
          }
          return;
        }
        if (!requestContextMenu) return;
        const pointed = outlineElement ? null : world3dContextPickV1(event, { domainId: interactionDomainId, granularity: interactionGranularity, selection, instances, meshes, markers: brushing ? undefined : vortices, rect: event.currentTarget.getBoundingClientRect(), camera: cameraRef.current, section: modellingOptions?.section });
        event.preventDefault();
        event.stopPropagation();
        openWorldMenu(event.currentTarget, { x: event.clientX, y: event.clientY }, outlineElement && event.target instanceof Element ? event.target : null, pointed);
      }}
      tabIndex={0}
      role="group"
      aria-label={viewportLabel}
      aria-description={[cameraHint, armedNavigationHint, menuHint].filter(Boolean).join(" ")}
      aria-keyshortcuts="ContextMenu Shift+F10 ArrowLeft ArrowRight ArrowUp ArrowDown Shift+ArrowLeft Shift+ArrowRight Shift+ArrowUp Shift+ArrowDown Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown Alt+Shift+ArrowLeft Alt+Shift+ArrowRight Alt+Shift+ArrowUp Alt+Shift+ArrowDown + - Escape"
      onKeyDownCapture={(event) => {
        const onSurface = !isEditorControlTarget(event.target, event.currentTarget) && (event.target === event.currentTarget || (event.target instanceof HTMLElement && event.target.querySelector("canvas") !== null));
        const movable = onSurface && allowKeyboardNudge && worldKeyboardEligibleV1({ bound: keyBound(event.nativeEvent), prevented: event.defaultPrevented, composing: event.nativeEvent.isComposing }) && !event.ctrlKey && !event.metaKey && !event.altKey && (selection.ids?.length ?? 0) > 0 && (selection.componentIds?.length ?? 0) === 0;
        const delta = movable ? worldNudgeDeltaV1(event.key, event.shiftKey, selection.nudgeStep) : null;
        if (!delta) {
          nudge.current?.flush();
          return;
        }
        event.preventDefault();
        event.stopPropagation();
        if (!nudge.current?.canContinue()) {
          nudge.current?.cancel();
          nudge.current = createNudgeBurstV1((target, [dx, dy, dz]) => void dispatchRef.current("translateSelection", { ...target, dx, dy, dz }), captureEditorSurfaceOwner(event.currentTarget, event.currentTarget));
        }
        nudge.current.add(world3dGumballSelectionArgsV1(worldCommandSelectionV1(selection, guestSelectionIds)), delta);
      }}
      onKeyDown={(event) => {
        if (viewportKeepsSelectionEscape(event.nativeEvent)) {
          event.preventDefault();
          event.stopPropagation();
          clearSelection?.();
          return;
        }
        if (event.target === event.currentTarget && !event.ctrlKey && !event.metaKey && (!event.altKey || event.key.startsWith("Arrow")) && worldKeyboardEligibleV1({ bound: keyBound(event.nativeEvent), prevented: event.defaultPrevented, composing: event.nativeEvent.isComposing })) {
          nudge.current?.flush();
          const moved = worldKeyboardCameraV1(cameraState as WorldKeyboardCameraV1, event.key, event.shiftKey);
          if (moved) {
            event.preventDefault();
            event.stopPropagation();
            const next = { ...cameraState, ...moved };
            noteUserMovedCamera();
            adoptViewportCamera(next, true);
            dispatchWorldCameraDebounced(next);
            return;
          }
        }
        if (!world3dSuggestionsKeyChord(event.nativeEvent)) return;
        if (event.target instanceof HTMLElement && event.target.closest("[data-canvas-outline]")) {
          const activeId = event.target.getAttribute("aria-activedescendant");
          const active = activeId ? event.currentTarget.ownerDocument.getElementById(activeId) : null;
          if (!requestContextMenu || !active) return;
          event.preventDefault();
          event.stopPropagation();
          openWorldMenu(event.currentTarget, editorMenuAnchor(active), active, null, event.target);
          return;
        }
        if (isEditorControlTarget(event.target, event.currentTarget)) return;
        const centre = editorMenuAnchor(event.currentTarget);
        event.preventDefault();
        event.stopPropagation();
        if (requestContextMenu && world3dSuggestionsGestureTarget(suggestionMarker()) === null) {
          openWorldMenu(event.currentTarget, centre, null, null, event.target instanceof HTMLElement ? event.target : event.currentTarget);
        } else openSuggestionsAt(centre.x, centre.y);
      }}
      onPointerDown={(event) => {
        if (selection.interactive === false || terrainCapturesPrimary || isEditorControlTarget(event.target, event.currentTarget) || (event.target instanceof Element && event.target.closest("[data-shell-fault-boundary]"))) return;
        if (!pickGate.allow("onPointerDown", event.nativeEvent)) return;
        if (event.isPrimary === false) toolPick.cancel();
        if (event.button === 0 && pointerPressButtonV1(event) !== 0) return;
        if (markerDrag.claims(event.pointerId)) return;
        surfaceBrush.down(event);
        handlePointerDown(event, () => toolPick.down(event));
      }}
      onPointerOver={(event) => { if (isEditorControlTarget(event.target, event.currentTarget)) releaseLocalHover(); }}
      onPointerMove={(event) => { if (selection.interactive === false || terrainCapturesPrimary || isEditorControlTarget(event.target, event.currentTarget)) return; if (!pickGate.allow("onPointerMove", event.nativeEvent)) { releaseLocalHover(); return; } toolPick.move(event); handlePointerMove(event); surfaceBrush.move(event); }}
      onPointerUp={(event) => {
        if (selection.interactive === false || (event.button === 0 && pointerPressButtonV1(event) !== 0) || markerDrag.releaseClaim(event.pointerId)) return;
        if (isEditorControlTarget(event.target, event.currentTarget)) {
          if (core.handlePointerCaptureLost(event.pointerId)) toolPick.cancel();
          return;
        }
        if (!pickGate.allow("onPointerUp", event.nativeEvent)) return;
        toolPick.up(event);
        handlePointerUp(event);
        surfaceBrush.up(event);
      }}
      onPointerCancel={(event) => {
        pickGate.invalidateHover();
        if (selection.interactive === false || markerDrag.releaseClaim(event.pointerId)) return;
        if (!pickGate.allow("onPointerUp", event.nativeEvent)) { toolPick.cancel(); surfaceBrush.cancel(); core.handlePointerCaptureLost(event.pointerId); return; }
        toolPick.up(event);
        if (!core.handlePointerCaptureLost(event.pointerId)) handlePointerUp(event);
      }}
      onLostPointerCapture={(event) => {
        const pointerId = event.pointerId;
        requestAnimationFrame(() => requestAnimationFrame(() => pickGate.retireCapture(pointerId)));
        if (event.target === event.currentTarget && core.handlePointerCaptureLost(event.pointerId)) toolPick.cancel();
      }}
      onDoubleClick={(event) => {
        if (isEditorControlTarget(event.target, event.currentTarget)) return;
        if (!pickGate.allow("onDoubleClick", event.nativeEvent)) return;
        if (selection.doubleClickAction && (lastPickedGranularityRef.current === "edge" || lastPickedGranularityRef.current === "face")) {
          void dispatch(selection.doubleClickAction);
          return;
        }
        const member = world3dMemberPickV1(hoveredInstanceInteractionTargetRef.current, world3dEngagedEverywhere(selection) || Boolean(selection.engagementSessionActive) || Boolean(selection.toolPick) || paintMode);
        if (member && interactionDomainId) void dispatch("interactionSelect", world3dSelectionTargetsActionArgs(interactionDomainId, [member], resolveWorldMergeMode(selection.selectionMergeMode, event, persistentSelectionMode)));
      }}
      onPointerLeave={() => { pickGate.invalidateHover(); hoveredVortexFullIdRef.current = null; surfaceBrush.leave(); toolPick.leave(); setTerrainFeatureName(null); releaseLocalHover(); publishWorldPresenceView(null); }}
      onDragEnter={onCatalogueDragEnter}
      onDragLeave={onCatalogueDragLeave}
      onDragOver={onCatalogueDragOver}
      onDrop={onCatalogueDrop}
    >
      <span role="status" aria-live="polite" className="sr-only">{suggestionsAnnouncement}</span>
      <SelectionOutlineV1 outline={selectionOutline} onAction={dispatch} onLeave={focusViewport} />
      <span role="status" aria-live="polite" data-slot="tool-pick-refusal" className={toolPick.refusal ? "pointer-events-none absolute inset-x-2 top-2 z-50 bg-background/90 px-2 py-1 text-sm text-foreground" : "sr-only"}>{toolPick.refusal}</span>
      <WorldBatchStatusLine store={batchStatusStore} locale={editorLocale} />
      {pendingMesh ? <span role="status" data-slot="world-pending-mesh" className="sr-only">{localizedLabelTextV1({ en: "Mesh import preview", de: "Vorschau des Netzimports" }, editorLocale)}</span> : null}
      <WorldGumballReadoutLine store={gumballReadoutStore} locale={editorLocale} />
      {pictureStatus ? <HostActivity message={pictureStatus.error ? pictureErrorLabel : pictureLoadingLabel} error={pictureStatus.error} progress={pictureStatus.error ? undefined : { label: pictureLoadingLabel }} action={{ label: pictureCancelLabel, run: pictureStatus.cancel }} /> : null}
      <span role="status" aria-live="polite" data-slot="surface-brush-refusal" className={surfaceBrush.refusal ? "pointer-events-none absolute inset-x-2 top-2 z-50 bg-background/90 px-2 py-1 text-sm text-foreground" : "sr-only"}>{surfaceBrush.refusal ? [localizedLabelTextV1(WORLD_SURFACE_BRUSH_LABELS_V1[surfaceBrush.refusal.reason], editorLocale), surfaceBrush.refusal.detail].filter(Boolean).join(": ") : ""}</span>
      {pickProgress === null ? null : <HostActivity message={`${localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.preparing, editorLocale)} ${Math.round(pickProgress * 100)} %`} progress={{ label: localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.preparing, editorLocale), value: pickProgress, max: 1 }} action={pickCanCancel ? { label: localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.cancel, editorLocale), run: pickGate.cancel } : undefined} />}
      {surfaceBrush.preparing === null ? null : <HostActivity message={`${localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.preparing, editorLocale)} ${Math.round(surfaceBrush.preparing * 100)} %`} progress={{ label: localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.preparing, editorLocale), value: surfaceBrush.preparing, max: 1 }} action={{ label: localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.cancel, editorLocale), run: surfaceBrush.cancel }} />}
      {markerDrag.preparing === null ? null : <HostActivity message={`${localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.preparing, editorLocale)} ${Math.round(markerDrag.preparing * 100)} %`} progress={{ label: localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.preparing, editorLocale), value: markerDrag.preparing, max: 1 }} action={{ label: localizedLabelTextV1(WORLD_MARKER_SURFACE_LABELS_V1.cancel, editorLocale), run: markerDrag.cancel }} />}
      {webglAvailable ? null : <WorldCanvasFaultNotice fault="unavailable" locale={editorLocale} />}
      {webglAvailable ? <ShellFaultBoundary
        boundaryId={canvasBoundary}
        fallbackLabel={shellLabel("ui.common.renderError")}
        retry={retryCanvas}
      ><WorldPickGateContext.Provider value={pickGate}><WorldCanvas
        key={canvasDevice.attempt}
        actorGate={pickGate}
        onCanvasReady={(binding) => { pickGate.bindView(binding.camera, () => binding.domElement.getBoundingClientRect()); canvasDevice.canvasReady(binding); }}
        className="h-full w-full"
        cameraUp={(cameraState.up as [number, number, number] | undefined) ?? [0, 0, 1]}
        cameraFov={cameraState.fov}
        background={environment && !isTransparentWorldBackground(environment.background) ? environment.background : undefined}
        gl={WORLD3D_GL}
        dpr={quality.profile.dpr}
        shadows={shadows ? "percentage" : false}
        onPointerMissed={terrainCapturesPrimary || selection.interactive === false ? undefined : (event) => { if (pickGate.allow("onClick", event)) handleEmptyClick(event); }}
        overlay={
          <>
            {frame ? <IconShotFrame width={frame.width} height={frame.height} shape={frame.shape === "ellipse" ? "ellipse" : "rectangle"} badge={frame.badge !== false} background={frame.background} /> : null}
            {annotationLayer ? <World3dAnnotationOverlay toneHex={core.toneHex} layer={annotationLayer} store={annotationStore} locale={shellScope?.i18n.language} /> : null}
            {terrainFeatures.overlays ? <TerrainSelectionStatus features={terrainOverlayFeatures} selectedIds={selection.ids ?? []} /> : null}
            {terrainFeatures.overlays ? (
              <ul className="sr-only" data-slot="terrain-feature-list">
                {(["positions", "routes", "regions"] as const).flatMap((kind) => terrainFeatures.overlays![kind].map((feature) => <li key={`${kind}:${feature.id}`}>{feature.name}</li>))}
              </ul>
            ) : null}
            <SurfaceControlStack toolbar={scene.rigJson !== undefined ? <WorldRig owner={environment?.playbackOwner} keyBound={keyBound} drawable={canvasDevice.ready} reading={core.rigReading} hostRef={hostRef} groupRef={instancesGroupRef} locale={editorLocale} /> : null}>
              {scene.terrainJson ? (
                <WorldTerrainHud locale={editorLocale} feedback={feedback} anchor={<>
                  <WorldTerrainStatusLine store={terrainStatusStore} locale={editorLocale} />
                  <WorldTerrainReadoutLine store={terrainReadoutStore} locale={editorLocale} />
                  <WorldTerrainCompass store={terrainCompassStore} locale={editorLocale} hostRef={hostRef} keyBound={keyBound} />
                  {lowerRail}
                </>}>
                  {terrainMeasure ? <WorldTerrainMeasurePanel terrainJson={scene.terrainJson} store={terrainMeasure} locale={editorLocale} /> : null}
                  <WorldTerrainLegend terrainJson={scene.terrainJson} locale={editorLocale}>
                    <WorldTerrainWaterControl terrainJson={scene.terrainJson} water={terrainWater} onWater={setTerrainWater} locale={editorLocale} />
                  </WorldTerrainLegend>
                </WorldTerrainHud>
              ) : lowerRail && (
                <SharedBorderRow orientation="vertical" overlay="chip" {...surfaceControlProps} className="pointer-events-auto absolute bottom-0 left-0 z-40 min-h-0 max-h-[50%] max-w-full">
                  <div className="min-h-0 overflow-y-auto overscroll-contain">{lowerRail}</div>
                </SharedBorderRow>
              )}
              {!scene.terrainJson && feedback}
            </SurfaceControlStack>
            <WorldOrbitProjectionSwitchPane spec={worldProjectionSpec} onSpecChange={handleProjectionKindChange} windowElementSegment={windowInstanceId ?? node.surfaceId} />
            <World3dRenderQualityPane windowElementSegment={windowInstanceId ?? node.surfaceId} level={quality.level} tier={quality.tier} locale={editorLocale} onLevel={quality.setLevel} />
            {armedNavigationHint ? (
              <div className="pointer-events-none absolute left-single z-40" style={{ bottom: "calc(var(--window-frame-bottom-clearance, 0px) + 4 * var(--chip-row-height))" }}>
                <World3dNavigationHint text={armedNavigationHint} camera={cameraState} className={`${glassClass} max-w-xs px-single py-1 text-left text-xs`} />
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
            hostHandlesArrowKeys
            controlsGate={marqueeDown || gumballDragActive || handleDragActive || relocateDragActive || markerDrag.active || connectDragSource !== null || faceDragSession !== null}
            reservePrimaryTouch={terrainCapturesPrimary}
            onCamera={handleCameraChange}
            onCameraNavigate={handleCameraNavigate}
            zoom={cameraState.zoom}
            projection={cameraState.explicitProjection ? cameraState.projection : undefined}
            constraints={worldOrbitConstraints}
            onRightPointerDown={handleWorldOrbitRightPointerDown}
            onLeftPointerDown={(event) => world3dLeftPressOrbits(event, { primaryCaptured: terrainCapturesPrimary, activeUtility: interaction.activeUtility, paintMode, paintOnModel: paintMode && !!hostRef.current && !!cameraRef.current ? world3dPressHitsModel(event, instances, meshes, hostRef.current.getBoundingClientRect(), cameraRef.current, modellingOptions?.section) : undefined, engagementSessionActive: world3dEngagedEverywhere(selection) || (!!hostRef.current && !!cameraRef.current && world3dPressEngages(event, selection, instances, meshes, hostRef.current.getBoundingClientRect(), cameraRef.current, modellingOptions?.section)) })}
            onNavigationGestures={(gestures) => dispatch(NOTE_WORLD_NAVIGATION_ACTION_ID, { windowId: windowInstanceId ?? node.surfaceId, gestures })}
          />
          <WorldOrbitViewControls
            show={!scene.terrainJson}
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
            showLodGrid={worldGridShown(environment, lod)}
            automaticLod={lod.automaticLod ?? true}
            depthVariableLod={lod.depthVariableLod ?? false}
            manualLod={lod.manualLod ?? DEFAULT_MANUAL_LOD}
            gridDatum={gridDatum}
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
            {viewOptions?.toneMapping !== undefined || viewOptions?.exposure !== undefined ? <WorldToneMapping toneMapping={viewOptions.toneMapping} exposure={viewOptions.exposure} /> : null}
            {viewOptions?.lighting && viewOptions.lighting !== "scene" ? <WorldImageLight lighting={viewOptions.lighting} generation={canvasDevice.contextGeneration} /> : null}
            {viewOptions?.lighting ? (
              environment?.sun?.enabled === true || viewOptions.lighting === "outdoor" ? (
                <directionalLight
                  color={environment?.sun?.color ?? "#ffffff"}
                  intensity={environment?.sun?.intensity ?? 0.85}
                  position={sunPositionFromAzimuthElevation(environment?.sun?.azimuth ?? 45, environment?.sun?.elevation ?? 35)}
                  castShadow={environment?.shadow?.enabled === true}
                />
              ) : null
            ) : (
              <World3dLightingV1 rig={lightRig} bounds={sceneCasts ? sceneBounds : null} shadows={shadows} mapSize={quality.profile.shadowMapSize} frozen={quality.moving} />
            )}
            <World3dFrameSampler active={cameraNavigating} onSample={quality.sample} />
            {quality.profile.ambientOcclusion ? <World3dAmbientOcclusion radius={world3dAmbientOcclusionRadiusV1(sceneBounds)} moving={quality.moving} /> : null}
            {fit?.enabled ? (
              <WorldAutoFit
                groupRef={instancesGroupRef}
                memory={core.autoFitMemory}
                fitKey={`${drawingBounds.size ? `${autoFitKey}:${JSON.stringify(drawingFitBounds)}` : autoFitKey}${frame ? `:${frame.width}x${frame.height}` : ""}${core.keptRefit ? `:reopened-${core.keptRefit}` : ""}`}
                sheet={frame ?? undefined}
                padding={fit.padding ?? WORLD3D_FRAME_BOUNDS_MARGIN}
                camera={fitFramesCamera ? { ...cameraState, projectionFrame: "preserveCamera" } : cameraState}
                bounds={drawingFitBounds}
                instances={instances}
                meshes={meshes}
                userMoved={autoFitUserMoved}
                onFitted={handleAutoFitCameraChange}
              />
            ) : null}
            <WorldPictureRequest request={environment?.pictureRequest} onStatus={setPictureStatus} />
            <CameraRefBridge cameraRef={cameraRef} />
            {scene.terrainJson ? <WorldTerrainCompassFlight store={terrainCompassStore} camera={cameraState} onFlown={handleCameraChange} /> : null}
            <World3dPaintedProbe key={canvasDevice.contextGeneration} of={paintedScene} onPainted={notePainted} />
            <WorldViewFit keyBound={keyBound} hostRef={hostRef} groupRef={instancesGroupRef} instances={instances} meshes={meshes} selectedIds={selection.ids ?? []} markers={vortices} camera={cameraState} onFitted={handleCameraChange} fitRef={viewFitRef} />
            <RaycasterPickTuning />
            <WorldVortexHitStamp vortices={worldMarkersWithSurfaceDragV1(previewVortices, markerDrag.drag)} hostRef={hostRef} />
            <WorldGumballHitStamp target={selection.gumballTarget} active={Boolean(selection.gumballActive) && isWorldTransformGumballMode(selection.transformMode)} hostRef={hostRef} />
            {windowInstanceId ? (
              <IntroductionWorldResolverBridge windowInstanceId={windowInstanceId} vortices={vortices} instances={instances} attractions={attractions} />
            ) : null}
            {pendingMesh ? <PendingWorldMeshV1 scene={pendingMesh} /> : null}
            <WorldMeshLoadingContext.Provider value={meshLoading}>
              {brushMeshUrls.map((url) => (
                <WorldMeshAsset key={url} url={url} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} canCancelSource={worldGlbSourceCanCancel} openSource={openWorldGlbSource}>
                  <BrushMeshRegistrar url={url} revision={brushMeshRevisions.generation + (brushMeshRevisions.urls[url] ?? 0)} onRegister={handleRegisterBrushMesh} />
                </WorldMeshAsset>
              ))}
              <WorldTerrainLayer locale={editorLocale} terrainJson={scene?.terrainJson} statusStore={terrainStatusStore} measure={terrainMeasure} readout={terrainReadoutStore} shadows={quality.profile.shadows} waterLevel={terrainWater.level} cameraPosition={cameraState.position} cameraTarget={cameraState.target} onFeatureHover={setTerrainFeatureName} onOriginElevation={terrainCameraFrame ? elevateTerrainFrame : undefined} brush={terrainBrush && { radius: terrainBrush.arguments.radius, key: JSON.stringify(terrainBrush) }} onElevationStroke={applyTerrainBrush} movePosition={terrainMovePosition} onPositionMoved={moveTerrainPosition} selectedIds={scene?.terrainJson ? visibleSelectionPreview?.mergedInstanceIds ?? selection.ids : undefined} onFeatureSelect={terrainCapturesPrimary || terrainMeasure || selection.interactive === false ? undefined : selectTerrainFeature} picks={terrainPicks} />
              <WorldPointCloudLayer pointsJson={scene?.pointsJson} />
              {meshes.map((mesh) =>
                mesh.url && mesh.layersToken ? (
                  <WorldMeshAsset key={mesh.layersToken} url={mesh.url} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} canCancelSource={worldGlbSourceCanCancel} openSource={openWorldGlbSource}>
                    <SourceLayerReporter url={mesh.url} token={mesh.layersToken} onReport={reportSourceLayers} />
                  </WorldMeshAsset>
                ) : null,
              )}
              <WorldBrandContext.Provider value={core.surfacePaints.brand}>
                <WorldInstanceCelebrationsContext.Provider value={core.celebrations}>
                  <group ref={instancesGroupRef}>
                    <WorldInstancesLayer
                      sceneRevision={geometryRevisionRef.current.revision}
                      committedRevision={committedRevision}
                      meshVisuals={meshVisuals}
                      instances={instances}
                      meshes={meshes}
                      selection={drawnSelection}
                      persistentSelectionMode={persistentSelectionMode}
                      palette={meshStylePalette}
                      projectionSpec={worldProjectionSpec}
                      onInstancePointerDown={layer.onInstancePointerDown}
                      onInstancePointerMove={layer.onInstancePointerMove}
                      windowInstanceId={windowInstanceId}
                      interactionDomainId={interactionDomainId}
                      onLocalHoverRelease={layer.onLocalHoverRelease}
                      onLocalHoverInvalidated={releaseLocalHover}
                      onHoverPaint={layer.onHoverPaint}
                      onWorldPick={layer.onWorldPick}
                      onComponentHover={layer.onComponentHover}
                      onPaintAt={layer.onPaintAt}
                      gumballDragActive={gumballDragActive}
                      controllerId={previewChannel}
                      gumballPreviewSourceId={gumballTransformPreviewSourceId}
                      sharedGumballPreview={sharedGumballTransformPreview}
                      onGumballDraggingChanged={layer.onGumballDraggingChanged}
                      onGumballHandleHit={layer.onGumballHandleHit}
                      onGumballReadout={layer.onGumballReadout}
                      gumballLiveDispatch={gumballLiveDispatch}
                      onGumballDragStart={layer.onGumballDragStart}
                      onGumballDrag={layer.onGumballDrag}
                      onGumballDragEnd={layer.onGumballDragEnd}
                      onGumballDragCancel={layer.onGumballDragCancel}
                      onFaceDragStart={layer.onFaceDragStart}
                      mergedComponentIds={visibleSelectionPreview.mergedComponentIds}
                      mergedInstanceIds={visibleSelectionPreview.mergedInstanceIds}
                      mergedComponentTargets={visibleSelectionPreview.mergedComponentTargets}
                      blockPick={relocateDragActive || worldInstancePickBlocked(activeUtility)}
                      environment={drawnEnvironment}
                      subElementPaint={subElementPaint}
                      onBatchStatus={layer.onBatchStatus}
                    />
                  </group>
                </WorldInstanceCelebrationsContext.Provider>
              </WorldBrandContext.Provider>
              <WorldMeshOpeningHandoverV1 onMounted={handOverMeshOpening} />
            </WorldMeshLoadingContext.Provider>
            {annotationLayer ? <World3dAnnotationProjector layer={annotationLayer} store={annotationStore} /> : null}
            {modellingOptions?.section ? <World3dSectionClip outlineHex={core.toneHex("neutral")} section={modellingOptions.section} groupRef={instancesGroupRef} capHex={sectionCapHex} extent={sectionExtent} /> : null}
            <WorldVortexMarkers
              vortices={worldMarkersWithMarqueeV1(worldMarkersWithSurfaceDragV1(previewVortices, markerDrag.drag), marqueeDragActive ? core.marqueeMarkerTargets(marqueePath) : [])}
              onSurfaceDragArm={markerDrag.arm}
              interactive={selection.interactive !== false && !brushing}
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
            <WorldMeshLoadingContext.Provider value={meshLoading}>
              <CatalogueDropGhost controllerId={previewChannel} hostRef={hostRef} meshVisuals={meshVisuals} palette={meshStylePalette} />
              <WorldToolRunTrace lane={scene.toolRunTrace} meshes={meshes} trace={toolRunTrace} focus={suggestionFocus} />
            </WorldMeshLoadingContext.Provider>
            {engagementPreview.length > 0 ? <EngagementPreviewLayer toneHex={core.toneHex} items={engagementPreview} color={colors.hover} /> : null}
            {toolPick.picked.length > 0 ? <EngagementPreviewLayer toneHex={core.toneHex} items={toolPick.picked} color={subElementPaint.edgeSelect} /> : null}
            {toolPick.hovered.length > 0 ? <EngagementPreviewLayer toneHex={core.toneHex} items={toolPick.hovered} color={colors.hover} /> : null}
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
            <WorldDrawingPlanesV1 planesJson={scene?.drawingPlanesJson} appearanceRoot={shellScope?.rootRef.current ?? undefined} report={reportDrawingBounds} select={(id, event) => {
              const merge = resolveWorldMergeMode(selection.selectionMergeMode, event, persistentSelectionMode);
              if (interactionDomainId) dispatch("interactionSelect", world3dSelectionActionArgs(interactionDomainId, interactionGranularity, [id], merge));
              else dispatch("worldPick", { granularity: selectionMode, id, merge });
            }} />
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
      </WorldCanvas></WorldPickGateContext.Provider></ShellFaultBoundary> : null}
      {canvasDevice.fault ? (
        <div className="absolute inset-0 z-30 bg-background">
          <GpuUnavailableNotice fault={canvasDevice.fault} boundaryId={canvasBoundary} onRetry={retryCanvas} />
        </div>
      ) : null}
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
      {emptyState && !pendingMesh && <SurfaceEmptyStateOverlayV1 key={emptyState.message} state={emptyState} run={(action, args) => void dispatch(action, args)} />}
      <GestureBarV1 owner={core.gestureOwner} windowId={windowInstanceId} running={selection.engagementGesture === true} cycle={selection.engagementCycle === true} clear={clearSelection} surface={hostRef} />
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

import { ToolRunProvisionalIdsContext } from "../⏯️tool-run-trace/🟦️.tsx";
/** 🌍️ World3dHost scene lanes: the `node.world3d` scene and interaction domain, the shell selection mode, the window context, the parsed camera, instance, reference, annotation, scalar field and modelling lanes, the mesh residency and the interaction, lod, environment and frame lanes. */
import { worldFramedContentV1, WORLD_AUTO_FIT_UNFITTED_V1 } from "../⏳️fit-arrival/🟦️.ts";
import { useCallback, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import type { World3dTone } from "@semio-tech/framework";
import { registerTutorialCameraDriver, useLabel, useShellScopeOptional, type TutorialCameraDriver } from "@semio-tech/ui-react";
import { createWorld3dAnnotationStore, resolveWorld3dHighlightPaint, useStableWorld3dLane, useWorld3dScalarFieldMeshes, world3dToneColorExpression, world3dSectionCapExpression, world3dSelectionWithPickFilter, world3dSubElementPaint } from "../📏️modelling/🟦️.tsx";
import { world3dCommittedRevisionV1, parseWorld3dAnnotationLayer, parseWorld3dModellingOptions, parseWorld3dScalarField, type ComponentSceneHostProps } from "@semio-tech/framework";
import { worldSceneContentBounds, type WorldCameraState, type WorldProjectionSpec } from "@semio-tech/framework/infinite/world/r3f";
import { SetWindowIconContext, SetWindowTitleContext } from "../../🏛️ShellHost/🎚️shell-model/🟦️.tsx";
import { type WorldKeptCameraV1, autofitCameraFromInstances, parseCameraState, parseEnvironment, parseFit, parseFrame, seedPendingWorldProjectionCamera, shouldReattachWorldViewportCamera, world3dFramingInstances, world3dViewportCameraSeedKey, worldCameraPoseApproxEqual, type WorldAttractionRecord, type WorldInstanceRecord, type WorldMeshRecord, type WorldParsedCameraState, type WorldReferenceRecord, type WorldTargetVolumeRecord, type WorldVortexRecord, isKeptWorldCameraV1 } from "../🔭️scene-schema/🟦️.ts";
import { semanticColorsFromPalette, useWorldSurfacePaints } from "../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { worldShapedContentBoundsV1 } from "../⏳️fit-arrival/🟦️.ts";
import { advanceWorldMeshResidency, type WorldMeshResidencyV1 } from "../🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts";
import { WORLD_VERTEX_MARK_PX } from "../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { advanceWorldInstanceResidency, advanceWorldOverlayCoverV1, forgetDroppedWorldPickV1, worldOverlayProgramV1, WORLD_OVERLAY_COVER_TIMEOUT_MS, type WorldOverlayCoverV1, leftoverWorldWindowOverlayV1, mergeWorldInteractionWithLeftoverV1, mergeWorldSelectionWithLeftoverV1, parseEngagementPreview, parseInteraction, parseLod, parseSelection, subscribeLeftoverWorldSelectionV1, WORLD3D_DEFAULT_INTERACTION_GRANULARITY, world3dSelectionForDeclaredGranularity, type WorldInstanceResidencyV1 } from "../🔗️instance-selection/🟦️.ts";
import { useWorldMeshVisuals } from "../🧱️instance-layers/🟦️.tsx";
import { worldInstancesWithMatrixPose } from "../🧱️instance-layers/🔢️instance-matrix/🟦️.ts";
import { rigAnimatedInstances } from "../🎞️rig/🔲️drawn/🟦️.ts";
import { worldMaterialVariant } from "../🎞️rig/🎨️variants/🟦️.ts";
import { useRigReading } from "../🎞️rig/📖️reading/🟦️.ts";
import { WORLD_IMAGE_STORE } from "../🎨️mesh-render/🖼️image-store/🟦️.ts";
import { useWorldSceneImagePublication } from "../🎨️mesh-render/🪟️scene-images/🟦️.ts";
import { peekPendingWorldProjection, type World3dRetainedViewportV1, type WorldKeptFramingV1, World3dWindowViewStoreContext } from "../🪟️window-view-store/🟦️.tsx";
import { KeptViewDocumentContext, keptViewsV1, useKeptViewV1 } from "../../💾️kept-view/🟦️.ts";
import { useTouchAddsToSelectionV1 } from "../../🎛️gesture-bar/🟦️.tsx";
import { useWindowUtilitySourceV1 } from "../../🚦️input-order/🖱️viewport/window-utility.ts";
import { parseJsonArray, WindowInstanceIdContext } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

// #region World3dHost
const WORLD_CAMERA_PENDING_ACK_LIMIT = 16;

/** 🫳️ Whether the view is the person's own and no fit is owed for this framing: they moved it under this fit revision,
 * or it was put back posed and the program still shows the shapes it framed. */
function worldViewPosedV1(userMovedFitRevision: number | null, kept: WorldKeptFramingV1 | null, fitRevision: number, framedContent: string | null): boolean {
  if (userMovedFitRevision === fitRevision) return true;
  return kept !== null && (kept.revision === null ? kept.content === framedContent : kept.revision === fitRevision);
}

/** 🌍️ Reads every lane of the assembled `node.world3d` scene into memoised, identity-stable values. */
export function useWorldSceneLanes({ node, onAction, onTrigger, requestContextMenu }: ComponentSceneHostProps) {
  const scene = node.world3d;
  const environment = useMemo(() => parseEnvironment(scene?.environmentJson), [scene?.environmentJson]);
  const rigReading = useRigReading(scene?.rigJson, environment?.playbackOwner);
  const interactionDomainId = scene?.domainId ? scene.domainId : undefined;
  const interactionGranularity = scene?.domainGranularityId ? scene.domainGranularityId : WORLD3D_DEFAULT_INTERACTION_GRANULARITY;
  const shellScope = useShellScopeOptional();
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const selectionStore = shellScope?.selection(windowInstanceId);
  const persistentSelectionMode = useSyncExternalStore(
    selectionStore?.subscribe ?? (() => () => {}),
    () => selectionStore?.get() ?? "replace",
    () => selectionStore?.get() ?? "replace",
  );
  const windowViewStore = useContext(World3dWindowViewStoreContext);
  const setWindowTitle = useContext(SetWindowTitleContext);
  const setWindowIcon = useContext(SetWindowIconContext);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const surfacePaints = useWorldSurfacePaints();
  const meshStylePalette = surfacePaints.mesh;
  const toneHex = useCallback((tone: World3dTone) => surfacePaints.resolve(world3dToneColorExpression(tone)), [surfacePaints]);
  const colors = useMemo(() => semanticColorsFromPalette(meshStylePalette), [meshStylePalette]);
  const sceneCameraJson = scene?.cameraJson ?? "{}";
  const parsedCamera = useMemo(() => parseCameraState(sceneCameraJson), [sceneCameraJson]);
  const instanceResidencyRef = useRef<WorldInstanceResidencyV1 | null>(null);
  const provisionalIds = useContext(ToolRunProvisionalIdsContext);
  const residentInstances = useMemo(() => {
    const advanced = advanceWorldInstanceResidency(instanceResidencyRef.current, scene?.instancesJson ?? "[]", scene?.instancesDeltaJson ?? null);
    instanceResidencyRef.current = advanced;
    return rigAnimatedInstances(worldInstancesWithMatrixPose(advanced.records as WorldInstanceRecord[]), rigReading.lane);
  }, [scene?.instancesJson, scene?.instancesDeltaJson, rigReading.lane]);
  const instances = useMemo(() => provisionalIds.size === 0 ? residentInstances : residentInstances.map((instance) => provisionalIds.has(instance.id) || (instance.interactionId !== undefined && provisionalIds.has(instance.interactionId)) ? { ...instance, provisional: true } : instance), [provisionalIds, residentInstances]);
  const references = useMemo(() => parseJsonArray<WorldReferenceRecord>(scene?.referencesJson), [scene?.referencesJson]);
  const sceneCamera = useMemo(() => {
    if (sceneCameraJson.includes('"position"')) return parsedCamera;
    return instances.length > 0 ? autofitCameraFromInstances(instances) : parsedCamera;
  }, [instances, parsedCamera, sceneCameraJson]);
  const [retainedViewport] = useState(() => windowViewStore?.read(windowInstanceId) ?? null);
  const viewDocument = useContext(KeptViewDocumentContext);
  const [storedView] = useState(() => (retainedViewport ? null : keptViewsV1.recall(viewDocument, windowInstanceId, isKeptWorldCameraV1)));
  const applyKeptViewRef = useRef<(view: WorldKeptCameraV1) => void>(() => undefined);
  const pendingProjectionSpecRef = useRef<WorldProjectionSpec | null>(null);
  const [viewportCamera, setViewportCamera] = useState<WorldParsedCameraState | null>(() => {
    if (retainedViewport) return retainedViewport.camera;
    if (storedView) return storedView;
    const pendingSpec = peekPendingWorldProjection(windowInstanceId);
    if (!pendingSpec) return null;
    pendingProjectionSpecRef.current = pendingSpec;
    return seedPendingWorldProjectionCamera(pendingSpec, sceneCamera, instances, references);
  });
  const [projectionFramePending, setProjectionFramePending] = useState(() => retainedViewport === null && pendingProjectionSpecRef.current !== null);
  const [viewportOwned, setViewportOwned] = useState(retainedViewport?.viewportOwned ?? storedView !== null);
  const [cameraNavigating, setCameraNavigating] = useState(false);
  const [autoFitMemory] = useState(() => retainedViewport?.autoFitMemory ?? { current: WORLD_AUTO_FIT_UNFITTED_V1 });
  /** 🔒️ The fit revision the USER last moved this camera on. While it names the live revision the auto-fit
   * lane stands down; a new revision (a document/example swap) is a new framing the user has not refused yet.
   * Deliberately not `viewportOwned`, which the auto-fit's own `onFitted` sets. */
  const [userMovedFitRevision, setUserMovedFitRevision] = useState<number | null>(retainedViewport ? retainedViewport.userMovedFitRevision : storedView?.posed ? (storedView.fitRevision ?? parseFit(scene?.fitJson)?.revision ?? 0) : null);
  const liveFitRevisionRef = useRef(0);
  const noteUserMovedCamera = useCallback(() => setUserMovedFitRevision(liveFitRevisionRef.current), []);
  const [keptFraming, setKeptFraming] = useState<WorldKeptFramingV1 | null>(retainedViewport ? retainedViewport.keptFraming : storedView?.posed && storedView.framed ? { content: storedView.framed, revision: null } : null);
  const [keptRefit, setKeptRefit] = useState(retainedViewport?.keptRefit ?? 0);
  const liveViewportRef = useRef<() => readonly [number, number] | undefined>(() => undefined);
  const framedContent = useMemo(() => worldFramedContentV1(world3dFramingInstances(instances)), [instances]);
  const framedContentRef = useRef(framedContent);
  framedContentRef.current = framedContent;
  const [detachEpoch, setDetachEpoch] = useState(retainedViewport?.detachEpoch ?? 0);
  const [attachEpoch, setAttachEpoch] = useState(0);
  /** 📷️ First content-frame remounts orbit controls; later tool-driven bound expansions only soft-update the camera. */
  const projectionContentFrameSeededRef = useRef(retainedViewport?.projectionContentFrameSeeded ?? false);
  const previousSceneCameraJsonRef = useRef(retainedViewport?.observedSceneCameraJson ?? sceneCameraJson);
  const lastDispatchedWorldCameraRef = useRef<WorldCameraState | null>(retainedViewport?.lastDispatchedCamera ?? null);
  const [unacknowledgedCameraPoses] = useState<WorldCameraState[]>(() => retainedViewport?.unacknowledgedCameraPoses ?? (storedView ? [storedView] : []));
  /** 📷️ The scene-camera text the RIG is seeded from — advanced only by a genuine EXTERNAL camera change,
   * never by the plugin echoing this component's own `setCamera` straight back.
   *
   * ⚖️ Keying the rig on the raw `scene.cameraJson` made every completed gesture remount the camera: the
   * debounced `setCamera` reaches the guest, the guest republishes the pose on the window config lane, the
   * key changes, `WorldProjectionRig` mounts a fresh camera element, and `WorldOrbitControlsBridge`'s effect
   * then constructs a NEW `OrbitControls` — whose target starts at the world origin. Measured 2026-09-15 on
   * the generation3d preview: an orbit round-tripped with `target [1,1,1]`, and the very next wheel reported
   * `target [0,0,0]`, dragging the framed camera off the example
   * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️boot-camera-framing-2026-09-15.md`). The reattach
   * predicate already knows which changes are external; the seed key now reads its verdict instead of
   * re-deciding from the text. */
  const [sceneCameraAttachJson, setSceneCameraAttachJson] = useState(retainedViewport?.sceneCameraAttachJson ?? sceneCameraJson);
  const [externalPendingProjectionSpec, setExternalPendingProjectionSpec] = useState<WorldProjectionSpec | null>(retainedViewport?.pendingProjectionSpec ?? null);
  const retainedPendingProjectionSpecRef = useRef(retainedViewport?.pendingProjectionSpec ?? null);
  const retainedViewportSnapshotRef = useRef<World3dRetainedViewportV1>({
    camera: viewportCamera,
    viewportOwned,
    userMovedFitRevision,
    keptFraming,
    keptRefit,
    autoFitMemory,
    detachEpoch,
    projectionContentFrameSeeded: projectionContentFrameSeededRef.current,
    lastDispatchedCamera: lastDispatchedWorldCameraRef.current,
    unacknowledgedCameraPoses,
    observedSceneCameraJson: previousSceneCameraJsonRef.current,
    sceneCameraAttachJson,
    pendingProjectionSpec: retainedPendingProjectionSpecRef.current,
  });
  const rememberViewRef = useRef<(view: WorldKeptCameraV1, moved: boolean) => void>(() => undefined);
  const retainViewport = useCallback(
    (patch: Partial<World3dRetainedViewportV1>) => {
      const next = { ...retainedViewportSnapshotRef.current, ...patch };
      retainedViewportSnapshotRef.current = next;
      windowViewStore?.write(windowInstanceId, next);
      if (!patch.camera) return;
      const posed = worldViewPosedV1(next.userMovedFitRevision, next.keptFraming, liveFitRevisionRef.current, framedContentRef.current);
      rememberViewRef.current({ ...patch.camera, fitRevision: liveFitRevisionRef.current, framed: framedContentRef.current ?? undefined, posed, viewport: liveViewportRef.current() }, next.userMovedFitRevision !== null);
    },
    [windowInstanceId, windowViewStore],
  );
  /** 📮️ Records reports before dispatch, including opening ticks that may settle after a user gesture. */
  const noteDispatchedWorldCamera = useCallback((camera: WorldCameraState) => {
    lastDispatchedWorldCameraRef.current = camera;
    unacknowledgedCameraPoses.push(camera);
    if (unacknowledgedCameraPoses.length > WORLD_CAMERA_PENDING_ACK_LIMIT) unacknowledgedCameraPoses.shift();
    retainViewport({ lastDispatchedCamera: camera });
  }, [retainViewport, unacknowledgedCameraPoses]);
  useLayoutEffect(() => {
    retainViewport({
      camera: viewportCamera,
      viewportOwned,
      userMovedFitRevision,
      keptFraming,
      keptRefit,
      detachEpoch,
      projectionContentFrameSeeded: projectionContentFrameSeededRef.current,
      lastDispatchedCamera: lastDispatchedWorldCameraRef.current,
      observedSceneCameraJson: previousSceneCameraJsonRef.current,
      sceneCameraAttachJson,
      pendingProjectionSpec: retainedPendingProjectionSpecRef.current,
    });
  }, [detachEpoch, keptFraming, keptRefit, retainViewport, sceneCameraAttachJson, userMovedFitRevision, viewportCamera, viewportOwned]);
  useEffect(() => {
    const previousSceneCameraJson = previousSceneCameraJsonRef.current;
    previousSceneCameraJsonRef.current = sceneCameraJson;
    retainViewport({ observedSceneCameraJson: sceneCameraJson });
    if (!shouldReattachWorldViewportCamera(previousSceneCameraJson, sceneCameraJson)) return;
    const projectionChanged = parseCameraState(previousSceneCameraJson).projection !== parsedCamera.projection;
    if (projectionChanged) {
      retainedPendingProjectionSpecRef.current = null;
      setExternalPendingProjectionSpec(null);
      retainViewport({ pendingProjectionSpec: null });
    }
    const acknowledgedAt = projectionChanged ? -1 : unacknowledgedCameraPoses.findIndex((pose) => worldCameraPoseApproxEqual(parsedCamera, pose));
    if (acknowledgedAt !== -1) {
      unacknowledgedCameraPoses.splice(0, acknowledgedAt + 1);
      return;
    }
    setSceneCameraAttachJson(sceneCameraJson);
    setAttachEpoch((epoch) => epoch + 1);
    setViewportCamera(null);
    setViewportOwned(false);
    setUserMovedFitRevision(null);
    setKeptFraming(null);
    setCameraNavigating(false);
    setDetachEpoch(0);
    setProjectionFramePending(Boolean(pendingProjectionSpecRef.current));
    projectionContentFrameSeededRef.current = false;
  }, [parsedCamera, retainViewport, sceneCameraJson, unacknowledgedCameraPoses]);
  rememberViewRef.current = useKeptViewV1(windowInstanceId, isKeptWorldCameraV1, (view) => applyKeptViewRef.current(view));
  const cameraState = viewportCamera ?? sceneCamera;

  const cameraSeedKey = world3dViewportCameraSeedKey(sceneCameraAttachJson, detachEpoch, attachEpoch);

  const cameraStateRef = useRef(cameraState);
  cameraStateRef.current = cameraState;
  useEffect(() => {
    if (!windowInstanceId) return undefined;
    const driver: TutorialCameraDriver = {
      get: () => {
        const live = cameraStateRef.current;
        return {
          kind: "orbit",
          position: [live.position[0], live.position[1], live.position[2]],
          target: [live.target[0], live.target[1], live.target[2]],
          up: live.up ? [live.up[0], live.up[1], live.up[2]] : [0, 0, 1],
          fov: live.fov,
        };
      },
      set: (pose) => {
        if (pose.kind !== "orbit") return;
        const live = cameraStateRef.current;
        const next = { ...live, position: pose.position, target: pose.target, up: pose.up ?? live.up, fov: pose.fov ?? live.fov };
        setViewportCamera(next);
        retainViewport({ camera: next });
        setDetachEpoch((epoch) => epoch + 1);
      },
    };
    return registerTutorialCameraDriver(windowInstanceId, driver);
  }, [retainViewport, windowInstanceId]);
  const laneHash = (lane: string) => scene?.lanes?.find((reference) => reference.lane === lane)?.hash;
  const rawAnnotations = useStableWorld3dLane(scene?.annotations, laneHash("annotations"));
  const rawScalarField = useStableWorld3dLane(scene?.scalarField, laneHash("scalarField"));
  const rawModellingOptions = useStableWorld3dLane(scene?.modellingOptions, laneHash("modellingOptions"));
  const annotationLayer = useMemo(() => (rawAnnotations === undefined ? undefined : parseWorld3dAnnotationLayer(rawAnnotations) ?? undefined), [rawAnnotations]);
  const scalarField = useMemo(() => (rawScalarField === undefined ? undefined : parseWorld3dScalarField(rawScalarField) ?? undefined), [rawScalarField]);
  const modellingOptions = useMemo(() => (rawModellingOptions === undefined ? undefined : parseWorld3dModellingOptions(rawModellingOptions) ?? undefined), [rawModellingOptions]);
  const annotationStore = useMemo(createWorld3dAnnotationStore, []);
  const highlightPaint = useMemo(() => resolveWorld3dHighlightPaint(modellingOptions?.highlight, toneHex), [modellingOptions?.highlight, toneHex]);
  const subElementPaint = useMemo(() => world3dSubElementPaint(colors, highlightPaint, { edgeWidth: 3, vertexMarkPx: WORLD_VERTEX_MARK_PX }), [colors, highlightPaint]);
  const sectionCapHex = useMemo(() => (modellingOptions?.section?.cap ? modellingOptions.section.cap.color ?? surfacePaints.resolve(world3dSectionCapExpression(modellingOptions.section.cap.tone)) : undefined), [modellingOptions?.section?.cap, surfacePaints]);
  const meshResidencyRef = useRef<WorldMeshResidencyV1 | null>(null);
  const meshes = useMemo(() => {
    const advanced = advanceWorldMeshResidency(meshResidencyRef.current, scene?.meshesJson ?? "[]", scene?.meshContent);
    meshResidencyRef.current = advanced;
    return advanced.records as WorldMeshRecord[];
  }, [scene?.meshesJson, scene?.meshContent]);
  const committedRevision = scene ? world3dCommittedRevisionV1(scene) : undefined;
  const geometryRevisionRef = useRef({source: scene?.meshesJson, meshes, instances: scene?.instancesJson, delta: scene?.instancesDeltaJson, rig: scene?.rigJson, committedRevision, revision: 1});
  if (geometryRevisionRef.current.source !== scene?.meshesJson || geometryRevisionRef.current.meshes !== meshes || geometryRevisionRef.current.instances !== scene?.instancesJson || geometryRevisionRef.current.delta !== scene?.instancesDeltaJson || geometryRevisionRef.current.rig !== scene?.rigJson || geometryRevisionRef.current.committedRevision !== committedRevision) geometryRevisionRef.current = {source: scene?.meshesJson, meshes, instances: scene?.instancesJson, delta: scene?.instancesDeltaJson, rig: scene?.rigJson, committedRevision, revision: geometryRevisionRef.current.revision + 1};
  useWorldSceneImagePublication(meshes);
  const contentBounds = useMemo(() => worldShapedContentBoundsV1(worldSceneContentBounds(world3dFramingInstances(instances), references), world3dFramingInstances(instances), meshes), [instances, meshes, references]);
  const heatmap = useWorld3dScalarFieldMeshes(meshes, scalarField);
  const variedRecords = useMemo(() => worldMaterialVariant(heatmap.records as readonly WorldMeshRecord[], rigReading.lane, environment?.variant), [heatmap.records, rigReading.lane, environment?.variant]);
  const [imageTextures] = useState(() => WORLD_IMAGE_STORE.forViewport());
  const meshVisuals=useWorldMeshVisuals(variedRecords, geometryRevisionRef.current.revision, imageTextures);
  const overlayRoot = shellScope?.rootRef;
  const overlayProgram = worldOverlayProgramV1(windowInstanceId, overlayRoot);
  const paneLeftover = useSyncExternalStore(
    useCallback((listener: () => void) => subscribeLeftoverWorldSelectionV1(listener, overlayRoot, overlayProgram), [overlayRoot, overlayProgram]),
    () => interactionDomainId === undefined ? null : leftoverWorldWindowOverlayV1(windowInstanceId, overlayRoot),
    () => interactionDomainId === undefined ? null : leftoverWorldWindowOverlayV1(windowInstanceId, overlayRoot),
  );
  const guestSelection = useMemo(() => parseSelection(scene?.selectionJson ?? "{}"), [scene?.selectionJson]);
  const overlayCoverRef = useRef<WorldOverlayCoverV1 | null>(null);
  const [expiredOverlay, setExpiredOverlay] = useState<unknown>(null);
  const advanced = advanceWorldOverlayCoverV1(overlayCoverRef.current, paneLeftover, guestSelection.ids ?? [], paneLeftover !== null && expiredOverlay === paneLeftover, ["vertex", "edge", "face"].includes(guestSelection.granularity ?? "") ? guestSelection.componentSelectionIds : undefined);
  overlayCoverRef.current = advanced.cover;
  const coverRetired = advanced.cover.retired;
  const coveringLeftover = useMemo(() => advanced.covering, [paneLeftover, coverRetired]);
  useEffect(() => {
    if (paneLeftover === null || coverRetired) return;
    const timeout = setTimeout(() => setExpiredOverlay(paneLeftover), WORLD_OVERLAY_COVER_TIMEOUT_MS);
    return () => clearTimeout(timeout);
  }, [paneLeftover, coverRetired]);
  const previousGuestIdsRef = useRef<readonly string[]>([]);
  useEffect(() => {
    const previous = previousGuestIdsRef.current;
    previousGuestIdsRef.current = guestSelection.ids ?? [];
    if (interactionDomainId !== undefined && windowInstanceId) forgetDroppedWorldPickV1(windowInstanceId, previous, guestSelection.ids ?? [], overlayRoot);
  }, [guestSelection, interactionDomainId, windowInstanceId, overlayRoot]);
  const mergedSelection = useMemo(() => mergeWorldSelectionWithLeftoverV1(guestSelection, coveringLeftover, instances, meshes), [coveringLeftover, guestSelection, instances, meshes]);
  const localGestureOwner = useRef(null);
  const gestureOwner = shellScope?.rootRef ?? localGestureOwner;
  const touchAdds = useTouchAddsToSelectionV1(windowInstanceId, gestureOwner);
  const selection = useMemo(() => {
    const filtered = world3dSelectionWithPickFilter(
      world3dSelectionForDeclaredGranularity(mergedSelection, interactionGranularity, instances, meshes),
      modellingOptions?.pickFilter,
    );
    return touchAdds ? { ...filtered, selectionMergeMode: "additive" as const } : filtered;
  }, [mergedSelection, interactionGranularity, instances, meshes, modellingOptions?.pickFilter, touchAdds]);
  const vortices = useMemo(() => parseJsonArray<WorldVortexRecord>(scene?.vorticesJson), [scene?.vorticesJson]);
  const attractions = useMemo(() => parseJsonArray<WorldAttractionRecord>(scene?.attractionsJson), [scene?.attractionsJson]);
  const targetVolumes = useMemo(() => parseJsonArray<WorldTargetVolumeRecord>(scene?.targetVolumesJson), [scene?.targetVolumesJson]);
  const published = useMemo(() => mergeWorldInteractionWithLeftoverV1(parseInteraction(scene?.interactionJson), paneLeftover), [paneLeftover, scene?.interactionJson]);
  const { activeUtility } = useWindowUtilitySourceV1(node.surfaceId, published.activeUtility, "select", "window");
  const interaction = useMemo(() => activeUtility === (published.activeUtility ?? "select") ? published : { ...published, activeUtility }, [published, activeUtility]);
  const lod = useMemo(() => parseLod(scene?.lodJson), [scene?.lodJson]);
  const engagementPreview = useMemo(() => parseEngagementPreview(scene?.engagementPreviewJson), [scene?.engagementPreviewJson]);
  const frame = useMemo(() => parseFrame(scene?.frameJson), [scene?.frameJson]);
  const fit = useMemo(() => parseFit(scene?.fitJson), [scene?.fitJson]);
  const guestSelectionIds = guestSelection.ids ?? [];
  const fitRevision = fit?.revision ?? 0;
  useLayoutEffect(() => {
    if (keptFraming?.revision === null && keptFraming.content === framedContent) setKeptFraming({ content: keptFraming.content, revision: fitRevision });
  }, [fitRevision, framedContent, keptFraming]);
  const autoFitUserMoved = worldViewPosedV1(userMovedFitRevision, keptFraming, fitRevision, framedContent);
  /** 💾️ Takes over whose a view put back is: a posed one stays the person's, the fit of the model is owed again. */
  const reopenKeptView = useCallback((view: WorldKeptCameraV1) => {
    setKeptFraming(view.posed && view.framed ? { content: view.framed, revision: null } : null);
    setUserMovedFitRevision(view.posed ? (view.fitRevision ?? liveFitRevisionRef.current) : null);
    if (!view.posed) setKeptRefit((epoch) => epoch + 1);
  }, []);
  return { committedRevision, rigReading, retireImageGpu: imageTextures.retireGpu, autoFitUserMoved, keptRefit, liveViewportRef, reopenKeptView, surfacePaints, toneHex, gestureOwner, annotationLayer, annotationStore, autoFitMemory, applyKeptViewRef, attractions, cameraNavigating, cameraSeedKey, cameraState, colors, contentBounds, emptySceneLabel, engagementPreview, environment, externalPendingProjectionSpec, fit, frame, geometryRevisionRef, guestSelectionIds, heatmap, instances, interaction, interactionDomainId, interactionGranularity, lastDispatchedWorldCameraRef, liveFitRevisionRef, lod, meshStylePalette, meshVisuals, meshes, modellingOptions, node, noteDispatchedWorldCamera, noteUserMovedCamera, onAction, onTrigger, pendingProjectionSpecRef, persistentSelectionMode, projectionContentFrameSeededRef, projectionFramePending, references, requestContextMenu, retainViewport, retainedPendingProjectionSpecRef, scalarField, scene, sceneCamera, sceneCameraAttachJson, sectionCapHex, selection, setCameraNavigating, setDetachEpoch, setExternalPendingProjectionSpec, setProjectionFramePending, setViewportCamera, setViewportOwned, setWindowIcon, setWindowTitle, shellScope, subElementPaint, targetVolumes, userMovedFitRevision, viewportOwned, vortices, windowInstanceId };
}

export type WorldCore1 = ReturnType<typeof useWorldSceneLanes>;
// #endregion World3dHost

/** 🔶️ The scene phase of Canvas2dHost. */
import { surfaceActionArgs } from "../../🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import { useWindowUtilityV1 } from "../../🚦️input-order/🖱️viewport/window-utility.ts";
import { answersForCameraV1, canvasInteractionV1 } from "../🧾️meta/🟦️.ts";
import { editorOwnsEscape } from "../../⌨️editor-input/🟦️.ts";
import { documentActivityForRootV1 } from "../../📚️DocumentLibrary/🧭️session/🪟️activity/🟦️.ts";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useCallback, useContext, useEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent } from "../../⚛️react-port/🟦️.ts";
import { CanvasOriginalPortContext } from "../📦️original-port/🟦️.ts";
import { measureWindowChromeInsets, useCanvasAppearanceSync, useLabel, useShellScopeOptional, useUiKeybindingsByControlId } from "@semio-tech/ui-react";
import type { WasmCanvasSession, WasmCanvasViewport } from "@semio-tech/framework/canvas/react-renderer";
import { useCanvasViewportPublication } from "../📏️viewport-publication/🟦️.ts";
import { WindowInstanceIdContext } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useAppKeybindingsByActionId, useMapContextMenuSpecs, useShellContextMenuFallback, type SurfaceContextMenuResult } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { useLocalPresenceActorIdV1, usePresenceRuntimeKeyV1 } from "../../👕️canvas-presence/🟦️.tsx";
import { PRESENCE_VIEW_PUBLISH_MIN_INTERVAL_MS, clearLocalPresenceWindowViewV1, publishLocalPresenceWindowViewV1 } from "../../👕️canvas-presence/🟦️.ts";
import { type CanvasCamera, sameCanvasCamera, screenToWorldLogical, observedCameraRefV1 } from "../📷️camera-math/🟦️.ts";
import type { CanvasLayerRecord } from "../🖍️layer-paint/🟦️.ts";
import { JsonLayersCanvasSession, type CanvasPhysicalPressV1 } from "../🗂️layers-session/🟦️.ts";
import { touchAddsToSelectionV1 } from "../../🎛️gesture-bar/🟦️.tsx";
import { canvasFitKeyScopeV1, canvasFitShortcutPolicyV1, trackCanvasSpaceV1 } from "../🧭️navigation/🟦️.ts";
import { registerGestureProbeV1 } from "../../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { createCameraCommitV1 } from "../🟢️shared/🟦️.tsx";
import { CameraPublicationScopeContext, Canvas2dCameraSyncContext, Canvas2dWindowInputContext, registerCameraPublication } from "../📷️camera-owner/🟦️.ts";

const MAXIMUM_PENDING_CAMERA_PUBLICATIONS = 32;

type CameraPublication = { readonly camera: CanvasCamera; readonly settled: Promise<void>; readonly settle: () => void };

/** 📨️ Whether a dispatch outcome says no new pose will come back. */
function publishesNothing(outcome: unknown): boolean {
  const { kind, commit } = (outcome ?? {}) as { readonly kind?: unknown; readonly commit?: unknown };
  return kind === "refused" || (kind === "applied" && commit === undefined);
}

/** ⎋️ Consumes Escape only when the addressed session cancels an active gesture. */
export function cancelCapturedCanvasGestureV1(session: { cancelGesture(): boolean } | null | undefined, cancelled: (() => void) | undefined, event: KeyboardEvent): boolean {
  if (!session?.cancelGesture()) return false;
  cancelled?.();
  event.preventDefault();
  event.stopImmediatePropagation();
  return true;
}

/** 🔷 Owns a Canvas2dHost scene and reconciles its published camera with local gestures. */
export function useSceneState({ node, onAction, onGestureCancelled }: { readonly onGestureCancelled?: () => void; readonly node: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").UiComponentSceneNode; readonly onAction: (action: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDEC2\uFE0Fmanifest/\uD83D\uDFE6\uFE0F").ActionDescriptor, lifecycle?: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").ActionDispatchLifecycleV1) => void | Promise<unknown> }) {
  const scene = node.canvas2d;
  const cameraSync = useContext(Canvas2dCameraSyncContext);
  const windowInput = useContext(Canvas2dWindowInputContext);
  const declaredKeys = useAppKeybindingsByActionId();
  const effectiveKeys = useUiKeybindingsByControlId();
  const fitShortcuts = useMemo(() => canvasFitShortcutPolicyV1(declaredKeys, effectiveKeys), [declaredKeys, effectiveKeys]);
  const pointerActions = windowInput?.pointerActions ?? null;
  const publicationScope = useContext(CameraPublicationScopeContext);
  const originalPort = useContext(CanvasOriginalPortContext);
  const originalPortRef = useRef(originalPort);
  originalPortRef.current = originalPort;
  useEffect(() => {
    if (originalPort) sessionRef.current?.syncLayersJson();
  }, [originalPort]);
  const dueCameraRef = useRef<{ readonly camera: CanvasCamera; readonly origin: "tick" | "gesture"; readonly fitted: boolean } | null>(null);
  const publishDueCameraRef = useRef<() => void>(() => {});
  const pointerActionsRef = useRef(pointerActions);
  pointerActionsRef.current = pointerActions;
  const hasPointerActions = pointerActions === null || pointerActions.size > 0;
  const cameraSyncRef = useRef(cameraSync);
  cameraSyncRef.current = cameraSync;
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const sceneCamera = useMemo(() => ({ x: scene?.cameraX ?? 0, y: scene?.cameraY ?? 0, zoom: scene?.zoom ?? 1 }), [scene?.cameraX, scene?.cameraY, scene?.zoom]);
  const hasScene = Boolean(scene);
  const [cameraRef] = useState(() => observedCameraRefV1(sceneCamera));
  const lastSceneCamera = useRef<CanvasCamera>(sceneCamera);
  const lastFraming = useRef(scene?.framing);
  const dispatchedCameras = useRef<CameraPublication[]>([]);
  const framingRef = useRef(scene?.framing);
  framingRef.current = scene?.framing;
  const sessionRef = useRef<JsonLayersCanvasSession | null>(null);
  const textPressRef = useRef<CanvasPhysicalPressV1 | null>(null);
  const demandingSessionRef = useRef<JsonLayersCanvasSession | null>(null);
  const deactivateSession = useCallback(() => { sessionRef.current = null; demandingSessionRef.current = null; }, []);
  const onSessionReady = useCallback((session: WasmCanvasSession) => {
    if (session instanceof JsonLayersCanvasSession) demandingSessionRef.current = session;
  }, []);
  const containerRef = useRef<HTMLDivElement>(null);
  const cameraCommit = useMemo(() => createCameraCommitV1(() => publishDueCameraRef.current()), []);
  useEffect(() => cameraCommit.watch(() => containerRef.current), [cameraCommit]);
  const dragOverStateRef = useRef<{ x: number; y: number; time: number } | null>(null);
  const [contextMenu, setContextMenu] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const [viewportSize, setViewportSize] = useState({ width: 0, height: 0 });
  const publishViewport = useCanvasViewportPublication(windowInstanceId, node.controllerId, hasScene && windowInput?.viewport === true, onAction);
  const onCanvasResize = useCallback((viewport: WasmCanvasViewport) => {
    const { width, height } = viewport;
    setViewportSize(previous => previous.width === width && previous.height === height ? previous : { width, height });
    publishViewport(viewport);
  }, [publishViewport]);
  const [presenceCamera, setPresenceCamera] = useState<CanvasCamera>(sceneCamera);
  const presenceRuntimeKey = usePresenceRuntimeKeyV1();
  const presenceWindowId = windowInstanceId ?? node.surfaceId ?? "canvas";
  const localPresenceActor = useLocalPresenceActorIdV1(presenceRuntimeKey);
  const presencePointerRef = useRef<readonly [number, number] | null>(null);
  const presenceFrameRef = useRef<number | null>(null);
  /** 🎞️ Publishes the live camera to the React state once per animation frame: a gesture moves the canvas camera locally on every input, the overlays that read the state follow at frame rate. */
  const schedulePresenceCamera = useCallback(() => {
    if (presenceFrameRef.current !== null) return;
    presenceFrameRef.current = requestAnimationFrame(() => {
      presenceFrameRef.current = null;
      setPresenceCamera(cameraRef.current);
    });
  }, []);
  useEffect(() => () => { if (presenceFrameRef.current !== null) cancelAnimationFrame(presenceFrameRef.current); }, []);
  const presencePublishAtRef = useRef(0);
  /** 👕️ Publishes this window's camera and the pointer in WORLD coordinates for the next presence beat (throttled), so a
   * peer paints the cursor at the same drawing position whatever its own camera. */
  const publishCanvasPresenceView = useCallback((force: boolean) => {
    const now = Date.now();
    if (!force && now - presencePublishAtRef.current < PRESENCE_VIEW_PUBLISH_MIN_INTERVAL_MS) return;
    presencePublishAtRef.current = now;
    const rect = containerRef.current?.getBoundingClientRect();
    const camera = cameraRef.current;
    const pointer = presencePointerRef.current;
    if (!presenceRuntimeKey) return;
    publishLocalPresenceWindowViewV1(presenceRuntimeKey, presenceWindowId, {
      windowId: presenceWindowId,
      space: "canvas",
      kind: { kind: "canvas", x: camera.x, y: camera.y, zoom: camera.zoom },
      size: [rect?.width ?? 0, rect?.height ?? 0],
      ...(pointer ? { pointer: [pointer[0], pointer[1], 0] as const } : {}),
    });
  }, [presenceWindowId, presenceRuntimeKey]);
  useEffect(() => {
    const timer = setTimeout(() => publishCanvasPresenceView(true), PRESENCE_VIEW_PUBLISH_MIN_INTERVAL_MS);
    return () => clearTimeout(timer);
  }, [publishCanvasPresenceView, presenceCamera]);
  useEffect(() => presenceRuntimeKey ? () => clearLocalPresenceWindowViewV1(presenceWindowId, presenceRuntimeKey) : undefined, [presenceWindowId, presenceRuntimeKey]);
  const onPresencePointerMove = useCallback((event: ReactPointerEvent<HTMLDivElement>) => {
    const rect = containerRef.current?.getBoundingClientRect();
    if (!rect) return;
    const world = screenToWorldLogical(event.clientX - rect.left, event.clientY - rect.top, cameraRef.current, rect.width, rect.height);
    presencePointerRef.current = [world.x, world.y];
    publishCanvasPresenceView(false);
  }, [publishCanvasPresenceView]);
  const onPresencePointerLeave = useCallback(() => {
    presencePointerRef.current = null;
    publishCanvasPresenceView(true);
  }, [publishCanvasPresenceView]);
  const readUtility = useWindowUtilityV1(containerRef, node.surfaceId, canvasInteractionV1(scene?.layersJson).utility, "select");
  const utilityRef = useRef(readUtility);
  utilityRef.current = readUtility;
  const activeUtility = readUtility();
  const contextMenuTitleLabel = useLabel(contextMenu?.titleKey ?? "ui.surfaceContextMenu.canvas");
  const onActionRef = useRef(onAction);
  onActionRef.current = onAction;
  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>, origin?: "tick" | "gesture"): void | Promise<unknown> => {
      if (action !== "setCamera") cameraCommit.flush();
      const ownedArgs = surfaceActionArgs(node.surfaceId, args);
      return onActionRef.current({ controllerId: node.controllerId, action, args: ownedArgs, ...(origin ? { provenance: { windowId: null, causedBy: null, origin } } : {}) });
    },
    [node.controllerId, node.surfaceId],
  );
  const mapContextMenu = useMapContextMenuSpecs(dispatch);
  const shellContextMenuFallback = useShellContextMenuFallback();
  const shellScope = useShellScopeOptional();
  const sessionFactory = useMemo(() => {
    return () => {
      const session = new JsonLayersCanvasSession(
        () => layersJsonRef.current ?? "[]",
        cameraRef.current,
        (next, origin) => {
          cameraRef.current = next;
          sessionRef.current?.updateCamera(next);
          schedulePresenceCamera();
          publishCanvasPresenceView(false);
          if (!cameraSyncRef.current) return;
          const keeps = canvasInteractionV1(layersJsonRef.current).keepsView !== null;
          if (keeps && origin === "tick") return;
          dueCameraRef.current = { camera: next, origin, fitted: keeps && (sessionRef.current?.fittedView(next) ?? false) };
          cameraCommit.due();
        },
        hasPointerActions ? (action, args) => {
          const allowed = pointerActionsRef.current;
          if (allowed === null || allowed.has(action)) return dispatch(action, args);
        } : undefined,
        () => framingRef.current,
        () => touchAddsToSelectionV1(windowInstanceId, shellScope?.rootRef ?? containerRef) ? "additive" : shellScope?.selection(windowInstanceId).get(),
        () => measureWindowChromeInsets(containerRef.current),
        {
          isCurrent: () => originalPortRef.current?.isCurrent() ?? false,
          open: (selector, signal) => originalPortRef.current?.open(selector, signal) ?? Promise.reject(Error("canvas-original.unavailable")),
        },
        () => rasterSourcesRef.current,
        (args) => dispatch("interactionSelect", args),
        shellScope?.rootRef,
        () => utilityRef.current(),
        (action, args) => dispatch(action, args),
        (kind, x, y) => {
          if (sessionRef.current !== session) return;
          const allowed = pointerActionsRef.current;
          if (!allowed || allowed.has(kind === "release" ? "canvasPointerUp" : "canvasDoubleClick")) textPressRef.current?.(kind, x, y);
        },
      );
      sessionRef.current = session;
      demandingSessionRef.current = null;
      session.followDrawings(windowInstanceId ?? node.surfaceId ?? "canvas");
      return session;
    };
  }, [dispatch, hasPointerActions, publishCanvasPresenceView, schedulePresenceCamera, shellScope, windowInstanceId]);

  const abandonPublications = useCallback(() => {
    cameraCommit.abandon();
    dueCameraRef.current = null;
    for (const publication of dispatchedCameras.current.splice(0)) publication.settle();
  }, []);
  publishDueCameraRef.current = () => {
    const due = dueCameraRef.current;
    dueCameraRef.current = null;
    if (!due || !cameraSyncRef.current) return;
    const pending = dispatchedCameras.current;
    if (pending.length === MAXIMUM_PENDING_CAMERA_PUBLICATIONS) pending.shift()?.settle();
    let settle = () => {};
    const publication: CameraPublication = { camera: due.camera, settled: new Promise<void>((resolve) => { settle = resolve; }), settle: () => settle() };
    pending.push(publication);
    const drop = () => {
      const index = pending.indexOf(publication);
      if (index >= 0) pending.splice(index, 1);
      publication.settle();
    };
    void Promise.resolve(dispatch("setCamera", { camera: due.camera, ...(due.fitted ? { fitted: true } : {}) }, due.origin)).then((outcome) => { if (publishesNothing(outcome)) drop(); }, drop);
  };
  useEffect(() => {
    if (publicationScope === null) return;
    const unregister = registerCameraPublication(publicationScope, () => {
      cameraCommit.flush();
      return Promise.all(dispatchedCameras.current.map((publication) => publication.settled));
    });
    return () => {
      unregister();
      abandonPublications();
    };
  }, [publicationScope, abandonPublications]);

  useEffect(() => {
    if (!hasScene) return;
    const framingEnded = Boolean(lastFraming.current && !scene?.framing);
    lastFraming.current = scene?.framing;
    if (!cameraSync) {
      const needsAdoption = framingEnded || dispatchedCameras.current.length > 0 || cameraCommit.pending() || !sameCanvasCamera(sceneCamera, lastSceneCamera.current);
      abandonPublications();
      lastSceneCamera.current = sceneCamera;
      if (needsAdoption && !sameCanvasCamera(sceneCamera, cameraRef.current)) {
        cameraRef.current = sceneCamera;
        (demandingSessionRef.current ?? sessionRef.current)?.updateCamera(sceneCamera);
        setPresenceCamera(sceneCamera);
      }
      return;
    }
    if (sameCanvasCamera(sceneCamera, lastSceneCamera.current)) return;
    lastSceneCamera.current = sceneCamera;
    const pending = dispatchedCameras.current;
    const acknowledged = pending.findIndex((publication) => sameCanvasCamera(sceneCamera, publication.camera));
    if (acknowledged >= 0) {
      for (const publication of pending.splice(0, acknowledged + 1)) publication.settle();
      return;
    }
    if (pending.length > 0 || cameraCommit.pending()) return;
    if (scene?.framing && canvasInteractionV1(scene.layersJson).keepsView !== null) return;
    if (sameCanvasCamera(sceneCamera, cameraRef.current)) return;
    cameraRef.current = sceneCamera;
    (demandingSessionRef.current ?? sessionRef.current)?.updateCamera(sceneCamera);
    setPresenceCamera(sceneCamera);
  }, [hasScene, sceneCamera, cameraSync, scene?.framing]);

  useEffect(() => abandonPublications, [dispatch, abandonPublications]);

  useEffect(() => windowInstanceId ? registerGestureProbeV1(windowInstanceId, () => {
    const session = demandingSessionRef.current ?? sessionRef.current;
    return { running: session?.holdsGesture() === true, cycle: session?.holdsCycle() === true };
  }, shellScope?.rootRef ?? containerRef) : undefined, [shellScope?.rootRef, windowInstanceId]);

  useEffect(() => trackCanvasSpaceV1(() => containerRef.current), []);
  useEffect(() => {
    const onFitKey = (event: KeyboardEvent) => {
      const scope = canvasFitKeyScopeV1(event, containerRef.current, fitShortcuts);
      if (!scope) return;
      if ((demandingSessionRef.current ?? sessionRef.current)?.fit(scope)) event.preventDefault();
    };
    document.addEventListener("keydown", onFitKey);
    return () => {
      document.removeEventListener("keydown", onFitKey);
    };
  }, [fitShortcuts]);

  const escapeToDraftRef = useRef(true);
  escapeToDraftRef.current = !(windowInput?.escape ?? false);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!editorOwnsEscape(containerRef.current, event)) return;
      const session = demandingSessionRef.current ?? sessionRef.current;
      if (cancelCapturedCanvasGestureV1(session, onGestureCancelled, event)) return;
      if (escapeToDraftRef.current && event.target instanceof Node && containerRef.current?.contains(event.target)) session?.cancelDraft();
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, []);

  useEffect(() => {
    const onModifierKey = (event: KeyboardEvent) => {
      if (event.repeat || !["Alt", "Shift", "Control", "Meta"].includes(event.key)) return;
      const session = demandingSessionRef.current ?? sessionRef.current;
      if (!session?.holdsGesture()) return;
      if (event.key === "Alt") event.preventDefault();
      session.modifiersChanged({ shift: event.shiftKey, ctrl: event.ctrlKey, meta: event.metaKey, alt: event.altKey });
    };
    window.addEventListener("keydown", onModifierKey, true);
    window.addEventListener("keyup", onModifierKey, true);
    return () => {
      window.removeEventListener("keydown", onModifierKey, true);
      window.removeEventListener("keyup", onModifierKey, true);
    };
  }, []);

  useEffect(() => {
    sessionRef.current?.syncLayersJson();
  }, [scene?.layersJson, scene?.rasterSourcesJson, scene?.framing]);

  useCanvasAppearanceSync(() => sessionRef.current?.renderFrame(), true, shellScope?.rootRef.current ?? undefined);

  const layersJsonRef = useRef(scene?.layersJson);
  layersJsonRef.current = scene?.layersJson;
  const rasterSourcesRef = useRef(scene?.rasterSourcesJson);
  rasterSourcesRef.current = scene?.rasterSourcesJson;
  const layersCacheRef = useRef<{ readonly json: string; readonly layers: readonly CanvasLayerRecord[] } | null>(null);

  /** 🐢️ `layersJson` can be sizeable and the resolver is called every animation frame while a
   * demonstration targets this surface — cache the parse, keyed by the source string's identity, so a
   * re-render with the same layers never re-parses. */
  const readLayers = useCallback((): readonly CanvasLayerRecord[] => {
    const json = layersJsonRef.current ?? "[]";
    const cached = layersCacheRef.current;
    if (cached && cached.json === json) return cached.layers;
    const layers = canvas2dLayerRecords(json) as readonly CanvasLayerRecord[];
    layersCacheRef.current = { json, layers };
    return layers;
  }, []);
  const { currentSignsV1, onCameraAskedV1, documentSwitchesV1 } = documentActivityForRootV1(shellScope?.rootRef ?? cameraRef);
  useEffect(() => currentSignsV1().present(), [currentSignsV1]);
  const tellsCamera = answersForCameraV1(Boolean(cameraSync), scene?.layersJson);
  useEffect(() => {
    if (!tellsCamera) return;
    return onCameraAskedV1(() => {
      if (cameraSyncRef.current && cameraRef.current) void dispatch("setCamera", { camera: cameraRef.current }, "tick");
    });
  }, [tellsCamera, dispatch, onCameraAskedV1, cameraRef]);
  useEffect(() => {
    let covered = documentSwitchesV1.current() !== null;
    return documentSwitchesV1.subscribe(() => {
      const now = documentSwitchesV1.current() !== null;
      if (covered && !now && cameraSyncRef.current && cameraRef.current && canvasInteractionV1(layersJsonRef.current).keepsView === null) void dispatch("setCamera", { camera: cameraRef.current }, "tick");
      covered = now;
    });
  }, [dispatch, documentSwitchesV1, cameraRef]);
  /** 🗺️ Centres the view on a drawing point the way a gesture does, for the navigator map. */
  const moveView = useCallback((x: number, y: number) => (demandingSessionRef.current ?? sessionRef.current)?.moveCamera({ ...cameraRef.current, x, y }), [cameraRef]);
  return { gestureOwner: shellScope?.rootRef ?? containerRef, sessionRef, textPressRef, deactivateSession, moveView, windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch, mapContextMenu, shellContextMenuFallback, setContextMenu, onCanvasResize, scene, emptySceneLabel, onPresencePointerMove, onPresencePointerLeave, sessionFactory, onSessionReady, activeUtility, readUtility, viewportSize, presenceRuntimeKey, presenceWindowId, localPresenceActor, presenceCamera, contextMenuTitleLabel, contextMenu };
}

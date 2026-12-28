/** 🎬️ Action dispatch, the context menu dispatch builder, gesture reasons, begin and end of a gesture, camera publication, the wheel gesture and the pointer-down gesture recognisers.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | FlowGraphCanvasHost}: `useFlowDispatchAndGestures` runs the original statements in order and returns the bindings later hooks and the render read; the component merges them into the shared core object.
 */

import { surfaceActionArgs } from "../../🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState
} from "../../⚛️react-port/🟦️.ts";
import { GestureRecognizer, nodeGraphActions } from "@semio-tech/framework";
import { useAppKeybindingsByActionId, useShellContextMenuFallback } from "@semio-tech/framework-os/modules/renderer/engine/elements/Interpreter/surface-menu";
import { nodeGraphViewportActionArgs, parseNodeGraphSessionViewport, resolveHostSnapshotWidgetInstanceId } from "../🧰️graph-core/🟦️.ts";
import { useGraphSliderLanes } from "../🖼️dag-overlays/🟦️.tsx";
import { createGraphCameraDriver, createGraphWheelClassifier, graphWheelCamera, type GraphWheelSample, type GraphScreenPoint } from "../🎥️camera/🟦️.ts";
import { issueFlowGestureStep, observeFlowTask, readFlowTask } from "../🔄️flow-session-sync/🟦️.ts";
import { tidyFlowSelection } from "../🪟️view-tools/🟦️.ts";
import type { FlowCoreAfterFlowPickAndSpotlight } from "../🎯️flow-pick-spotlight/🟦️.ts";
import { createFlowCameraGesture } from "../🧷️flow-canvas-contract/🟦️.ts";
import type { FlowCoreAfterFlowSurfaceState } from "../🧱️flow-surface-state/🟦️.ts";
//#region 🔖️NodeGraphHost
//#region 🔖️flow-graph-canvas-host
//#region FlowGraphCanvasHost

/** 🖼️ Asks for one image file and hands it on as a data URL; nothing happens when the picker is closed. */
export function pickImage(picked: (dataUrl: string) => void): void {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = "image/*";
  input.onchange = () => {
    const file = input.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => picked(String(reader.result));
    reader.readAsDataURL(file);
  };
  input.click();
}

export type FlowCoreAfterFlowDispatchAndGestures = FlowCoreAfterFlowSurfaceState & ReturnType<typeof useFlowDispatchAndGestures>;

export function useFlowDispatchAndGestures(core: FlowCoreAfterFlowSurfaceState) {
  const { scene, surfaceId, controllerId, onAction, sessionRef, schedulerRef, containerRef } = core;
  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>) => onAction({ controllerId, action, args: surfaceActionArgs(surfaceId, args) }),
    [controllerId, onAction, surfaceId],
  );

  const dispatchRef = useRef(dispatch);
  dispatchRef.current = dispatch;

  const flowMenuKeysByActionId = useAppKeybindingsByActionId();
  const shellContextMenuFallback = useShellContextMenuFallback();
  /** 🖱️ Builds the dispatch sink for one flow-graph context-menu opening — bound to that opening's own
   * `widgetId`/coordinates rather than closing over the (async, not-yet-committed) `contextMenu` state,
   * so `openInstance`'s fixture lookup always resolves against the widget actually right-clicked. */
  const buildFlowMenuDispatch = useCallback(
    (widgetId: string | undefined, x: number, y: number) => (action: string, args?: Record<string, unknown>) => {
      if (action === "openSpotlight") {
        const host = containerRef.current;
        if (host) core.openSpotlightAtClient(x, y, host);
        return;
      }
      if (action === "replaceImage") {
        pickImage((value) => dispatch("patchFlowWidgets", { widgetIds: [args?.id], field: "src", value }));
        return;
      }
      if (action === "reorganize" && Array.isArray(args?.path)) {
        const later = core as FlowCoreAfterFlowSurfaceState & FlowCoreAfterFlowPickAndSpotlight;
        const session = later.sessionRef.current;
        if (!session) return;
        observeFlowTask(session, "setSelection", session.setSelection(JSON.stringify({ nodes: (scene.nodes ?? []).map((node) => node.id), edges: [], handles: [] })));
        tidyFlowSelection(later);
        return;
      }
      dispatch(action, action === "openInstance" ? { ...args, instanceId: resolveHostSnapshotWidgetInstanceId(scene.hostSnapshotJson, widgetId) } : args);
    },
    [dispatch, scene.hostSnapshotJson, scene.nodes],
  );

  /** 🤹 The gesture reasons holding this surface open right now. A surface can be under two at once
   * (a wheel gesture arriving mid-drag), so "is a gesture active" is a set membership rather than a
   * boolean that the second `end` would clear while the first still runs. */
  const gestureReasonsRef = useRef<Set<string>>(new Set());
  const cameraPanRef = useRef(false);
  const isGestureActive = useCallback(() => gestureReasonsRef.current.size > 0, []);

  /** 🎬️ Opens a gesture: the demand scheduler goes continuous for its duration, so every repaint the
   * gesture asks for is coalesced onto a rAF instead of issued per input event. */
  const beginGesture = useCallback((reason: string) => {
    gestureReasonsRef.current.add(reason);
    schedulerRef.current?.beginContinuous(reason);
    schedulerRef.current?.invalidate();
  }, []);

  /** 🧾️ A scene that arrived while a gesture held the session, and the camera-only gestures that owe
   * it an apply when they end.
   *
   * The scene effect skips its sync while a gesture is live — a drag holds live fixture edits the
   * session must not have overwritten — and it only ever runs again on the NEXT scene, so a scene
   * that arrived during a gesture was dropped for good. With gestures now covering wheel and pan as
   * well as slider drags, that window is wide enough to swallow a real edit: a `reorganize` issued
   * just after a zoom moved every widget in the plugin and none on the board
   * (`📓️flow-scroll-render-perf-2026-09-15.md` §7). A camera gesture holds no fixture edits, so its
   * end can simply apply what it deferred; a content gesture's own commit brings the next scene. */
  const deferredSceneRef = useRef(false);
  const cameraOnlyGestureEndRef = useRef(false);
  const applyDeferredSceneRef = useRef<() => void>(() => {});

  const endGesture = useCallback((reason: string) => {
    if (!gestureReasonsRef.current.delete(reason)) return;
    schedulerRef.current?.endContinuous(reason);
    if (gestureReasonsRef.current.size === 0 && deferredSceneRef.current && (reason === "wheel" || cameraOnlyGestureEndRef.current)) {
      deferredSceneRef.current = false;
      applyDeferredSceneRef.current();
    }
    schedulerRef.current?.invalidate();
  }, []);

  /** 🎥️ Publishes the live board camera to the plugin — ONCE, when a camera gesture has settled.
   *
   * The camera is board state, not plugin state: `wheelScreen`/`pointerMoveScreen` move it and the
   * board repaints from it with no guest involved. `nodeGraphViewport` exists so the NEXT open of
   * this graph honours where the user left the view, which is a per-gesture fact, not a per-tick one.
   * Dispatching it per wheel tick cost a `performInvocation` → `refreshUi` → React commit for every
   * notch of the wheel: measured at 30 ticks → 5–9 guest hops, 1 board paint, and a median
   * tick-to-paint of 653–1110 ms (`📓️flow-scroll-render-perf-2026-09-15.md` §2). */
  const publishCameraRef = useRef<() => void>(() => {});
  const publishCamera = useCallback(() => {
    const session = sessionRef.current;
    if (!session) return;
    observeFlowTask(session, "viewport:settle", session.viewport(), (value) => {
      dispatch(nodeGraphActions.viewport, nodeGraphViewportActionArgs(parseNodeGraphSessionViewport(value)));
    });
  }, [dispatch]);
  publishCameraRef.current = publishCamera;

  /** 🕹️ The one writer of the board camera from the browser side: wheel, pinch, keys and reveals are steps on it, so their movement is proportional and never races the session. */
  const cameraDriver = useMemo(
    () =>
      createGraphCameraDriver({
        read: async () => {
          const session = sessionRef.current;
          if (!session) throw new Error("flow session is gone");
          return parseNodeGraphSessionViewport(await readFlowTask(session.viewport()));
        },
        write: (camera) => {
          const session = sessionRef.current;
          if (!session) return;
          issueFlowGestureStep(session.setCamera(camera.x, camera.y, camera.zoom));
          schedulerRef.current?.invalidate();
        },
      }),
    [],
  );
  const zoomPinnedRef = useRef(false);
  const pinZoomLevel = useCallback((pinned: boolean) => {
    const session = sessionRef.current;
    if (!session || zoomPinnedRef.current === pinned) return;
    zoomPinnedRef.current = pinned;
    issueFlowGestureStep(session.setWheelZoomActive(pinned));
  }, []);
  const endCameraGesture = useCallback(
    (reason: string) => {
      cameraDriver.reset();
      pinZoomLevel(false);
      endGesture(reason);
    },
    [cameraDriver, endGesture, pinZoomLevel],
  );

  /** 🖱️ A wheel gesture has no release event, so its end is the absence of the next tick: every tick
   * restarts {@link FLOW_CAMERA_GESTURE_SETTLE_MS}, and the gesture settles once when they stop. */
  const wheelGesture = useMemo(
    () =>
      createFlowCameraGesture({
        begin: beginGesture,
        end: endCameraGesture,
        invalidate: () => schedulerRef.current?.invalidate(),
        publish: () => publishCameraRef.current(),
        schedule: (run, delayMs) => setTimeout(run, delayMs),
        cancel: (handle) => clearTimeout(handle as ReturnType<typeof setTimeout>),
      }),
    [beginGesture, endCameraGesture],
  );

  useEffect(() => () => wheelGesture.dispose(), [wheelGesture]);

  const handleGesturePointerDown = useCallback(() => {
    beginGesture("gesture");
  }, [beginGesture]);

  const [wheelClassifier] = useState(() => createGraphWheelClassifier());
  const applyWheel = useCallback(
    (sample: GraphWheelSample, at: GraphScreenPoint) => {
      const container = containerRef.current;
      if (!sessionRef.current || !container) return;
      const rect = container.getBoundingClientRect();
      const kind = wheelClassifier(sample);
      wheelGesture.tick();
      if (kind !== "pan") pinZoomLevel(true);
      cameraDriver.apply((camera) => graphWheelCamera(camera, { width: rect.width, height: rect.height }, at, sample, kind));
    },
    [cameraDriver, pinZoomLevel, wheelClassifier, wheelGesture],
  );

  const { sliderLane } = useGraphSliderLanes(surfaceId, dispatchRef);
  const [gestureRecognizer] = useState(() => new GestureRecognizer());
  const pinchLogScaleRef = useRef(0);

  return {
    dispatch, dispatchRef, flowMenuKeysByActionId, shellContextMenuFallback, buildFlowMenuDispatch, cameraPanRef,
    isGestureActive, deferredSceneRef, cameraOnlyGestureEndRef, applyDeferredSceneRef, endGesture, publishCameraRef,
    wheelGesture, cameraDriver, applyWheel, handleGesturePointerDown, sliderLane, gestureRecognizer, pinchLogScaleRef
  };
}
//#endregion FlowGraphCanvasHost
//#endregion 🔖️flow-graph-canvas-host
//#endregion 🔖️NodeGraphHost

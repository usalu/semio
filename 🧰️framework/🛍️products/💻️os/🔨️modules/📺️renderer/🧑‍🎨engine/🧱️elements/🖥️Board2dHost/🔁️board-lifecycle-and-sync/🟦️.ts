/** 🔁️ Board2dHost lifecycle and sync: the layout effect that creates the board session and the scene sync effects that feed the session and the canvas appearance. */
import { WindowInstanceIdContext } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useContext, useEffect, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { useCanvasAppearanceSync } from "@semio-tech/ui-react";
import { syncSessionCanvasTheme } from "@semio-tech/ui-styling";
import { type DemandFrameSchedulerV1, createDemandFrameScheduler, frameDemandingSessionV1, type Board2dWasmSession } from "@semio-tech/framework/canvas/react-renderer";
import { usePresenceRuntimeKeyV1 } from "../../👕️canvas-presence/🟦️.tsx";
import { type Board2dPeer } from "../../🪪️WasmSessionLoader/🟦️.tsx";
import { parseBoard2dAreaBrushSize, parseBoard2dTransformFlags, parseBoardCamera } from "../🔬️board-parsing/🟦️.ts";
import { applyBoard2dHighlightedIds, applyToSession, boardPeerOwnsGesture, registerBoard2dPeer, shouldDeferBoardSnapshot, unregisterBoard2dPeer } from "../🔄️session-sync/🟦️.ts";
import type { BoardCore2 } from "../💡️board-suggestions-and-events/🟦️.ts";

// #region Board2dHost
/** 🔁️ Creates the board session and keeps it in step with the scene lanes. */
export function useBoardLifecycleAndSync(core: BoardCore2) {
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const { setAnnotationFrame, setSnapshotProjection, syncBoardStyle, applyPendingSnapshotIfReady, cancelSnapshotFrame, discardPendingSnapshot, setSnapshotPending, board2dHostShellScope, boardStatusRef, boardSelectionPendingRef, bootSyncedRef, cameraInteractionActiveRef, canvasRef, containerRef, readUtility, syncUtility, factory, node, onPeerGestureEndedRef, peerRef, peerScope, pendingSelectionJsonRef, pendingSnapshotSceneRef, publishBoardVitals, publishBoardVitalsRef, syncGuestHover, rawSessionRef, readContainerSize, scene, schedulerRef, sessionEpoch, sessionRef, rememberGuestSelection, setSessionEpoch, setSessionError, vitalsPendingRef } = core;

  const activeUtility = readUtility();
  const presenceRuntimeKey = usePresenceRuntimeKeyV1();
  const [presentedViewport, setPresentedViewport] = useState<{ cameraJson: string; size: readonly [number, number] }>();
  const needsViewport = Boolean(presenceRuntimeKey || scene?.toolRunTrace || presentedViewport);
  const needsViewportRef = useRef(needsViewport);
  needsViewportRef.current = needsViewport;

  useEffect(() => {
    if (needsViewport) schedulerRef.current?.invalidate();
  }, [needsViewport]);

  //#region SessionLifecycle
  useLayoutEffect(() => {
    boardSelectionPendingRef.current = { count: 0 };
    setAnnotationFrame("");
    setPresentedViewport(undefined);
    setSnapshotProjection();
    rememberGuestSelection("[]");
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container) return undefined;
    if (!factory) throw new Error("The current app has no registered board session factory.");
    let disposed = false;
    let resizeObserver: ResizeObserver | null = null;
    let owner: Board2dWasmSession | null = null;
    let ownerHandle: Board2dWasmSession | null = null;
    let ownerScheduler: DemandFrameSchedulerV1 | null = null;
    let peer: Board2dPeer | null = null;
    let booting = false;
    const release = (): void => {
      const session = owner;
      owner = null;
      ownerScheduler?.dispose();
      if (schedulerRef.current === ownerScheduler) schedulerRef.current = null;
      if (sessionRef.current === ownerHandle) sessionRef.current = null;
      if (rawSessionRef.current === session) rawSessionRef.current = null;
      session?.free();
    };
    const fail = (error: unknown): void => {
      resizeObserver?.disconnect();
      unregisterBoard2dPeer(peerScope, node.controllerId, node.surfaceId, peer);
      let failure = error instanceof Error ? error : new Error(String(error));
      if (!booting) {
        try { release(); } catch (releaseError) {
          failure = new AggregateError([failure, releaseError], `${failure.message}; release failed: ${releaseError instanceof Error ? releaseError.message : String(releaseError)}`);
        }
      }
      if (!disposed) setSessionError(failure);
    };

    void factory.create().then((session) => {
      if (disposed) {
        session.free();
        return;
      }
      owner = session;
      let canvasSize: readonly [number, number] = [1, 1];
      const scheduler = createDemandFrameScheduler(() => {
        try {
          session.renderFrame();
          setAnnotationFrame(session.annotationPaintStateJson?.() ?? "");
          if (needsViewportRef.current) {
            const cameraJson = session.cameraJson?.();
            const size = canvasSize;
            if (cameraJson !== undefined) setPresentedViewport(previous =>
              previous?.cameraJson === cameraJson && previous.size[0] === size[0] && previous.size[1] === size[1] ? previous : { cameraJson, size },
            );
          }
        } catch (error) {
          fail(error);
          return;
        }
        if (!vitalsPendingRef.current) return;
        vitalsPendingRef.current = false;
        publishBoardVitalsRef.current();
      });
      const handle = frameDemandingSessionV1(session, scheduler);
      ownerScheduler = scheduler;
      ownerHandle = handle;

      const applySize = (): void => {
        const nextDpr = globalThis.devicePixelRatio || 1;
        const { w, h } = readContainerSize();
        session.setSize(w, h, nextDpr);
        canvasSize = [w, h];
        scheduler.invalidate();
      };

      const boot = async (): Promise<void> => {
        let { w, h } = readContainerSize();
        for (let attempt = 0; attempt < 240 && (w < 64 || h < 64); attempt += 1) {
          await new Promise<void>((resolve) => {
            if (typeof globalThis.requestAnimationFrame === "function") globalThis.requestAnimationFrame(() => resolve());
            else queueMicrotask(resolve);
          });
          if (disposed) return;
          ({ w, h } = readContainerSize());
        }
        const dpr = globalThis.devicePixelRatio || 1;
        await session.attach_canvas(canvas, w, h, dpr);
        if (disposed) return;
        applySize();
        syncSessionCanvasTheme(session, board2dHostShellScope?.rootRef.current ?? undefined);
        schedulerRef.current = scheduler;
        rawSessionRef.current = session;
        sessionRef.current = handle;
        peer = { session: handle, onPeerGestureEnded: (settlement) => onPeerGestureEndedRef.current(settlement) };
        peerRef.current = peer;
        registerBoard2dPeer(peerScope, node.controllerId, node.surfaceId, peer);
        resizeObserver =
          typeof ResizeObserver === "undefined"
            ? null
            : new ResizeObserver(() => {
                applySize();
              });
        resizeObserver?.observe(container);
        scheduler.paintNow();
        setSessionEpoch((epoch) => epoch + 1);
      };

      booting = true;
      void boot().finally(() => {
        booting = false;
        if (disposed) release();
      }).catch(fail);
    }).catch(fail);

    return () => {
      disposed = true;
      cancelSnapshotFrame();
      pendingSnapshotSceneRef.current = null;
      bootSyncedRef.current = false;
      resizeObserver?.disconnect();
      ownerScheduler?.dispose();
      unregisterBoard2dPeer(peerScope, node.controllerId, node.surfaceId, peer);
      if (peerRef.current === peer) peerRef.current = null;
      if (sessionRef.current === ownerHandle) sessionRef.current = null;
      if (!booting) release();
    };
  }, [node.controllerId, node.surfaceId, readContainerSize, factory?.create, factory?.pluginId, factory?.appId, factory?.instanceId, peerScope, board2dHostShellScope, Boolean(scene)]);
  //#endregion SessionLifecycle

  useEffect(() => { if (!scene) setAnnotationFrame(""); }, [scene, setAnnotationFrame]);

  //#region SceneSync
  useEffect(() => {
    if (!scene) { discardPendingSnapshot(); return; }
    cancelSnapshotFrame();
    pendingSnapshotSceneRef.current = scene;
    setSnapshotPending(shouldDeferBoardSnapshot(scene));
    const session = sessionRef.current;
    if (!session) return;
    applyPendingSnapshotIfReady(session);
  }, [applyPendingSnapshotIfReady, cancelSnapshotFrame, discardPendingSnapshot, sessionEpoch, scene?.snapshotJson]);

  useEffect(() => {
    const session = sessionRef.current;
    if (!scene || !session || pendingSnapshotSceneRef.current || boardStatusRef.current.snapshotParsed !== true) return;
    syncBoardStyle(session, scene);
  }, [syncBoardStyle, sessionEpoch, scene?.glyphCatalogsJson, scene?.placementCompatibilityJson]);

  useEffect(() => {
    if (!scene) return;
    const session = sessionRef.current;
    if (!session || pendingSnapshotSceneRef.current || boardStatusRef.current.snapshotParsed !== true) return;
    if (boardSelectionPendingRef.current.count > 0) { rememberGuestSelection(scene.selectionJson); return; }
    if (boardPeerOwnsGesture(peerScope, node.controllerId, node.surfaceId)) {
      pendingSelectionJsonRef.current = scene.selectionJson;
      return;
    }
    applyToSession(session, (s) => {
      if (s.setSelectionIdsJsonSilent) s.setSelectionIdsJsonSilent(scene.selectionJson);
      else s.setSelectionIdsJson(scene.selectionJson);
      rememberGuestSelection(scene.selectionJson);
    });
  }, [peerScope, sessionEpoch, scene?.selectionJson, node.controllerId, node.surfaceId, rememberGuestSelection]);

  useEffect(() => {
    if (!scene) return;
    const session = sessionRef.current;
    if (!session || pendingSnapshotSceneRef.current || boardStatusRef.current.snapshotParsed !== true || session.defersDescriptorSyncFromJs?.() || cameraInteractionActiveRef.current) return;
    applyToSession(session, (s) => {
      const camera = parseBoardCamera(scene.cameraJson);
      if (!camera) return;
      if (s.setCameraSilent) s.setCameraSilent(camera.x, camera.y, camera.zoom);
      else s.setCamera(camera.x, camera.y, camera.zoom);
    });
  }, [sessionEpoch, scene?.cameraJson]);

  useEffect(() => {
    const session = sessionRef.current;
    if (!scene || !session || pendingSnapshotSceneRef.current || boardStatusRef.current.snapshotParsed !== true) return;
    syncGuestHover(session, scene.hoveredId ?? null);
  }, [syncGuestHover, sessionEpoch, scene?.hoveredId]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, syncUtility);
  }, [sessionEpoch, syncUtility, activeUtility]);

  useEffect(() => {
    if (!scene || pendingSnapshotSceneRef.current || boardStatusRef.current.snapshotParsed !== true) return;
    applyBoard2dHighlightedIds(sessionRef.current, scene);
  }, [sessionEpoch, scene?.highlightedIdsJson]);

  useEffect(() => {
    if (!scene) return;
    const updateOptions = () => {
      const mode = board2dHostShellScope?.selection(windowInstanceId).get() ?? "replace";
      applyToSession(sessionRef.current, (session) =>
        session.setSelectionOptions?.(scene.selectionMethod, mode, scene.selectableNodes !== false, scene.selectableEdges !== false, scene.selectableHandles !== false),
      );
    };
    updateOptions();
    return board2dHostShellScope?.selection(windowInstanceId).subscribe(updateOptions);
  }, [sessionEpoch, scene?.snapshotJson, scene?.selectionMethod, scene?.selectableNodes, scene?.selectableEdges, scene?.selectableHandles, board2dHostShellScope, windowInstanceId]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, (session) => session.setGridVisible?.(scene.gridVisible !== false));
  }, [sessionEpoch, scene?.gridVisible]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, (session) => session.setGridSnapEnabled?.(scene.gridSnapEnabled));
  }, [sessionEpoch, scene?.gridSnapEnabled]);

  useEffect(() => {
    if (!scene) return;
    const flags = parseBoard2dTransformFlags(scene.transformFlags);
    applyToSession(sessionRef.current, (session) => session.setTransformFlags?.(flags.move, flags.rotate));
    publishBoardVitals();
  }, [publishBoardVitals, sessionEpoch, scene?.transformFlags]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, (session) => session.setGridFactor?.(scene.gridFactor));
  }, [sessionEpoch, scene?.gridFactor]);

  useEffect(() => {
    if (!scene) return;
    const size = parseBoard2dAreaBrushSize(scene.areaBrushSize);
    applyToSession(sessionRef.current, (session) => session.setAreaBrushExtent?.(size.width, size.height));
  }, [sessionEpoch, scene?.areaBrushSize]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, (session) => session.setPlacementNamingJson?.(scene.placementNaming ?? null));
  }, [sessionEpoch, scene?.placementNaming]);

  useEffect(() => {
    if (!scene || scene.suggestionOffset <= 0) return;
    applyToSession(sessionRef.current, (session) => session.setSuggestionOffset?.(scene.suggestionOffset));
  }, [sessionEpoch, scene?.suggestionOffset]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, (session) => session.setBrushKindWeights?.(scene.brushWeightsJson));
  }, [sessionEpoch, scene?.brushWeightsJson]);

  useEffect(() => {
    if (!scene) return;
    applyToSession(sessionRef.current, (session) => {
      if (scene.lodMode === "automatic") {
        session.setAutomaticLod?.(true);
      } else {
        session.setAutomaticLod?.(false);
        session.setForcedDrawLodLabel?.(scene.lodMode);
      }
    });
  }, [sessionEpoch, scene?.lodMode]);
  //#endregion SceneSync

  useEffect(() => {
    publishBoardVitals();
  });

  useCanvasAppearanceSync(
    () => {
      syncSessionCanvasTheme(sessionRef.current, board2dHostShellScope?.rootRef.current ?? undefined);
      schedulerRef.current?.invalidate();
    },
    true,
    board2dHostShellScope?.rootRef.current ?? undefined,
  );
  return { presentedViewport, presenceRuntimeKey };
}

export type BoardCore3 = BoardCore2 & ReturnType<typeof useBoardLifecycleAndSync>;
// #endregion Board2dHost

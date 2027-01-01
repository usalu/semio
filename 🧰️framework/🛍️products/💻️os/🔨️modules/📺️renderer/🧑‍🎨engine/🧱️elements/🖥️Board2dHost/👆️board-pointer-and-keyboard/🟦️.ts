/** 👆️ Board2dHost pointer and keyboard: the presence publishing, the canvas pointer effect and the keyboard effects. */
import { pointerPressButtonV1, selectionToggleModifierV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { isEditorElement } from "../../⌨️editor-input/🟦️.ts";
import { attachTouchContextMenuV1 } from "../../👆️long-press/🟦️.ts";
import {useBoardBrowseCamera} from "../🧭️board-browse-camera/🟦️.ts";
import { applyBoardKey } from "../⌨️keyboard/🟦️.ts";
import { useCallback, useEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { useLocalPresenceActorIdV1 } from "../../👕️canvas-presence/🟦️.tsx";
import { PRESENCE_VIEW_PUBLISH_MIN_INTERVAL_MS, publishLocalPresenceWindowViewV1, clearLocalPresenceWindowViewV1 } from "../../👕️canvas-presence/🟦️.ts";
import { board2dCameraActionArgs, board2dFloat32Decimal, parseBoardCamera } from "../🔬️board-parsing/🟦️.ts";
import { board2dPinchCamera, boardScreenToWorld } from "../📍️drop-and-camera/🟦️.ts";
import { beginBoardPeerGesture, endBoardPeerGesture, notifyBoardPeersGestureEnded } from "../🔄️session-sync/🟦️.ts";
import type { BoardCore3 } from "../🔁️board-lifecycle-and-sync/🟦️.ts";
import { type Board2dWasmSession } from "@semio-tech/framework/canvas/react-renderer";

// #region Board2dHost
/** 👆️ Wires the canvas pointer gestures, presence and keyboard of the board. */
export function useBoardPointerAndKeyboard(core: BoardCore3) {
  useBoardBrowseCamera(core);
  const { applyPendingSelectionIfReady, applyPendingSnapshotIfReady, beginCameraInteraction, boardStatusRef, canvasRef, containerRef, readUtility, syncUtility, dispatchBufferedEvents, drainAndMaybeFlush, drainIntoBuffer, flushBoardEvents, gestureRecognizer, hoverActiveRef, node, peerRef, peerScope, pendingCameraDispatchRef, pendingEventRowsRef, publishBoardVitals, readContainerSize, requestContextMenu, scene, sceneRef, scheduleRender, sessionRef, setLocalSelectionJson, settleGestureEnd, suggestionMenuOwnsThisWindow, windowInstanceId } = core;
  //#region Pointer

  const presencePublishAtRef = useRef(0);
  const { presenceRuntimeKey } = core;
  const presenceWindowId = windowInstanceId ?? node.surfaceId ?? "board";
  const localPresenceActor = useLocalPresenceActorIdV1(presenceRuntimeKey);
  useEffect(() => presenceRuntimeKey ? () => clearLocalPresenceWindowViewV1(presenceWindowId, presenceRuntimeKey) : undefined, [presenceWindowId, presenceRuntimeKey]);
  const publishBoardPresenceView = useCallback((screenPoint: { readonly x: number; readonly y: number } | null) => {
    if (!presenceRuntimeKey) return;
    const now = Date.now();
    if (screenPoint && now - presencePublishAtRef.current < PRESENCE_VIEW_PUBLISH_MIN_INTERVAL_MS) return;
    presencePublishAtRef.current = now;
    const cameraJson = sessionRef.current?.cameraJson() ?? sceneRef.current?.cameraJson ?? "";
    const camera = parseBoardCamera(cameraJson) ?? { x: 0, y: 0, zoom: 1 };
    const size = readContainerSize();
    const world = screenPoint ? boardScreenToWorld(cameraJson, size, screenPoint) : null;
    publishLocalPresenceWindowViewV1(presenceRuntimeKey, presenceWindowId, {
      windowId: presenceWindowId,
      space: "canvas",
      kind: { kind: "canvas", x: camera.x, y: camera.y, zoom: camera.zoom },
      size: [size.w, size.h],
      ...(world ? { pointer: [world.x, world.y, 0] as const } : {}),
    });
  }, [presenceWindowId, presenceRuntimeKey, readContainerSize]);

  useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container || !scene?.interactive) return undefined;

    const clientToLocal = (clientX: number, clientY: number): { x: number; y: number } => {
      const rect = canvas.getBoundingClientRect();
      return { x: board2dFloat32Decimal(clientX) - rect.left, y: board2dFloat32Decimal(clientY) - rect.top };
    };
    const ownsPointer = (event: Pick<PointerEvent, "pointerId">): boolean => gestureRecognizer.pointers.some(({ pointerId }) => pointerId === event.pointerId);

    /** 🤏️ Abandons the single-pointer lane the moment a SECOND contact lands: the marquee/pick
     * gesture the first finger started must not keep growing under a pinch, and its pointer capture must
     * not swallow the second finger's moves. */
    const yieldToPinch = (session: Board2dWasmSession, point: { x: number; y: number }): void => {
      if (session.cancelAreaSelect?.()) session.pointerUpScreen(point.x, point.y, false, false, false);
      else session.pointerCancelScreen();
      for (const tracked of gestureRecognizer.pointers) {
        if (canvas.hasPointerCapture?.(tracked.pointerId)) canvas.releasePointerCapture(tracked.pointerId);
      }
      endBoardPeerGesture(peerScope, node.controllerId, node.surfaceId, peerRef.current);
      const flushed = settleGestureEnd(session);
      dispatchBufferedEvents();
      notifyBoardPeersGestureEnded(peerScope, node.controllerId, node.surfaceId, flushed);
      scheduleRender();
    };

    const onPointerDown = (event: PointerEvent): void => {
      if (event.button !== 0 && event.button !== 1) return;
      event.stopPropagation();
      const session = sessionRef.current;
      if (!session) return;
      canvas.focus({ preventScroll: true });
      hoverActiveRef.current = true;
      const point = clientToLocal(event.clientX, event.clientY);
      const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: point.x, y: point.y });
      if (verdict.kind === "pinchBegin") {
        yieldToPinch(session, point);
        beginCameraInteraction();
        return;
      }
      if (verdict.kind !== "single") return;
      syncUtility(session);
      if (event.isTrusted) canvas.setPointerCapture?.(event.pointerId);
      beginBoardPeerGesture(peerScope, node.controllerId, node.surfaceId, peerRef.current);
      session.pointerDownScreen(point.x, point.y, pointerPressButtonV1(event), event.shiftKey, selectionToggleModifierV1(event));
      scheduleRender();
    };

    const onPointerMove = (event: PointerEvent): void => {
      if (!ownsPointer(event) && (gestureRecognizer.pointers.length > 0 || event.target !== canvas)) return;
      const session = sessionRef.current;
      if (!session) return;
      const point = clientToLocal(event.clientX, event.clientY);
      const verdict = gestureRecognizer.move({ pointerId: event.pointerId, x: point.x, y: point.y });
      if (verdict.kind === "pinch") {
        beginCameraInteraction();
        const camera = board2dPinchCamera(session.cameraJson(), verdict.step, readContainerSize());
        if (!camera) return;
        if (session.setCameraSilent) session.setCameraSilent(camera.x, camera.y, camera.zoom);
        else session.setCamera(camera.x, camera.y, camera.zoom);
        pendingCameraDispatchRef.current = { camera };
        publishBoardPresenceView(point);
        scheduleRender();
        return;
      }
      if (verdict.kind !== "single") return;
      session.pointerMoveScreen(point.x, point.y, event.shiftKey, selectionToggleModifierV1(event), event.altKey);
      publishBoardPresenceView(point);
      scheduleRender();
      drainAndMaybeFlush();
    };

    const onPointerUp = (event: PointerEvent): void => {
      if (!ownsPointer(event)) return;
      const session = sessionRef.current;
      if (!session) return;
      const verdict = gestureRecognizer.up(event.pointerId);
      if (canvas.hasPointerCapture?.(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
      if (verdict.kind !== "single") return;
      const point = clientToLocal(event.clientX, event.clientY);
      session.pointerUpScreen(point.x, point.y, event.shiftKey, selectionToggleModifierV1(event), event.altKey);
      if (!hoverActiveRef.current) session.pointerLeaveScreen?.(event.altKey);
      endBoardPeerGesture(peerScope, node.controllerId, node.surfaceId, peerRef.current);
      const flushed = settleGestureEnd(session);
      scheduleRender();
      dispatchBufferedEvents();
      notifyBoardPeersGestureEnded(peerScope, node.controllerId, node.surfaceId, flushed);
    };

    const onPointerCancel = (event: Pick<PointerEvent, "pointerId">): void => {
      if (!ownsPointer(event)) return;
      const session = sessionRef.current;
      const verdict = gestureRecognizer.up(event.pointerId);
      if (canvas.hasPointerCapture?.(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
      if (!session || verdict.kind !== "single") return;
      session.pointerCancelScreen();
      endBoardPeerGesture(peerScope, node.controllerId, node.surfaceId, peerRef.current);
      pendingCameraDispatchRef.current = null;
      drainIntoBuffer();
      pendingEventRowsRef.current = [];
      boardStatusRef.current.pendingEvents = 0;
      setLocalSelectionJson(null);
      applyPendingSnapshotIfReady(session);
      applyPendingSelectionIfReady(session);
      publishBoardVitals();
      scheduleRender();
      notifyBoardPeersGestureEnded(peerScope, node.controllerId, node.surfaceId, false);
    };
    const onLostPointerCapture = (event: PointerEvent): void => {
      if (!gestureRecognizer.latched) onPointerCancel(event);
    };

    const onPointerEnter = (): void => {
      hoverActiveRef.current = true;
    };

    const onPointerLeave = (event: PointerEvent): void => {
      hoverActiveRef.current = false;
      publishBoardPresenceView(null);
      if (gestureRecognizer.pointers.length > 0) return;
      const session = sessionRef.current;
      if (!session) return;
      session.pointerLeaveScreen?.(event.altKey);
      endBoardPeerGesture(peerScope, node.controllerId, node.surfaceId, peerRef.current);
      const flushed = settleGestureEnd(session);
      scheduleRender();
      dispatchBufferedEvents();
      notifyBoardPeersGestureEnded(peerScope, node.controllerId, node.surfaceId, flushed);
    };

    /** 🐁️ Wheel-zoom stays instant locally (WASM renders every tick via `scheduleRender`); only the React-visible camera echo and event flush are deferred until the gesture settles via `beginCameraInteraction`'s timeout. */
    const onWheel = (event: WheelEvent): void => {
      if (isEditorElement(event.target) && event.target.closest("[data-canvas-outline]")) return;
      event.preventDefault();
      event.stopPropagation();
      const session = sessionRef.current;
      if (!session) return;
      beginCameraInteraction();
      const point = clientToLocal(event.clientX, event.clientY);
      const delta = event.deltaY * (event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 16 : event.deltaMode === WheelEvent.DOM_DELTA_PAGE ? 400 : 1);
      session.wheelScreen(point.x, point.y, delta);
      scheduleRender();
      const cameraArgs = board2dCameraActionArgs(session.cameraJson());
      if (cameraArgs) pendingCameraDispatchRef.current = cameraArgs;
      drainIntoBuffer(false);
    };

    const detachTouchMenu = requestContextMenu ? attachTouchContextMenuV1(container, {
      holdMs: 500, slopPx: 10, held: () => {
        const pointer = gestureRecognizer.pointers[0];
        if (gestureRecognizer.pointers.length === 1 && pointer) onPointerCancel({ pointerId: pointer.pointerId });
      },
    }) : undefined;
    canvas.addEventListener("pointerdown", onPointerDown);
    canvas.addEventListener("pointerenter", onPointerEnter);
    canvas.addEventListener("pointerleave", onPointerLeave);
    canvas.addEventListener("lostpointercapture", onLostPointerCapture);
    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerCancel);
    container.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      detachTouchMenu?.();
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointerenter", onPointerEnter);
      canvas.removeEventListener("pointerleave", onPointerLeave);
      canvas.removeEventListener("lostpointercapture", onLostPointerCapture);
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointercancel", onPointerCancel);
      container.removeEventListener("wheel", onWheel);
    };
  }, [peerScope, applyPendingSnapshotIfReady, applyPendingSelectionIfReady, beginCameraInteraction, dispatchBufferedEvents, drainAndMaybeFlush, drainIntoBuffer, node.controllerId, node.surfaceId, publishBoardVitals, readContainerSize, requestContextMenu, scheduleRender, scene?.interactive, settleGestureEnd, publishBoardPresenceView, syncUtility]);
  //#endregion Pointer

  //#region Keyboard
  useEffect(() => {
    if (!scene?.interactive) return undefined;
    const onKeyDown = (event: KeyboardEvent): void => {
      const session = sessionRef.current;
      if (!session) return;
      const result = applyBoardKey(canvasRef.current, event, session, hoverActiveRef.current, readUtility() === "brush", suggestionMenuOwnsThisWindow);
      if (result === "pass") return;
      if (result === "cancel") {
        endBoardPeerGesture(peerScope, node.controllerId, node.surfaceId, peerRef.current);
        const flushed = settleGestureEnd(session);
        try {
          session.renderFrame();
        } catch {}
        dispatchBufferedEvents();
        notifyBoardPeersGestureEnded(peerScope, node.controllerId, node.surfaceId, flushed);
        return;
      }
      try {
        session.renderFrame();
      } catch {}
      flushBoardEvents();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [canvasRef, dispatchBufferedEvents, flushBoardEvents, hoverActiveRef, node.controllerId, node.surfaceId, peerRef, peerScope, readUtility, scene?.interactive, sessionRef, settleGestureEnd, suggestionMenuOwnsThisWindow]);
  //#endregion Keyboard
  return { localPresenceActor, presenceWindowId };
}

export type BoardCore4 = BoardCore3 & ReturnType<typeof useBoardPointerAndKeyboard>;
// #endregion Board2dHost

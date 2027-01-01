/** 🎛️ World3dHost marquee and gumball: the marquee preview and its commit hold, the selection preview, the gumball gesture and handlers and the relocate drag. */
import { usePreviewChannel } from "../../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import { editorOwnsEscape } from "../../⌨️editor-input/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { type GumballHandleKind, type GumballPose, type SelectionMarqueePoint } from "@semio-tech/ui-react";
import { type WorldGumballEvent, worldGumballStep } from "../🧮️gumball-math/🟦️.ts";
import { world3dMarqueeMarkerTargetsV1 } from "../🔗️instance-selection/🟦️.ts";
import { marqueeCoversWorldPointV1, mergeIdSet, mergeMarqueeInstanceIds, raycastWorldPlanePoint, resolveClickInstanceId, resolveMarqueeComponentIds, resolveMarqueeInstanceIds, mergeReferencedMarqueeComponents, resolveReferencedMarqueeComponents } from "../🎯️marquee-and-bridges/🟦️.tsx";
import { worldDrawnScene } from "../🎞️rig/🔲️drawn/🟦️.ts";
import { clearWorldCatalogueDropPreview, clearWorldSelectionPreview, setWorldCatalogueDropPreview, setWorldSelectionPreview, world3dRelocateDispatchArgsV1, world3dRelocateDragTargetV1, type World3dRelocateSession } from "../🗂️catalogue-drop/🟦️.tsx";
import type { WorldCore5 } from "../🔀️paint-and-projection/🟦️.ts";
import { worldVisibleComponentsV1 } from "../🫥️occlusion/🧩️components/🟦️.ts";
import { useWorldHandleDrag } from "../🧲️handle-drag/🪝️session/🟦️.ts";
import { createTerrainPicksV1 } from "../../🗺️WorldTerrainLayer/🗺️overlays/🎯️picks/🟦️.ts";
import { world3dMarqueeAnsweredV1 } from "../🖱️interaction-domain-args/🟦️.ts";

// #region World3dHost
/**
 * 🎛️ Wires the marquee preview, the gumball gesture and the relocate drag.
 *
 * 🧯️ Host aborts of a live gesture whose ticks opened the app's tool transaction: window blur and unmount.
 */
export function useWorldMarqueeAndGumball(core: WorldCore5) {
  const previewChannel = usePreviewChannel(core.node.controllerId);
  const { cameraRef, dispatchSettled, gestureRecognizer, gridFactor, gridSnapEnabled, gumballDragChainRef, gumballGestureRef, gumballLiveDispatch, hostRef, instances, instancesGroupRef, instancesRef, marqueeCommitHold, marqueeCoverage, marqueeDragActive, marqueeMergeMode, marqueePath, marqueeStartRef, meshes, meshesRef, method, modellingOptions, node, relocateMode, relocateSessionRef, selection, selectionArgs, selectionMode, setFaceDragSession, setMarqueeCommitHold, setMarqueePath, sharedSelectionPreview, wasMarqueeDragRef, windowInstanceId } = core;
  const [terrainPicks] = useState(createTerrainPicksV1);
  /** 🌪️ A marquee over markers that are interaction targets takes them, not the surfaces behind them. */
  const marqueeMarkerTargets = useCallback((path: readonly SelectionMarqueePoint[]) => {
    const camera = cameraRef.current;
    if (!core.interactionDomainId || !hostRef.current || !camera || (selectionMode !== "mesh" && selectionMode !== "object")) return [];
    return world3dMarqueeMarkerTargetsV1(core.vortices, marqueeCoversWorldPointV1(path, hostRef.current.getBoundingClientRect(), camera, method));
  }, [cameraRef, core.interactionDomainId, core.vortices, hostRef, method, selectionMode]);
  const projectMarqueeSelection = useCallback((path: readonly SelectionMarqueePoint[], mergeMode: typeof marqueeMergeMode, coverage: typeof marqueeCoverage) => {
    if (!hostRef.current || !cameraRef.current) return { mergedComponentIds: null, mergedInstanceIds: null };
    const rect = hostRef.current.getBoundingClientRect();
    const camera = cameraRef.current;
    const { instances: drawnInstances, meshes: drawnMeshes } = worldDrawnScene(instancesGroupRef.current, instances, meshes);
    const section = modellingOptions?.section;
    if (selectionMode === "mesh" || selectionMode === "object") {
      if (marqueeMarkerTargets(path).length) return { mergedComponentIds: null, mergedInstanceIds: null };
      const hits = [...resolveMarqueeInstanceIds(drawnInstances, drawnMeshes, path, rect, camera, method, coverage, section), ...terrainPicks.covered(marqueeCoversWorldPointV1(path, rect, camera, method), coverage)];
      return { mergedComponentIds: null, mergedInstanceIds: mergeMarqueeInstanceIds(mergeMode, drawnInstances, selection.ids ?? [], hits) };
    }
    const referenced = resolveReferencedMarqueeComponents(drawnInstances, drawnMeshes, selectionMode, path, rect, camera, method, coverage, section);
    if (referenced) return { mergedComponentIds: null, mergedInstanceIds: null, mergedComponentTargets: mergeReferencedMarqueeComponents(drawnInstances, drawnMeshes, selectionMode, mergeMode, selection.ids ?? [], referenced).map((component) => component.target) };
    let hits = resolveMarqueeComponentIds(drawnInstances, drawnMeshes, selectionMode, selection.activeObjectId ?? undefined, path, rect, camera, method, coverage, section);
    const active = selection.marqueeVisibleOnly ? drawnInstances.find((instance) => instance.id === selection.activeObjectId || instance.interactionId === selection.activeObjectId) : undefined;
    const activeMesh = active ? drawnMeshes.find((mesh) => mesh.id === (active.meshId ?? active.id))?.data : undefined;
    if (active && activeMesh) hits = worldVisibleComponentsV1(active, activeMesh, selectionMode, hits, camera, rect);
    return { mergedComponentIds: mergeIdSet(mergeMode, selection.componentIds ?? [], hits), mergedInstanceIds: null };
  }, [cameraRef, hostRef, instances, instancesGroupRef, meshes, method, modellingOptions?.section, selection.activeObjectId, selection.componentIds, selection.ids, selection.marqueeVisibleOnly, selectionMode, terrainPicks, marqueeMarkerTargets]);
  const marqueePreview = useMemo(() => marqueeDragActive
    ? projectMarqueeSelection(marqueePath, marqueeMergeMode, marqueeCoverage)
    : { mergedComponentIds: null, mergedInstanceIds: null },
  [marqueeCoverage, marqueeDragActive, marqueeMergeMode, marqueePath, projectMarqueeSelection]);
  const selectionPreviewSourceId = windowInstanceId ?? node.surfaceId;
  const localSelectionPreviewActive = marqueePreview.mergedComponentIds !== null || marqueePreview.mergedInstanceIds !== null || marqueePreview.mergedComponentTargets != null;
  const heldSelectionPreviewActive = marqueeCommitHold !== null && (marqueeCommitHold.mergedComponentIds !== null || marqueeCommitHold.mergedInstanceIds !== null || marqueeCommitHold.mergedComponentTargets != null);
  const marqueeHeldSince = useRef<{ readonly hold: object; readonly ids?: readonly string[]; readonly componentIds?: readonly number[] } | null>(null);
  useEffect(() => {
    if (!marqueeCommitHold) return;
    if (marqueeHeldSince.current?.hold !== marqueeCommitHold) marqueeHeldSince.current = { hold: marqueeCommitHold, ids: selection.ids, componentIds: selection.componentIds };
    const selectionIdSet = new Set(selection.ids ?? []);
    const selectionComponentSet = new Set(selection.componentIds ?? []);
    const instanceMatch =
      marqueeCommitHold.mergedInstanceIds != null &&
      marqueeCommitHold.mergedInstanceIds.length > 0 &&
      marqueeCommitHold.mergedInstanceIds.length === selectionIdSet.size &&
      marqueeCommitHold.mergedInstanceIds.every((id) => selectionIdSet.has(id));
    const componentMatch =
      marqueeCommitHold.mergedComponentIds != null &&
      marqueeCommitHold.mergedComponentIds.length > 0 &&
      marqueeCommitHold.mergedComponentIds.length === selectionComponentSet.size &&
      marqueeCommitHold.mergedComponentIds.every((id) => selectionComponentSet.has(id));
    const targetMatch =
      marqueeCommitHold.mergedComponentTargets != null &&
      marqueeCommitHold.mergedComponentTargets.length === selectionIdSet.size &&
      marqueeCommitHold.mergedComponentTargets.every((id) => selectionIdSet.has(id));
    if (instanceMatch || componentMatch || targetMatch || world3dMarqueeAnsweredV1(marqueeHeldSince.current, selection)) setMarqueeCommitHold(null);
  }, [marqueeCommitHold, selection.componentIds, selection.ids]);
  useLayoutEffect(() => {
    if (localSelectionPreviewActive) {
      setWorldSelectionPreview(previewChannel, { sourceId: selectionPreviewSourceId, ...marqueePreview });
    } else if (heldSelectionPreviewActive && marqueeCommitHold) {
      setWorldSelectionPreview(previewChannel, { sourceId: selectionPreviewSourceId, ...marqueeCommitHold });
    } else {
      clearWorldSelectionPreview(previewChannel, selectionPreviewSourceId);
    }
  }, [heldSelectionPreviewActive, localSelectionPreviewActive, marqueeCommitHold, marqueePreview, previewChannel, selectionPreviewSourceId]);
  const marqueeDragActiveRef = useRef(marqueeDragActive);
  marqueeDragActiveRef.current = marqueeDragActive;
  const marqueeFinalizeOnceRef = useRef(false);
  useEffect(
    () => () => {
      clearWorldSelectionPreview(previewChannel, selectionPreviewSourceId);
    },
    [previewChannel, selectionPreviewSourceId],
  );
  const visibleSelectionPreview = localSelectionPreviewActive
    ? marqueePreview
    : heldSelectionPreviewActive && marqueeCommitHold
      ? marqueeCommitHold
      : (sharedSelectionPreview ?? marqueePreview);

  /** 🛠️ Steps the gumball gesture by one `worldGumballStep` event and enqueues the dispatch it owes on the gesture chain;
   * a stream tick settles back into the gesture, so the newest pose that arrived meanwhile goes out as the next tick. A
   * skipped delta is logged as a PERMANENT record, not a `[TRACE]` trace: a drag whose pose never moved along its handle
   * commits NOTHING — it once synthesized a fixed 0.5 translate along the handle's axis instead, a document edit the user
   * never made (ticket 26/09/02/PUZZLE-3D-END-TO-END wave B31) — so the cause is read off the gesture. */
  const stepGumballGestureRef = useRef<(event: WorldGumballEvent) => Promise<boolean> | undefined>(() => undefined);
  stepGumballGestureRef.current = (event: WorldGumballEvent) => {
    const step = worldGumballStep(gumballGestureRef.current, event);
    gumballGestureRef.current = step.gesture;
    if (step.skipped && (event.kind === "release" || step.skipped === "no-selection-ids")) {
      console.info("gumball pose delta skipped", { reason: step.skipped, event: event.kind, transformMode: step.gesture.transformMode ?? selection.transformMode });
    }
    const sent = step.dispatch;
    if (!sent) return;
    const dispatched = gumballDragChainRef.current.then(async () => {
      const outcome: unknown = await dispatchSettled(sent.action, sent.args);
      return !(outcome && typeof outcome === "object" && "kind" in outcome && outcome.kind === "refused");
    }).catch(() => false);
    gumballDragChainRef.current = dispatched.then(() => {
      if (sent.args.phase === "stream") stepGumballGestureRef.current({ kind: "settled" });
    });
    return dispatched;
  };

  const handleGumballDragStart = useCallback(
    (kind: GumballHandleKind, before: GumballPose) => {
      hostRef.current?.setAttribute("data-gumball-drag-handle", kind);
      stepGumballGestureRef.current({ kind: "start", handle: kind, pose: before, targets: selectionArgs(), live: gumballLiveDispatch, cumulative: Boolean(selection.gumballCumulative), grab: selection.gumballGrab === true, transformMode: selection.transformMode });
    },
    [gumballLiveDispatch, hostRef, selection.gumballCumulative, selection.gumballGrab, selection.transformMode, selectionArgs],
  );

  const handleGumballDragCancel = useCallback((reason: Extract<WorldGumballEvent, { kind: "cancel" }>["reason"]) => {
    hostRef.current?.removeAttribute("data-gumball-drag-handle");
    stepGumballGestureRef.current({ kind: "cancel", reason });
  }, [hostRef]);
  useEffect(() => () => handleGumballDragCancel("captureLost"), [handleGumballDragCancel]);

  const handleGumballDrag = useCallback(
    (kind: GumballHandleKind, pose: GumballPose) => {
      wasMarqueeDragRef.current = true;
      stepGumballGestureRef.current({ kind: "drag", handle: kind, pose });
    },
    [wasMarqueeDragRef],
  );

  const handleGumballDragEnd = useCallback(
    (kind: GumballHandleKind, before: GumballPose, after: GumballPose) => {
      hostRef.current?.removeAttribute("data-gumball-drag-handle");
      return stepGumballGestureRef.current({ kind: "release", handle: kind, before, after, targets: selectionArgs() });
    },
    [hostRef, selectionArgs],
  );

  const handleFaceDragStart = useCallback((args: { objectId: string; faceId: number; normal: readonly [number, number, number]; point: readonly [number, number, number]; faceExtent?: readonly [number, number] }) => {
    setFaceDragSession({ objectId: args.objectId, faceId: args.faceId, normal: args.normal, startPoint: args.point, faceExtent: args.faceExtent });
  }, []);

  const toLocalPoint = useCallback((event: React.PointerEvent<HTMLDivElement>): SelectionMarqueePoint => {
    const rect = hostRef.current?.getBoundingClientRect();
    if (!rect) return { x: event.clientX, y: event.clientY };
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  }, []);

  const relocatePreviewOwner = useRef<symbol | undefined>(undefined);
  const [relocateDragActive, setRelocateDragActive] = useState(false);
  const projectionOrientation = core.worldProjectionSpec.orientation;
  const view = projectionOrientation.type === "cardinal" ? projectionOrientation.view : undefined;
  const planeAxis = view === "left" || view === "right" ? 0 : view === "front" || view === "back" ? 1 : 2;
  /** 🚚️ Starts a relative drag on the grabbed object's plane, or from a base point picked on the ground. */
  const beginRelocateDrag = useCallback(
    (event: React.PointerEvent<HTMLDivElement>): boolean => {
      if (relocateSessionRef.current) return true;
      const host = hostRef.current;
      const camera = cameraRef.current;
      if (!host || !camera) return false;
      const rect = host.getBoundingClientRect();
      const pressed = resolveClickInstanceId(instancesRef.current, meshesRef.current, { x: event.clientX - rect.left, y: event.clientY - rect.top }, rect, camera, modellingOptions?.section);
      const objectId = world3dRelocateDragTargetV1(pressed, selection.ids ?? []);
      const instance = objectId ? instancesRef.current.find((entry) => entry.id === objectId) : undefined;
      if (!objectId || !instance) return false;
      const origin = instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0] as const;
      const from = raycastWorldPlanePoint(event.clientX, event.clientY, rect, camera, planeAxis, pressed || planeAxis !== 2 ? origin[planeAxis] : 0);
      if (!from) return false;
      const owner = Symbol();
      const meshId = instance.meshId ?? instance.id;
      const session: World3dRelocateSession = {
        owner, objectId, origin, from, planeAxis, pointerId: event.pointerId,
        objectKind: instance.objectKind ?? "",
        meshId,
        meshUrl: meshesRef.current.find((mesh) => mesh.id === meshId)?.url,
        rotation: instance.rotation,
        scale: instance.scale,
      };
      relocateSessionRef.current = session;
      relocatePreviewOwner.current = owner;
      setRelocateDragActive(true);
      event.currentTarget.setPointerCapture?.(event.pointerId);
      setWorldCatalogueDropPreview(previewChannel, session);
      return true;
    },
    [previewChannel, planeAxis, selection.ids, modellingOptions?.section],
  );

  const relocateArgsAt = useCallback((session: World3dRelocateSession, event: React.PointerEvent<HTMLDivElement>) => {
    const host = hostRef.current;
    const camera = cameraRef.current;
    if (!host || !camera) return null;
    const to = raycastWorldPlanePoint(event.clientX, event.clientY, host.getBoundingClientRect(), camera, session.planeAxis, session.from[session.planeAxis]);
    return to ? world3dRelocateDispatchArgsV1(session.objectId, session.origin, session.from, to, { gridSnapEnabled, gridFactor, planeAxis: session.planeAxis }) : null;
  }, [gridFactor, gridSnapEnabled]);

  const updateRelocateDrag = useCallback(
    (event: React.PointerEvent<HTMLDivElement>): boolean => {
      const session = relocateSessionRef.current;
      if (!session || session.pointerId !== event.pointerId) return false;
      const args = relocateArgsAt(session, event);
      setWorldCatalogueDropPreview(previewChannel, { ...session, origin: args?.position ?? session.origin });
      return true;
    },
    [previewChannel, relocateArgsAt],
  );

  const clearRelocatePreview = useCallback((owner: symbol) => {
    if (relocatePreviewOwner.current === owner) relocatePreviewOwner.current = undefined;
    clearWorldCatalogueDropPreview(previewChannel, owner);
  }, [previewChannel]);

  const leaveRelocateDrag = useCallback((pointerId?: number) => {
    const session = relocateSessionRef.current;
    if (!session || (pointerId !== undefined && session.pointerId !== pointerId)) return null;
    relocateSessionRef.current = null;
    setRelocateDragActive(false);
    const host = hostRef.current;
    if (host?.hasPointerCapture?.(session.pointerId)) host.releasePointerCapture(session.pointerId);
    return session;
  }, [hostRef, relocateSessionRef]);

  const abortRelocateDrag = useCallback(() => {
    const session = leaveRelocateDrag();
    if (!session) return false;
    clearRelocatePreview(session.owner);
    return true;
  }, [clearRelocatePreview, leaveRelocateDrag]);

  const endRelocateDrag = useCallback(
    (event: React.PointerEvent<HTMLDivElement>): boolean => {
      const session = leaveRelocateDrag(event.pointerId);
      if (!session) return false;
      const args = event.type === "pointerup" ? relocateArgsAt(session, event) : null;
      if (!args) {
        clearRelocatePreview(session.owner);
        return true;
      }
      setWorldCatalogueDropPreview(previewChannel, { ...session, origin: args.position });
      const clear = () => clearRelocatePreview(session.owner);
      void dispatchSettled("worldRelocate", args).then(clear, clear);
      return true;
    },
    [clearRelocatePreview, dispatchSettled, leaveRelocateDrag, previewChannel, relocateArgsAt],
  );

  useEffect(() => {
    if (!relocateMode) return undefined;
    const onKeyDown = (event: KeyboardEvent): void => {
      if (!editorOwnsEscape(hostRef.current, event) || !abortRelocateDrag()) return;
      event.preventDefault();
      event.stopPropagation();
    };
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("blur", abortRelocateDrag);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("blur", abortRelocateDrag);
      abortRelocateDrag();
      const pendingOwner = relocatePreviewOwner.current;
      if (pendingOwner) clearRelocatePreview(pendingOwner);
    };
  }, [abortRelocateDrag, clearRelocatePreview, hostRef, relocateMode]);

  const { beginHandleDrag, endHandleDrag, handleDragActive, updateHandleDrag } = useWorldHandleDrag(core);
  const cancelDirectManipulation = useCallback(() => {
    abortRelocateDrag();
    endHandleDrag(null);
    setFaceDragSession(null);
  }, [abortRelocateDrag, endHandleDrag, setFaceDragSession]);

  /** 🤏️ Abandons whatever single-pointer gesture is in flight and releases its capture, so the
   * orbit rig owns the surface alone for the rest of a two-finger pinch/pan. */
  const yieldToPinch = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      for (const tracked of gestureRecognizer.pointers) {
        if (event.currentTarget.hasPointerCapture?.(tracked.pointerId)) event.currentTarget.releasePointerCapture(tracked.pointerId);
      }
      cancelDirectManipulation();
      setMarqueePath([]);
      marqueeStartRef.current = null;
      marqueeFinalizeOnceRef.current = true;
    },
    [cancelDirectManipulation, gestureRecognizer, marqueeStartRef, setMarqueePath],
  );
  return { marqueeMarkerTargets, beginHandleDrag, beginRelocateDrag, cancelDirectManipulation, endHandleDrag, endRelocateDrag, handleFaceDragStart, handleGumballDrag, handleGumballDragCancel, handleGumballDragEnd, handleGumballDragStart, handleDragActive, marqueeDragActiveRef, marqueeFinalizeOnceRef, projectMarqueeSelection, relocateDragActive, terrainPicks, toLocalPoint, updateHandleDrag, updateRelocateDrag, visibleSelectionPreview, yieldToPinch };
}

export type WorldCore6 = WorldCore5 & ReturnType<typeof useWorldMarqueeAndGumball>;
// #endregion World3dHost

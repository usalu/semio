/** 🔶️ The active utility phase of useWorldPointerAndDrop. */
import * as React from "../../../⚛️react-port/🟦️.ts";
import { useCallback, useEffect, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { createCoalescingActionDispatcher } from "../../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { world3dComponentInteractionTarget, world3dInstanceInteractionTargets, world3dLeftPressOrbits, world3dMarqueeCommitsMerge } from "../../🔗️instance-selection/🟦️.ts";
import { paneSuffixFromSurfaceId, raycastGroundPoint, world3dMarqueePointerCaptureArmed } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { world3dVolumeBrushCommits } from "../../🗂️catalogue-drop/🟦️.tsx";
import { world3dSelectionTargetsActionArgs } from "../../🖱️interaction-domain-args/🟦️.ts";
import type { WorldCore6 } from "../../🎛️marquee-and-gumball/🟦️.ts";

/** 🌫️ Watches one open marquee for the window facts that end it without a trace — the host losing focus (the OS window or focus moving outside it), the pointer capture taken away before the release (`lostpointercapture` with no `pointerup`/`pointercancel` first, as the shell's `hostEvent` classifies them) and Escape — and calls `abort` once. Returns the disposer; the owner runs it when the marquee ends on its own. */
export function watchWorldMarqueeAbort(host: HTMLElement, abort: () => void): () => void {
  let released = false;
  let ended = false;
  const end = (): void => {
    if (ended) return;
    ended = true;
    abort();
  };
  const onRelease = (): void => { released = true; };
  const onFocusOut = (event: FocusEvent): void => { if (!(event.relatedTarget instanceof Node && host.contains(event.relatedTarget))) end(); };
  const onLostCapture = (): void => { if (!released) end(); };
  const onKey = (event: KeyboardEvent): void => { if (event.key === "Escape") end(); };
  window.addEventListener("pointerup", onRelease, true);
  window.addEventListener("pointercancel", onRelease, true);
  window.addEventListener("blur", end);
  window.addEventListener("keydown", onKey, true);
  host.addEventListener("focusout", onFocusOut);
  host.addEventListener("lostpointercapture", onLostCapture);
  return () => {
    window.removeEventListener("pointerup", onRelease, true);
    window.removeEventListener("pointercancel", onRelease, true);
    window.removeEventListener("blur", end);
    window.removeEventListener("keydown", onKey, true);
    host.removeEventListener("focusout", onFocusOut);
    host.removeEventListener("lostpointercapture", onLostCapture);
  };
}

/** 🤫 Swallows the one release (or cancel) that still follows an aborted marquee, so it picks, clears and commits nothing; the next press ends the wait. */
export function swallowWorldMarqueeRelease(): void {
  const events = ["pointerup", "pointercancel", "pointerdown"] as const;
  const swallow = (event: Event): void => {
    for (const type of events) window.removeEventListener(type, swallow, true);
    if (event.type !== "pointerdown") event.stopPropagation();
  };
  for (const type of events) window.addEventListener(type, swallow, true);
}

/** 🔷 Builds activeUtility, beginRelocateDrag, cameraRef, cameraState of useWorldPointerAndDrop. */
export function useActiveUtilityState({ core }: { readonly core: WorldCore6 }) {
  const { activeUtility, beginHandleDrag, beginRelocateDrag, cameraRef, cameraState, catalogueDragDepthRef, catalogueDragEncodedRef, connectDropConsumedRef, contextMenu, dismissContextMenu, dispatch, dispatchSettled, endHandleDrag, endRelocateDrag, faceDragSession, gestureRecognizer, gridFactor, gridSnapEnabled, handleConnectDragCancel, handleInstancePointerDown, handleSuggestionClose, handleVoxelPlace, hostRef, hoveredInstanceInteractionTargetRef, instances, instancesRef, interaction, interactionDomainId, interactionGranularity, marqueeDown, marqueeDragActiveRef, marqueeFinalizeOnceRef, marqueePreviewRef, marqueeStartRef, meshesRef, method, node, paintMode, pendingCelebrateCatalogueDropIdsRef, persistentSelectionMode, publishWorldPresenceView, relocateMode, scene, selection, selectionMode, setFaceDragSession, setMarqueeCommitHold, setMarqueeModifiers, setMarqueePath, setVortexPointerArm, setVoxelHoverOrigin, stepPaintGesture, toLocalPoint, updateHandleDrag, updateRelocateDrag, volumeBrushMode, voxelGroundOriginAt, wasMarqueeDragRef, windowInstanceId, yieldToPinch } = core;
  const sendEngagementPointerMove = useMemo(() => createCoalescingActionDispatcher<readonly [number, number, number]>(
    position => dispatchSettled("worldPointerMove", { pane: paneSuffixFromSurfaceId(node.surfaceId), position }),
    (left, right) => left[0] === right[0] && left[1] === right[1] && left[2] === right[2],
  ), [dispatchSettled, node.surfaceId]);
  useEffect(() => sendEngagementPointerMove.clearPending, [activeUtility, selection.engagementSessionActive, sendEngagementPointerMove]);
  const handlePointerDown = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: event.clientX, y: event.clientY });
      if (verdict.kind === "pinchBegin") yieldToPinch(event);
      if (verdict.kind !== "single") return;
      if (event.button !== 0) return;
      if (beginHandleDrag(event)) return;
      if (relocateMode && beginRelocateDrag(event)) return;
      if (world3dVolumeBrushCommits(volumeBrushMode, event.altKey)) {
        const origin = voxelGroundOriginAt(event.clientX, event.clientY);
        if (origin) {
          setVoxelHoverOrigin(origin);
          handleVoxelPlace(origin);
          return;
        }
      }
      if (selection.engagementSessionActive && hostRef.current && cameraRef.current) {
        const rect = hostRef.current.getBoundingClientRect();
        const point = raycastGroundPoint(event.clientX, event.clientY, rect, cameraRef.current);
        if (point) {
          sendEngagementPointerMove.clearPending();
          dispatch("worldPointerDown", {
            pane: paneSuffixFromSurfaceId(node.surfaceId),
            position: point,
            shiftKey: event.shiftKey,
            ctrlKey: event.ctrlKey,
            metaKey: event.metaKey,
          });
          return;
        }
      }
      if (paintMode) stepPaintGesture({ kind: "press" });
      const start = toLocalPoint(event);
      marqueeStartRef.current = start;
      wasMarqueeDragRef.current = false;
      if (world3dLeftPressOrbits(event, { activeUtility: interaction.activeUtility, paintMode, engagementSessionActive: selection.engagementSessionActive })) return;
      setMarqueeModifiers({ shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey });
      marqueeFinalizeOnceRef.current = false;
      setMarqueePath([start]);
    },
    [interaction.activeUtility, wasMarqueeDragRef, beginHandleDrag, beginRelocateDrag, dispatch, gestureRecognizer, handleVoxelPlace, node.surfaceId, paintMode, relocateMode, selection.engagementSessionActive, sendEngagementPointerMove, stepPaintGesture, toLocalPoint, volumeBrushMode, voxelGroundOriginAt, yieldToPinch],
  );

  const handlePointerMove = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      if (hostRef.current && cameraRef.current) {
        const rect = hostRef.current.getBoundingClientRect();
        const hit = raycastGroundPoint(event.clientX, event.clientY, rect, cameraRef.current);
        const origin = cameraRef.current.position;
        publishWorldPresenceView(
          hit ?? (cameraState.target as [number, number, number]),
          [origin.x, origin.y, origin.z] as [number, number, number],
        );
      } else {
        publishWorldPresenceView(cameraState.target as [number, number, number], cameraState.position as [number, number, number]);
      }
      if (gestureRecognizer.move({ pointerId: event.pointerId, x: event.clientX, y: event.clientY }).kind !== "single") return;
      if (updateHandleDrag(event)) return;
      if (updateRelocateDrag(event)) return;
      if (volumeBrushMode) setVoxelHoverOrigin(voxelGroundOriginAt(event.clientX, event.clientY));
      if (selection.engagementSessionActive && hostRef.current && cameraRef.current) {
        const rect = hostRef.current.getBoundingClientRect();
        const point = raycastGroundPoint(event.clientX, event.clientY, rect, cameraRef.current);
        if (point) sendEngagementPointerMove(point);
        return;
      }
      if (!marqueeDown) return;
      const local = toLocalPoint(event);
      const start = marqueeStartRef.current;
      if (start && world3dMarqueePointerCaptureArmed(Math.hypot(local.x - start.x, local.y - start.y))) {
        if (!event.currentTarget.hasPointerCapture?.(event.pointerId)) {
          event.currentTarget.setPointerCapture?.(event.pointerId);
        }
      }
      setMarqueeModifiers({ shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey });
      setMarqueePath((path) => [...path, local]);
    },
    [gestureRecognizer, cameraState.position, cameraState.target, marqueeDown, publishWorldPresenceView, selection.engagementSessionActive, sendEngagementPointerMove, toLocalPoint, updateHandleDrag, updateRelocateDrag, volumeBrushMode, voxelGroundOriginAt],
  );

  const abortMarquee = useCallback(() => {
    const host = hostRef.current;
    for (const tracked of [...gestureRecognizer.pointers]) {
      if (host?.hasPointerCapture?.(tracked.pointerId)) host.releasePointerCapture(tracked.pointerId);
      gestureRecognizer.up(tracked.pointerId);
    }
    setMarqueePath([]);
    marqueeStartRef.current = null;
    marqueeFinalizeOnceRef.current = true;
    wasMarqueeDragRef.current = true;
    swallowWorldMarqueeRelease();
  }, [gestureRecognizer, hostRef, marqueeFinalizeOnceRef, marqueeStartRef, setMarqueePath, wasMarqueeDragRef]);
  useEffect(() => {
    const host = hostRef.current;
    if (!marqueeDown || !host) return undefined;
    return watchWorldMarqueeAbort(host, abortMarquee);
  }, [abortMarquee, hostRef, marqueeDown]);

  const finalizeMarqueeSelection = useCallback(() => {
    if (!marqueeDragActiveRef.current || marqueeFinalizeOnceRef.current) return;
    const preview = marqueePreviewRef.current;
    const instancesChange = world3dMarqueeCommitsMerge(preview.mergedInstanceIds, selection.ids);
    const componentsChange = world3dMarqueeCommitsMerge(preview.mergedComponentIds, selection.componentIds);
    if (!instancesChange && !componentsChange) return;
    marqueeFinalizeOnceRef.current = true;
    if (instancesChange && preview.mergedInstanceIds) {
      setMarqueeCommitHold({ mergedComponentIds: null, mergedInstanceIds: preview.mergedInstanceIds });
      const domainTargets = world3dInstanceInteractionTargets(instancesRef.current, preview.mergedInstanceIds, interactionGranularity);
      const marqueeSelect = interactionDomainId
        ? dispatch("interactionSelect", world3dSelectionTargetsActionArgs(interactionDomainId, domainTargets, "replace", method === "lasso" ? "lasso" : "rectangle"))
        : dispatch("worldSelect", { ids: preview.mergedInstanceIds, merge: "replace" });
      void Promise.resolve(marqueeSelect).finally(() => {
        window.setTimeout(() => setMarqueeCommitHold((hold) => (hold?.mergedInstanceIds === preview.mergedInstanceIds ? null : hold)), 250);
      });
    } else if (componentsChange && preview.mergedComponentIds) {
      setMarqueeCommitHold({ mergedComponentIds: preview.mergedComponentIds, mergedInstanceIds: null });
      const activeObjectId = selection.activeObjectId;
      void Promise.resolve(
        interactionDomainId && activeObjectId
          ? dispatch(
              "interactionSelect",
              world3dSelectionTargetsActionArgs(
                interactionDomainId,
                preview.mergedComponentIds.flatMap((componentId) => { const target = world3dComponentInteractionTarget(instancesRef.current, meshesRef.current, activeObjectId, selectionMode, componentId); return target ? [target] : []; }),
                "replace",
                method === "lasso" ? "lasso" : "rectangle",
              ),
            )
          : dispatch("setSelection", {
              mode: selectionMode,
              ids: preview.mergedComponentIds,
              objectId: activeObjectId,
              merge: "replace",
            }),
      ).finally(() => {
        window.setTimeout(() => setMarqueeCommitHold((hold) => (hold?.mergedComponentIds === preview.mergedComponentIds ? null : hold)), 250);
      });
    }
    wasMarqueeDragRef.current = true;
    setMarqueePath([]);
  }, [dispatch, interactionDomainId, interactionGranularity, method, selection.activeObjectId, selection.componentIds, selection.ids, selectionMode]);
  return { gestureRecognizer, setMarqueePath, marqueeStartRef, endHandleDrag, endRelocateDrag, faceDragSession, setFaceDragSession, hostRef, cameraRef, dispatch, node, finalizeMarqueeSelection, marqueeDragActiveRef, paintMode, selection, activeUtility, toLocalPoint, instancesRef, meshesRef, handleInstancePointerDown, setVortexPointerArm, connectDropConsumedRef, handleConnectDragCancel, interactionDomainId, interactionGranularity, persistentSelectionMode, selectionMode, marqueeDown, wasMarqueeDragRef, contextMenu, dismissContextMenu, interaction, handleSuggestionClose, hoveredInstanceInteractionTargetRef, catalogueDragEncodedRef, catalogueDragDepthRef, gridSnapEnabled, gridFactor, pendingCelebrateCatalogueDropIdsRef, instances, scene, windowInstanceId, handlePointerDown, handlePointerMove };
}

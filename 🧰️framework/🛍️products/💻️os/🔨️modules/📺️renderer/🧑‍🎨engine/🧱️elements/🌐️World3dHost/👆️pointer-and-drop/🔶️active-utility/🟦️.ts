/** 🔶️ The active utility phase of useWorldPointerAndDrop. */
import { editorOwnsEscape } from "../../../⌨️editor-input/🟦️.ts";
import { Ray, Vector3 } from "three";
import { raycastSurfaces } from "../../📐️working-plane/🧱️surface/🟦️.ts";
import { world3dSectionPlane } from "../../📏️modelling/🟦️.tsx";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { marqueeCoverageFromGesture, type SelectionMarqueePoint } from "@semio-tech/ui-react";
import { createFrameCoalescer } from "../../../📐️Canvas2dHost/👆️pointer-lane/🟦️.ts";
import { createCoalescingActionDispatcher } from "../../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { world3dComponentInteractionTarget, world3dInstanceInteractionTargets, world3dLeftPressOrbits, world3dLeftReleaseIsDrag, world3dMarqueeCommitsMerge } from "../../🔗️instance-selection/🟦️.ts";
import { paneSuffixFromSurfaceId, raycastGroundPoint, resolveWorldMergeMode, world3dEngagementPoint, world3dEngagementRevision, world3dMarqueePointerCaptureArmed, world3dMarqueePathActive, world3dPointerCamera } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { world3dVolumeBrushCommits } from "../../🗂️catalogue-drop/🟦️.tsx";
import { world3dSelectionTargetsActionArgs } from "../../🖱️interaction-domain-args/🟦️.ts";
import type { WorldCore6 } from "../../🎛️marquee-and-gumball/🟦️.ts";
import { touchAddsToSelectionV1 } from "../../../🎛️gesture-bar/🟦️.tsx";
import { registerGestureProbeV1 } from "../../../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { raycastWorkingPlane, world3dPointerRay, world3dEngagedEverywhere, world3dPressEngages, world3dPressHitsModel, type World3dPlanePick } from "../../📐️working-plane/🟦️.ts";
import { createSendLaneV1 } from "../../../🚦️input-order/🟦️.ts";
import { registerGestureLaneV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";

type EngagementPointer = Pick<World3dPlanePick, "unitsPerPixel"> & { readonly position: readonly number[]; readonly rayOrigin?: readonly number[]; readonly rayDirection?: readonly number[]; readonly revision: number; readonly shiftKey: boolean; readonly ctrlKey: boolean; readonly altKey: boolean; readonly metaKey: boolean; readonly camera: ReturnType<typeof world3dPointerCamera> };

/** 🌫️ Watches one open marquee for the window facts that end it without a trace — the host losing focus (the OS window or focus moving outside it), the host's own pointer capture taken away before the release (`lostpointercapture` with no `pointerup`/`pointercancel` first, as the shell's `hostEvent` classifies them) and Escape — and calls `abort` once. Returns the disposer; the owner runs it when the marquee ends on its own. */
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
  const onLostCapture = (event: Event): void => { if (!released && event.target === host) end(); };
  const onKey = (event: KeyboardEvent): void => { if (editorOwnsEscape(host, event)) end(); };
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

/** 🪝️ Captures the pointer while it is still down; a press delivered after its command settled may already be up. */
function capturePointerIfDownV1(element: Element | null | undefined, pointerId: number): void {
  try {
    element?.setPointerCapture?.(pointerId);
  } catch (error) {
    if (!(error instanceof DOMException && error.name === "NotFoundError")) throw error;
  }
}

/** 🔷 Builds activeUtility, beginRelocateDrag, cameraRef, cameraState of useWorldPointerAndDrop. */
export function useActiveUtilityState({ core }: { readonly core: WorldCore6 }) {
  const { activeUtility, beginHandleDrag, beginRelocateDrag, cameraRef, cameraState, catalogueDragDepthRef, catalogueDragEncodedRef, connectDropConsumedRef, contextMenu, dismissContextMenu, dispatch, dispatchSettled, endHandleDrag, endRelocateDrag, engagementPreview, faceDragSession, gestureRecognizer, gridFactor, gridSnapEnabled, handleConnectDragCancel, handleInstancePointerDown, handleSuggestionClose, handleVoxelPlace, hostRef, hoveredInstanceInteractionTargetRef, instances, instancesRef, interaction, interactionDomainId, interactionGranularity, marqueeDown, marqueeDragActiveRef, marqueeFinalizeOnceRef, projectMarqueeSelection, marqueeStartRef, meshesRef, method, modellingOptions, node, paintMode, pendingCelebrateCatalogueDropIdsRef, persistentSelectionMode, publishWorldPresenceView, relocateMode, scene, selection, selectionMode, setFaceDragSession, setMarqueeCommitHold, setMarqueeModifiers, setMarqueePath, setVortexPointerArm, setVoxelHoverOrigin, stepPaintGesture, toLocalPoint, updateHandleDrag, updateRelocateDrag, volumeBrushMode, voxelGroundOriginAt, wasMarqueeDragRef, windowInstanceId, yieldToPinch } = core;
  const marqueeInput = useRef<{ path: SelectionMarqueePoint[]; modifiers: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean } } | null>(null);
  const marqueeFrame = useMemo(() => createFrameCoalescer(() => {
    const input = marqueeInput.current;
    if (!input) return;
    setMarqueePath([...input.path]);
    setMarqueeModifiers(input.modifiers);
  }), [setMarqueeModifiers, setMarqueePath]);
  const clearMarqueeInput = useCallback(() => {
    marqueeFrame.cancel();
    marqueeInput.current = null;
  }, [marqueeFrame]);
  useEffect(() => clearMarqueeInput, [clearMarqueeInput]);

  const engagementPress = useRef<{ readonly x: number; readonly y: number } | null>(null);
  const engagementDragged = useRef(false);
  const engagementOrbit = useRef(false);
  const engagementHeld = useRef<EngagementPointer | null>(null);
  const sendInOrder = useMemo(createSendLaneV1, []);
  const gestureRoot = core.shellScope?.rootRef ?? hostRef;
  useEffect(() => registerGestureLaneV1(gestureRoot, sendInOrder), [gestureRoot, sendInOrder]);
  const pressHeldEngagement = useCallback((): void => {
    const held = engagementHeld.current;
    engagementHeld.current = null;
    if (held) void sendInOrder(() => dispatchSettled("worldPointerDown", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...held }));
  }, [dispatchSettled, node.surfaceId, sendInOrder]);
  const dropEngagementPress = useCallback((): void => {
    engagementHeld.current = null;
    engagementPress.current = null;
  }, []);
  const gestureRunningRef = useRef(false);
  const cycleTargetRef = useRef(false);
  gestureRunningRef.current = selection.engagementGesture === true;
  cycleTargetRef.current = selection.engagementCycle === true;
  useEffect(() => windowInstanceId ? registerGestureProbeV1(windowInstanceId, () => ({ running: gestureRunningRef.current || engagementPress.current !== null, cycle: cycleTargetRef.current })) : undefined, [windowInstanceId]);
  const engagementPointer = useCallback((event: React.PointerEvent<HTMLDivElement>): EngagementPointer | null => {
    if (!hostRef.current || !cameraRef.current) return null;
    const rect = hostRef.current.getBoundingClientRect();
    const plane = raycastWorkingPlane(event.clientX, event.clientY, rect, cameraRef.current, selection.engagementPlane);
    const ray = world3dPointerRay(event.clientX, event.clientY, rect, cameraRef.current);
    const axis = engagementPreview?.some((item) => item.kind === "pointer-axis");
    const surface = !axis && selection.engagementSurface && ray ? raycastSurfaces(new Ray(new Vector3(...ray.rayOrigin), new Vector3(...ray.rayDirection)), instancesRef.current, meshesRef.current, modellingOptions?.section ? world3dSectionPlane(modellingOptions.section) : null) : null;
    const position = axis ? world3dEngagementPoint(event.clientX, event.clientY, rect, cameraRef.current, engagementPreview) : surface ?? plane?.position;
    if (!position) return null;
    return { position, ...ray, unitsPerPixel: plane?.unitsPerPixel ?? 0, revision: world3dEngagementRevision(engagementPreview), shiftKey: event.shiftKey === true || (event.pointerType === "touch" && touchAddsToSelectionV1(windowInstanceId)), ctrlKey: event.ctrlKey === true, altKey: event.altKey === true, metaKey: event.metaKey === true, camera: world3dPointerCamera(cameraRef.current, cameraState.target) };
  }, [cameraRef, cameraState.target, engagementPreview, hostRef, instancesRef, meshesRef, modellingOptions?.section, selection.engagementPlane, selection.engagementSurface, windowInstanceId]);
  const sendEngagementPointerMove = useMemo(() => createCoalescingActionDispatcher<EngagementPointer>(
    pointer => sendInOrder(() => dispatchSettled("worldPointerMove", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...pointer })),
    (left, right) => left.revision === right.revision && left.position.length === right.position.length && left.position.every((value, axis) => value === right.position[axis]) && left.unitsPerPixel === right.unitsPerPixel && left.shiftKey === right.shiftKey && left.ctrlKey === right.ctrlKey && left.altKey === right.altKey && left.metaKey === right.metaKey && JSON.stringify(left.camera) === JSON.stringify(right.camera),
  ), [dispatchSettled, node.surfaceId, sendInOrder]);
  useEffect(() => sendEngagementPointerMove.clearPending, [activeUtility, selection.engagementSessionActive, sendEngagementPointerMove]);
  const releaseEngagement = useCallback((event: React.PointerEvent<HTMLDivElement>): boolean => {
    const orbited = engagementOrbit.current;
    const pressed = engagementPress.current;
    engagementOrbit.current = false;
    engagementPress.current = null;
    if (!pressed) return orbited;
    if (event.type === "pointercancel" && engagementHeld.current) {
      engagementHeld.current = null;
      return true;
    }
    pressHeldEngagement();
    const pointer = event.type === "pointercancel" || !selection.engagementDrag ? null : engagementPointer(event);
    if (pointer) {
      sendEngagementPointerMove.clearPending();
      void sendInOrder(() => dispatchSettled("worldPointerUp", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...pointer }));
    }
    if (world3dEngagedEverywhere(selection)) return true;
    engagementDragged.current = world3dLeftReleaseIsDrag(pressed.x, pressed.y, event.clientX, event.clientY);
    if (engagementDragged.current) wasMarqueeDragRef.current = true;
    return engagementDragged.current;
  }, [dispatchSettled, engagementPointer, node.surfaceId, selection, sendEngagementPointerMove, sendInOrder, wasMarqueeDragRef]);
  const handlePointerDown = useCallback(
    (event: React.PointerEvent<HTMLDivElement>, claim?: () => boolean) => {
      if (event.button !== 0) return;
      const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: event.clientX, y: event.clientY });
      if (verdict.kind === "pinchBegin") {
        clearMarqueeInput();
        dropEngagementPress();
        yieldToPinch(event);
      }
      if (verdict.kind !== "single") return;
      clearMarqueeInput();
      engagementPress.current = null;
      engagementHeld.current = null;
      engagementDragged.current = false;
      engagementOrbit.current = event.altKey === true && world3dEngagedEverywhere(selection);
      if (!event.altKey && claim?.()) {
        wasMarqueeDragRef.current = false;
        return;
      }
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
      if (engagementOrbit.current) return;
      if (selection.engagementSessionActive && hostRef.current && cameraRef.current && world3dPressEngages(event, selection, instancesRef.current, meshesRef.current, hostRef.current.getBoundingClientRect(), cameraRef.current)) {
        const pointer = engagementPointer(event);
        if (pointer) {
          engagementPress.current = { x: event.clientX, y: event.clientY };
          wasMarqueeDragRef.current = false;
          if (selection.engagementDrag) capturePointerIfDownV1(event.currentTarget, event.pointerId);
          sendEngagementPointerMove.clearPending();
          engagementHeld.current = pointer;
          if (event.pointerType !== "touch") pressHeldEngagement();
        }
        return;
      }
      if (world3dEngagedEverywhere(selection)) return;
      if (paintMode) stepPaintGesture({ kind: "press" });
      const start = toLocalPoint(event);
      marqueeStartRef.current = start;
      wasMarqueeDragRef.current = false;
      if (world3dLeftPressOrbits(event, { activeUtility: interaction.activeUtility, paintMode, paintOnModel: paintMode && !!hostRef.current && !!cameraRef.current ? world3dPressHitsModel(event, instancesRef.current, meshesRef.current, hostRef.current.getBoundingClientRect(), cameraRef.current) : undefined, engagementSessionActive: selection.engagementSessionActive })) return;
      const modifiers = { shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey };
      marqueeInput.current = { path: [start], modifiers };
      setMarqueeModifiers(modifiers);
      marqueeFinalizeOnceRef.current = false;
      setMarqueePath([start]);
    },
    [interaction.activeUtility, wasMarqueeDragRef, beginHandleDrag, beginRelocateDrag, clearMarqueeInput, dispatch, gestureRecognizer, handleVoxelPlace, node.surfaceId, paintMode, relocateMode, selection, engagementPointer, sendEngagementPointerMove, stepPaintGesture, toLocalPoint, volumeBrushMode, voxelGroundOriginAt, yieldToPinch],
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
      if (world3dEngagedEverywhere(selection) || engagementPress.current) {
        if (engagementOrbit.current || ((event.buttons ?? 0) & 6) !== 0) return;
        const press = engagementPress.current;
        if (engagementHeld.current && press) {
          if (!world3dLeftReleaseIsDrag(press.x, press.y, event.clientX, event.clientY)) return;
          pressHeldEngagement();
        }
        const pointer = engagementPointer(event);
        if (pointer) sendEngagementPointerMove(pointer);
        return;
      }
      const input = marqueeInput.current;
      if (!input) return;
      const local = toLocalPoint(event);
      const start = marqueeStartRef.current;
      if (start && world3dMarqueePointerCaptureArmed(Math.hypot(local.x - start.x, local.y - start.y))) {
        if (!event.currentTarget.hasPointerCapture?.(event.pointerId)) {
          event.currentTarget.setPointerCapture?.(event.pointerId);
        }
      }
      input.modifiers = { shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey };
      input.path.push(local);
      marqueeFrame.request();
    },
    [gestureRecognizer, cameraState.position, cameraState.target, marqueeFrame, publishWorldPresenceView, selection, engagementPointer, sendEngagementPointerMove, toLocalPoint, updateHandleDrag, updateRelocateDrag, volumeBrushMode, voxelGroundOriginAt],
  );

  const abortMarquee = useCallback(() => {
    clearMarqueeInput();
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
  }, [clearMarqueeInput, gestureRecognizer, hostRef, marqueeFinalizeOnceRef, marqueeStartRef, setMarqueePath, wasMarqueeDragRef]);
  useEffect(() => {
    const host = hostRef.current;
    if (!marqueeDown || !host) return undefined;
    return watchWorldMarqueeAbort(host, abortMarquee);
  }, [abortMarquee, hostRef, marqueeDown]);

  const cancelMarqueeSelection = useCallback(() => {
    if (!marqueeInput.current) return false;
    abortMarquee();
    return true;
  }, [abortMarquee]);

  const finalizeMarqueeSelection = useCallback(() => {
    const input = marqueeInput.current;
    if (!input || marqueeFinalizeOnceRef.current) return;
    clearMarqueeInput();
    marqueeFinalizeOnceRef.current = true;
    setMarqueePath([]);
    const start = input.path[0], end = input.path.at(-1);
    const dragged = start !== undefined && end !== undefined && world3dMarqueePathActive(method, input.path);
    marqueeDragActiveRef.current = dragged;
    if (!dragged) return;
    wasMarqueeDragRef.current = true;
    const mergeMode = resolveWorldMergeMode(selection.selectionMergeMode, input.modifiers, persistentSelectionMode);
    const coverage = marqueeCoverageFromGesture({ method, startX: start.x, endX: end.x, path: input.path });
    const preview = projectMarqueeSelection(input.path, mergeMode, coverage);
    const instancesChange = world3dMarqueeCommitsMerge(preview.mergedInstanceIds, selection.ids);
    const componentsChange = world3dMarqueeCommitsMerge(preview.mergedComponentIds, selection.componentIds);
    const targets = preview.mergedComponentTargets;
    const targetsChange = world3dMarqueeCommitsMerge(targets, selection.ids);
    if (!instancesChange && !componentsChange && !targetsChange) return;
    if (instancesChange && preview.mergedInstanceIds) {
      setMarqueeCommitHold({ mergedComponentIds: null, mergedInstanceIds: preview.mergedInstanceIds });
      const domainTargets = world3dInstanceInteractionTargets(instancesRef.current, preview.mergedInstanceIds, interactionGranularity);
      const marqueeSelect = interactionDomainId
        ? dispatch("interactionSelect", world3dSelectionTargetsActionArgs(interactionDomainId, domainTargets, "replace", method === "lasso" ? "lasso" : "rectangle"))
        : dispatch("worldSelect", { ids: preview.mergedInstanceIds, merge: "replace" });
      void Promise.resolve(marqueeSelect).finally(() => {
        window.setTimeout(() => setMarqueeCommitHold((hold) => (hold?.mergedInstanceIds === preview.mergedInstanceIds ? null : hold)), 250);
      });
    } else if (targetsChange && targets) {
      setMarqueeCommitHold({ mergedComponentIds: null, mergedInstanceIds: null, mergedComponentTargets: targets });
      const commit = interactionDomainId
        ? dispatch("interactionSelect", world3dSelectionTargetsActionArgs(interactionDomainId, targets.map((id) => ({ granularity: selectionMode, id })), "replace", method === "lasso" ? "lasso" : "rectangle"))
        : dispatch("worldSelect", { ids: targets, merge: "replace" });
      void Promise.resolve(commit).finally(() => {
        window.setTimeout(() => setMarqueeCommitHold((hold) => (hold?.mergedComponentTargets === targets ? null : hold)), 250);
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
  }, [clearMarqueeInput, dispatch, interactionDomainId, interactionGranularity, method, persistentSelectionMode, projectMarqueeSelection, selection.activeObjectId, selection.componentIds, selection.ids, selection.selectionMergeMode, selectionMode, setMarqueePath]);
  const holdTouchPress = useCallback((): void => {
    dropEngagementPress();
    abortMarquee();
  }, [abortMarquee, dropEngagementPress]);
  return { holdTouchPress, releaseEngagement, engagementDragged, gestureRecognizer, setMarqueePath, marqueeStartRef, endHandleDrag, endRelocateDrag, faceDragSession, setFaceDragSession, hostRef, cameraRef, dispatch, node, finalizeMarqueeSelection, cancelMarqueeSelection, marqueeDragActiveRef, paintMode, selection, activeUtility, toLocalPoint, instancesRef, meshesRef, handleInstancePointerDown, setVortexPointerArm, connectDropConsumedRef, handleConnectDragCancel, interactionDomainId, interactionGranularity, persistentSelectionMode, selectionMode, marqueeDown, wasMarqueeDragRef, contextMenu, dismissContextMenu, interaction, handleSuggestionClose, hoveredInstanceInteractionTargetRef, catalogueDragEncodedRef, catalogueDragDepthRef, gridSnapEnabled, gridFactor, pendingCelebrateCatalogueDropIdsRef, instances, modellingOptions, scene, windowInstanceId, handlePointerDown, handlePointerMove };
}

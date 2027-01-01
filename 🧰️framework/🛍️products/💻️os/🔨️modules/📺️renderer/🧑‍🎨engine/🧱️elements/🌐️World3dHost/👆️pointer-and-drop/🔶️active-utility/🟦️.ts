/** 🔶️ The active utility phase of useWorldPointerAndDrop. */
import { capturePointerIfDownV1, editorOwnsEscape, surfaceKeepsFocusV1 } from "../../../⌨️editor-input/🟦️.ts";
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
import { WORLD_SURFACE_BRUSH_UTILITY_V1 } from "../../🖌️surface-brush/🟦️.ts";

type EngagementPointer = Pick<World3dPlanePick, "unitsPerPixel"> & { readonly position: readonly number[]; readonly rayOrigin?: readonly number[]; readonly rayDirection?: readonly number[]; readonly revision: number; readonly shiftKey: boolean; readonly ctrlKey: boolean; readonly altKey: boolean; readonly metaKey: boolean; readonly camera: ReturnType<typeof world3dPointerCamera> };
type EngagementSample = Pick<React.PointerEvent<HTMLDivElement>, "clientX" | "clientY" | "pointerType" | "shiftKey" | "ctrlKey" | "altKey" | "metaKey">;

/** 🌫️ Resolves a marquee once for its pointer and document. Paint handles its own release. */
export function watchWorldMarqueeAbort(host: HTMLElement, pointerId: number, abort: (released: boolean) => void, finish?: () => void): () => void {
  let released = false;
  let ended = false;
  const end = (): void => {
    if (ended) return;
    ended = true;
    abort(released);
  };
  const onRelease = (event: PointerEvent): void => {
    if (event.pointerId !== pointerId || ended || released) return;
    released = true;
    if (!finish) return;
    if (event.type === "pointercancel") {
      event.stopPropagation();
      end();
    } else if (event.button === 0) {
      ended = true;
      finish();
    }
  };
  const owner = host.ownerDocument.defaultView;
  const onFocusOut = (event: FocusEvent): void => { if (!surfaceKeepsFocusV1(host, event.relatedTarget)) end(); };
  const onLostCapture = (event: PointerEvent): void => { if (event.pointerId === pointerId && !released && event.target === host) end(); };
  const onKey = (event: KeyboardEvent): void => { if (editorOwnsEscape(host, event)) end(); };
  owner?.addEventListener("pointerup", onRelease, true);
  owner?.addEventListener("pointercancel", onRelease, true);
  owner?.addEventListener("blur", end);
  owner?.addEventListener("keydown", onKey, true);
  host.addEventListener("focusout", onFocusOut);
  host.addEventListener("lostpointercapture", onLostCapture);
  return () => {
    owner?.removeEventListener("pointerup", onRelease, true);
    owner?.removeEventListener("pointercancel", onRelease, true);
    owner?.removeEventListener("blur", end);
    owner?.removeEventListener("keydown", onKey, true);
    host.removeEventListener("focusout", onFocusOut);
    host.removeEventListener("lostpointercapture", onLostCapture);
  };
}

/** 🤫 Swallows the one release (or cancel) that still follows an aborted marquee, so it picks, clears and commits nothing; the next press ends the wait. */
export function swallowWorldMarqueeRelease(owner: Window, pointerId: number): void {
  const events = ["pointerup", "pointercancel", "pointerdown"] as const;
  const swallow = (event: PointerEvent): void => {
    if (event.pointerId !== pointerId) return;
    for (const type of events) owner.removeEventListener(type, swallow, true);
    if (event.type !== "pointerdown") event.stopPropagation();
  };
  for (const type of events) owner.addEventListener(type, swallow, true);
}

/** 🔷 Builds activeUtility, beginRelocateDrag, cameraRef, cameraState of useWorldPointerAndDrop. */
export function useActiveUtilityState({ core }: { readonly core: WorldCore6 }) {
  const { activeUtility, beginHandleDrag, beginRelocateDrag, cancelDirectManipulation, cameraRef, cameraState, catalogueDragDepthRef, catalogueDragEncodedRef, connectDropConsumedRef, contextMenu, dismissContextMenu, dispatch, dispatchSettled, endHandleDrag, endRelocateDrag, engagementPreview, faceDragSession, gestureRecognizer, gridFactor, gridSnapEnabled, handleConnectDragCancel, handleInstancePointerDown, handleSuggestionClose, handleVoxelPlace, hostRef, hoveredInstanceInteractionTargetRef, instances, instancesRef, interaction, interactionDomainId, interactionGranularity, marqueeDown, marqueeDragActiveRef, marqueeFinalizeOnceRef, projectMarqueeSelection, marqueeStartRef, meshesRef, method, modellingOptions, node, paintMode, persistentSelectionMode, publishWorldPresenceView, relocateMode, scene, selection, selectionMode, setFaceDragSession, setMarqueeCommitHold, setMarqueeModifiers, setMarqueePath, setVortexPointerArm, setVoxelHoverOrigin, stepPaintGesture, toLocalPoint, updateHandleDrag, updateRelocateDrag, volumeBrushMode, voxelGroundOriginAt, wasMarqueeDragRef, windowInstanceId, yieldToPinch } = core;
  const marqueeInput = useRef<{ readonly pointerId: number; path: SelectionMarqueePoint[]; modifiers: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean } } | null>(null);
  const orbitReleases = useRef(new Map<number, () => void>());
  const watchOrbitRelease = useCallback((pointerId: number, start: SelectionMarqueePoint | null, onRetired?: () => void) => {
    const host = hostRef.current, owner = host?.ownerDocument.defaultView;
    if (!host || !owner) return;
    orbitReleases.current.get(pointerId)?.();
    const clear = () => {
      owner.removeEventListener("pointermove", onMove, true);
      owner.removeEventListener("pointerup", onRelease, true);
      owner.removeEventListener("pointercancel", onRelease, true);
      owner.removeEventListener("blur", onBlur);
      orbitReleases.current.delete(pointerId);
    };
    const retire = () => {
      gestureRecognizer.up(pointerId);
      if (start !== null && marqueeStartRef.current === start) marqueeStartRef.current = null;
      onRetired?.();
      clear();
    };
    const onMove = (event: PointerEvent) => {
      if (event.pointerId !== pointerId || start === null || marqueeStartRef.current !== start
          || wasMarqueeDragRef.current || event.composedPath().includes(host)) return;
      const rect = host.getBoundingClientRect();
      if (world3dLeftReleaseIsDrag(start.x, start.y, event.clientX - rect.left, event.clientY - rect.top)) {
        wasMarqueeDragRef.current = true;
      }
    };
    const onRelease = (event: PointerEvent) => {
      if (event.pointerId !== pointerId) return;
      if (!event.composedPath().includes(host)) return retire();
      queueMicrotask(() => {
        if (orbitReleases.current.get(pointerId) !== clear) return;
        if (gestureRecognizer.pointers.some((pointer) => pointer.pointerId === pointerId)) retire(); else clear();
      });
    };
    const onBlur = () => retire();
    orbitReleases.current.set(pointerId, clear);
    if (start !== null) owner.addEventListener("pointermove", onMove, true);
    owner.addEventListener("pointerup", onRelease, true);
    owner.addEventListener("pointercancel", onRelease, true);
    owner.addEventListener("blur", onBlur);
  }, [gestureRecognizer, hostRef, marqueeStartRef, wasMarqueeDragRef]);
  useEffect(() => () => { for (const clear of orbitReleases.current.values()) clear(); }, []);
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

  const engagementPress = useRef<{ readonly pointerId: number; readonly x: number; readonly y: number } | null>(null);
  const engagementDragged = useRef(false);
  const engagementOrbit = useRef(false);
  const engagementHeld = useRef<EngagementPointer | null>(null);
  const engagementSent = useRef(false);
  const sendInOrder = useMemo(createSendLaneV1, []);
  const gestureRoot = core.gestureOwner;
  useEffect(() => registerGestureLaneV1(gestureRoot, sendInOrder), [gestureRoot, sendInOrder]);
  const pressHeldEngagement = useCallback((): void => {
    const held = engagementHeld.current;
    engagementHeld.current = null;
    if (held) {
      engagementSent.current = true;
      void sendInOrder(() => dispatchSettled("worldPointerDown", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...held }));
    }
  }, [dispatchSettled, node.surfaceId, sendInOrder]);
  const gestureRunningRef = useRef(false);
  const cycleTargetRef = useRef(false);
  gestureRunningRef.current = selection.engagementGesture === true;
  cycleTargetRef.current = selection.engagementCycle === true;
  useEffect(() => windowInstanceId ? registerGestureProbeV1(windowInstanceId, () => ({ running: gestureRunningRef.current || engagementPress.current !== null, cycle: cycleTargetRef.current }), gestureRoot) : undefined, [gestureRoot, windowInstanceId]);
  const engagementPointer = useCallback((event: EngagementSample): EngagementPointer | null => {
    if (!hostRef.current || !cameraRef.current) return null;
    const rect = hostRef.current.getBoundingClientRect();
    const plane = raycastWorkingPlane(event.clientX, event.clientY, rect, cameraRef.current, selection.engagementPlane);
    const ray = world3dPointerRay(event.clientX, event.clientY, rect, cameraRef.current);
    const axis = engagementPreview?.some((item) => item.kind === "pointer-axis");
    const surface = !axis && selection.engagementSurface && ray ? raycastSurfaces(new Ray(new Vector3(...ray.rayOrigin), new Vector3(...ray.rayDirection)), instancesRef.current, meshesRef.current, modellingOptions?.section ? world3dSectionPlane(modellingOptions.section) : null) : null;
    const position = axis ? world3dEngagementPoint(event.clientX, event.clientY, rect, cameraRef.current, engagementPreview) : surface ?? plane?.position;
    if (!position) return null;
    return { position, ...ray, unitsPerPixel: plane?.unitsPerPixel ?? 0, revision: world3dEngagementRevision(engagementPreview), shiftKey: event.shiftKey === true || (event.pointerType === "touch" && touchAddsToSelectionV1(windowInstanceId, gestureRoot)), ctrlKey: event.ctrlKey === true, altKey: event.altKey === true, metaKey: event.metaKey === true, camera: world3dPointerCamera(cameraRef.current, cameraState.target) };
  }, [cameraRef, cameraState.target, engagementPreview, hostRef, instancesRef, meshesRef, modellingOptions?.section, selection.engagementPlane, selection.engagementSurface, windowInstanceId, gestureRoot]);
  const sendEngagementPointerMove = useMemo(() => createCoalescingActionDispatcher<EngagementPointer>(
    pointer => sendInOrder(() => dispatchSettled("worldPointerMove", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...pointer })),
    (left, right) => left.revision === right.revision && left.position.length === right.position.length && left.position.every((value, axis) => value === right.position[axis]) && left.unitsPerPixel === right.unitsPerPixel && left.shiftKey === right.shiftKey && left.ctrlKey === right.ctrlKey && left.altKey === right.altKey && left.metaKey === right.metaKey && JSON.stringify(left.camera) === JSON.stringify(right.camera),
  ), [dispatchSettled, node.surfaceId, sendInOrder]);
  const previewSample = useRef<EngagementSample | null>(null);
  const previewHandler = useRef({ engagementPointer, sendEngagementPointerMove });
  previewHandler.current = { engagementPointer, sendEngagementPointerMove };
  const previewFrame = useMemo(() => createFrameCoalescer(() => {
    const sample = previewSample.current;
    previewSample.current = null;
    if (!sample) return;
    const pointer = previewHandler.current.engagementPointer(sample);
    if (pointer) previewHandler.current.sendEngagementPointerMove(pointer);
  }), []);
  const cancelPreview = useCallback(() => { previewSample.current = null; previewFrame.cancel(); }, [previewFrame]);
  useEffect(() => cancelPreview, [activeUtility, selection.engagementSessionActive, selection.engagementOnSelection, selection.engagementSurface, selection.engagementPlane, engagementPreview, modellingOptions?.section, cancelPreview]);
  useEffect(() => sendEngagementPointerMove.clearPending, [activeUtility, selection.engagementSessionActive, sendEngagementPointerMove]);
  const touchPlacementPreview = selection.engagementTouchPreview === true && !selection.engagementDrag;
  const dropEngagementPress = useCallback((): void => {
    cancelPreview();
    const preview = touchPlacementPreview && engagementHeld.current !== null;
    engagementHeld.current = null;
    engagementPress.current = null;
    sendEngagementPointerMove.clearPending();
    if (preview) void sendInOrder(() => dispatchSettled("engagementAbort", { pane: paneSuffixFromSurfaceId(node.surfaceId) }));
    const sent = engagementSent.current;
    engagementSent.current = false;
    if (sent && selection.engagementCancel === true) void sendInOrder(() => dispatchSettled("worldPointerCancel", { pane: paneSuffixFromSurfaceId(node.surfaceId) }));
  }, [cancelPreview, dispatchSettled, node.surfaceId, selection.engagementCancel, touchPlacementPreview, sendEngagementPointerMove, sendInOrder]);
  const releaseEngagement = useCallback((event: React.PointerEvent<HTMLDivElement>): boolean => {
    const orbited = engagementOrbit.current;
    const pressed = engagementPress.current;
    if (pressed && pressed.pointerId !== event.pointerId) return true;
    cancelPreview();
    engagementOrbit.current = false;
    if (!pressed) return orbited;
    if (event.type === "pointercancel") {
      dropEngagementPress();
      return true;
    }
    engagementPress.current = null;
    if (event.pointerType === "touch" && touchPlacementPreview && engagementHeld.current) {
      engagementHeld.current = null;
      sendEngagementPointerMove.clearPending();
      const rect = hostRef.current?.getBoundingClientRect();
      const inside = rect && event.clientX >= rect.left && event.clientX <= rect.right && event.clientY >= rect.top && event.clientY <= rect.bottom;
      const pointer = inside ? engagementPointer(event) : null;
      if (pointer && pointer.position.length === 3 && pointer.position.every(Number.isFinite)) void sendInOrder(() => dispatchSettled("worldPointerDown", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...pointer }));
      else void sendInOrder(() => dispatchSettled("engagementAbort", { pane: paneSuffixFromSurfaceId(node.surfaceId) }));
      return true;
    }
    pressHeldEngagement();
    engagementSent.current = false;
    const pointer = !selection.engagementDrag ? null : engagementPointer(event);
    if (pointer) {
      sendEngagementPointerMove.clearPending();
      void sendInOrder(() => dispatchSettled("worldPointerUp", { pane: paneSuffixFromSurfaceId(node.surfaceId), ...pointer }));
    }
    if (world3dEngagedEverywhere(selection)) return true;
    engagementDragged.current = world3dLeftReleaseIsDrag(pressed.x, pressed.y, event.clientX, event.clientY);
    if (engagementDragged.current) wasMarqueeDragRef.current = true;
    return engagementDragged.current;
  }, [cancelPreview, dispatchSettled, dropEngagementPress, engagementPointer, hostRef, node.surfaceId, pressHeldEngagement, selection, touchPlacementPreview, sendEngagementPointerMove, sendInOrder, wasMarqueeDragRef]);
  const handlePointerDown = useCallback(
    (event: React.PointerEvent<HTMLDivElement>, claim?: () => boolean) => {
      cancelPreview();
      if (event.button !== 0) return;
      orbitReleases.current.get(event.pointerId)?.();
      const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: event.clientX, y: event.clientY });
      if (verdict.kind === "pinchBegin") {
        wasMarqueeDragRef.current = true;
        clearMarqueeInput();
        dropEngagementPress();
        yieldToPinch(event);
      }
      if (verdict.kind !== "single") return;
      wasMarqueeDragRef.current = false;
      clearMarqueeInput();
      engagementPress.current = null;
      engagementHeld.current = null;
      engagementDragged.current = false;
      engagementOrbit.current = event.altKey === true && world3dEngagedEverywhere(selection);
      if (!event.altKey && claim?.()) return;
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
      if (engagementOrbit.current) {
        if (event.pointerType === "mouse") watchOrbitRelease(event.pointerId, null, () => { engagementOrbit.current = false; });
        return;
      }
      if (selection.engagementSessionActive && hostRef.current && cameraRef.current && world3dPressEngages(event, selection, instancesRef.current, meshesRef.current, hostRef.current.getBoundingClientRect(), cameraRef.current)) {
        const pointer = engagementPointer(event);
        if (pointer) {
          engagementPress.current = { pointerId: event.pointerId, x: event.clientX, y: event.clientY };
          if (selection.engagementDrag || (event.pointerType === "touch" && touchPlacementPreview)) capturePointerIfDownV1(event.currentTarget, event.pointerId);
          sendEngagementPointerMove.clearPending();
          engagementHeld.current = pointer;
          if (event.pointerType === "touch" && touchPlacementPreview) sendEngagementPointerMove(pointer);
          else if (event.pointerType !== "touch") pressHeldEngagement();
        }
        return;
      }
      if (world3dEngagedEverywhere(selection)) return;
      if (paintMode) stepPaintGesture({ kind: "press" });
      const start = toLocalPoint(event);
      marqueeStartRef.current = start;
      if (world3dLeftPressOrbits(event, { activeUtility: interaction.activeUtility, paintMode, paintOnModel: paintMode && !!hostRef.current && !!cameraRef.current ? world3dPressHitsModel(event, instancesRef.current, meshesRef.current, hostRef.current.getBoundingClientRect(), cameraRef.current) : undefined, engagementSessionActive: selection.engagementSessionActive })) {
        if (event.pointerType === "mouse") watchOrbitRelease(event.pointerId, start);
        return;
      }
      if (interaction.activeUtility === WORLD_SURFACE_BRUSH_UTILITY_V1) return;
      const modifiers = { shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey };
      marqueeInput.current = { pointerId: event.pointerId, path: [start], modifiers };
      setMarqueeModifiers(modifiers);
      marqueeFinalizeOnceRef.current = false;
      setMarqueePath([start]);
    },
    [interaction.activeUtility, wasMarqueeDragRef, beginHandleDrag, beginRelocateDrag, cancelPreview, clearMarqueeInput, dispatch, dropEngagementPress, gestureRecognizer, handleVoxelPlace, node.surfaceId, paintMode, pressHeldEngagement, relocateMode, selection, engagementPointer, touchPlacementPreview, sendEngagementPointerMove, stepPaintGesture, toLocalPoint, volumeBrushMode, voxelGroundOriginAt, yieldToPinch, watchOrbitRelease],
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
      if (gestureRecognizer.move({ pointerId: event.pointerId, x: event.clientX, y: event.clientY }).kind !== "single") { cancelPreview(); return; }
      if (updateHandleDrag(event)) { cancelPreview(); return; }
      if (updateRelocateDrag(event)) { cancelPreview(); return; }
      if (volumeBrushMode) setVoxelHoverOrigin(voxelGroundOriginAt(event.clientX, event.clientY));
      if (world3dEngagedEverywhere(selection) || engagementPress.current) {
        if (engagementOrbit.current || ((event.buttons ?? 0) & 6) !== 0) { cancelPreview(); return; }
        const press = engagementPress.current;
        if (engagementHeld.current && press) {
          if (!world3dLeftReleaseIsDrag(press.x, press.y, event.clientX, event.clientY)) return;
          if (!(event.pointerType === "touch" && touchPlacementPreview)) pressHeldEngagement();
        }
        if (!press && !(event.buttons ?? 0) && selection.engagementSurface && !engagementPreview?.some(item => item.kind === "pointer-axis")) {
          previewSample.current = { clientX: event.clientX, clientY: event.clientY, pointerType: "mouse", shiftKey: event.shiftKey === true || (event.pointerType === "touch" && touchAddsToSelectionV1(windowInstanceId, gestureRoot)), ctrlKey: event.ctrlKey, altKey: event.altKey, metaKey: event.metaKey };
          previewFrame.request();
          return;
        }
        const pointer = engagementPointer(event);
        if (pointer) sendEngagementPointerMove(pointer);
        return;
      }
      const input = marqueeInput.current;
      const start = marqueeStartRef.current;
      if (!input && (!start || wasMarqueeDragRef.current)) return;
      const local = toLocalPoint(event);
      if (start && !wasMarqueeDragRef.current && world3dLeftReleaseIsDrag(start.x, start.y, local.x, local.y)) {
        wasMarqueeDragRef.current = true;
      }
      if (!input) return;
      if (start && world3dMarqueePointerCaptureArmed(Math.hypot(local.x - start.x, local.y - start.y))) {
        if (!event.currentTarget.hasPointerCapture?.(event.pointerId)) {
          event.currentTarget.setPointerCapture?.(event.pointerId);
        }
      }
      input.modifiers = { shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey };
      input.path.push(local);
      marqueeFrame.request();
    },
    [gestureRecognizer, cameraState.position, cameraState.target, cancelPreview, engagementPreview, gestureRoot, marqueeFrame, previewFrame, publishWorldPresenceView, selection, engagementPointer, touchPlacementPreview, pressHeldEngagement, sendEngagementPointerMove, toLocalPoint, updateHandleDrag, updateRelocateDrag, volumeBrushMode, voxelGroundOriginAt, wasMarqueeDragRef, windowInstanceId],
  );

  const abortMarquee = useCallback((released: boolean) => {
    const input = marqueeInput.current;
    if (!input) return;
    clearMarqueeInput();
    const host = hostRef.current;
    if (host?.hasPointerCapture?.(input.pointerId)) host.releasePointerCapture(input.pointerId);
    gestureRecognizer.up(input.pointerId);
    setMarqueePath([]);
    marqueeStartRef.current = null;
    marqueeFinalizeOnceRef.current = true;
    wasMarqueeDragRef.current = true;
    if (!released && host?.ownerDocument.defaultView) swallowWorldMarqueeRelease(host.ownerDocument.defaultView, input.pointerId);
  }, [clearMarqueeInput, gestureRecognizer, hostRef, marqueeFinalizeOnceRef, marqueeStartRef, setMarqueePath, wasMarqueeDragRef]);
  const cancelMarqueeSelection = useCallback(() => {
    if (!marqueeInput.current) return false;
    abortMarquee(true);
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
    const markers = core.marqueeMarkerTargets(input.path);
    if (markers.length && interactionDomainId) {
      void dispatch("interactionSelect", world3dSelectionTargetsActionArgs(interactionDomainId, markers, mergeMode, method === "lasso" ? "lasso" : "rectangle"));
      return;
    }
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
  }, [clearMarqueeInput, dispatch, interactionDomainId, interactionGranularity, method, persistentSelectionMode, core.marqueeMarkerTargets, projectMarqueeSelection, selection.activeObjectId, selection.componentIds, selection.ids, selection.selectionMergeMode, selectionMode, setMarqueePath]);
  const holdTouchPress = useCallback((): void => {
    wasMarqueeDragRef.current = true;
    dropEngagementPress();
    abortMarquee(true);
    cancelDirectManipulation();
  }, [abortMarquee, cancelDirectManipulation, dropEngagementPress, wasMarqueeDragRef]);
  const handlePointerCaptureLost = useCallback((pointerId: number): boolean => {
    if (gestureRecognizer.latched || !gestureRecognizer.pointers.some(pointer => pointer.pointerId === pointerId)) return false;
    wasMarqueeDragRef.current = true;
    orbitReleases.current.get(pointerId)?.();
    dropEngagementPress();
    engagementOrbit.current = false;
    if (marqueeInput.current?.pointerId === pointerId) abortMarquee(true);
    else gestureRecognizer.up(pointerId);
    marqueeStartRef.current = null;
    cancelDirectManipulation();
    setVortexPointerArm(null);
    connectDropConsumedRef.current = false;
    handleConnectDragCancel();
    return true;
  }, [abortMarquee, cancelDirectManipulation, connectDropConsumedRef, dropEngagementPress, gestureRecognizer,
    handleConnectDragCancel, marqueeStartRef, setVortexPointerArm, wasMarqueeDragRef]);
  const marqueePointerId = marqueeDown ? marqueeInput.current?.pointerId : undefined;
  useEffect(() => {
    const host = hostRef.current;
    if (marqueePointerId === undefined || !host) return undefined;
    const finish = paintMode || world3dEngagedEverywhere(selection) ? undefined : finalizeMarqueeSelection;
    return watchWorldMarqueeAbort(host, marqueePointerId, abortMarquee, finish);
  }, [abortMarquee, finalizeMarqueeSelection, hostRef, marqueePointerId, paintMode, selection]);

  return { cancelPreview, holdTouchPress, releaseEngagement, engagementDragged, gestureRecognizer, setMarqueePath, marqueeStartRef, endHandleDrag, endRelocateDrag, faceDragSession, setFaceDragSession, hostRef, cameraRef, dispatch, node, finalizeMarqueeSelection, cancelMarqueeSelection, marqueeDragActiveRef, paintMode, selection, activeUtility, toLocalPoint, instancesRef, meshesRef, handleInstancePointerDown, setVortexPointerArm, connectDropConsumedRef, handleConnectDragCancel, interactionDomainId, interactionGranularity, persistentSelectionMode, selectionMode, marqueePointerId, wasMarqueeDragRef, contextMenu, dismissContextMenu, interaction, handleSuggestionClose, hoveredInstanceInteractionTargetRef, catalogueDragEncodedRef, catalogueDragDepthRef, gridSnapEnabled, gridFactor, instances, modellingOptions, scene, windowInstanceId, handlePointerCaptureLost, handlePointerDown, handlePointerMove };
}

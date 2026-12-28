/** 👆️ TiledMapHost pointer: the pointer state, the marquee reset, the feature selection emitter and the canvas pointer, context menu and gesture effect. */
import { capturePointerIfDownV1, editorOwnsEscape } from "../../⌨️editor-input/🟦️.ts";
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { marqueeCoverageFromGesture, marqueeModeFromModifiers, screenRectFromPoints, type SelectionMarqueePoint, type SelectionMarqueeMethod } from "@semio-tech/ui-react";
import { GestureRecognizer, applyPinchToCamera, type MergeMode } from "@semio-tech/framework";
import { useWindowSurfaceMenuV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { asPersonChoice } from "../../🗣️Interpreter/🙋️person-choice/🟦️.ts";
import { getTiledMapCameraLimits, parseMapClusterCamera, MAP_MARQUEE_THRESHOLD_PX, mapFeatureHoverActionArgs, mapFeatureSelectionActionArgs, mapLayerIdsFlat, parseMapHoveredFeature, parseMapLayerIds, parseMapLonLat, parseMapScreenHoles, parseMapScreenShape, type MapCamera, type MapLonLat } from "../📐️map-parsing/🟦️.ts";
import { mapMoveArgs, resolveMapMoveTarget, type MapMoveTarget } from "../🚚️feature-move/🟦️.ts";
import type { MapCore2 } from "../🎞️map-render-effects/🟦️.ts";

const TOUCH_PAN_THRESHOLD_PX = 6;

type PanContact = { position: SelectionMarqueePoint };
type MiddlePan = PanContact & { pointerId: number; button: number };
type TouchContact = PanContact & { start: SelectionMarqueePoint; panning: boolean; move: FeatureMove | null };
type FeatureMove = { target: MapMoveTarget; start: SelectionMarqueePoint; from: MapLonLat; outline: readonly (readonly [number, number])[]; holes: readonly (readonly (readonly [number, number])[])[]; active: boolean };

// #region TiledMapHost
/** 👆️ Wires the canvas pointer gestures, marquee selection, hover and context menu. */
export function useMapPointer(core: MapCore2) {
  const { editing, windowInstanceId } = core;
  const startMenu = useWindowSurfaceMenuV1(core.node.controllerId, core.node.surfaceId, !!core.scene && !!core.requestContextMenu, core.setContextMenu);
  const { canvasRef, clientToLocal, dispatch, editingRef, mapTiledContextMenu, mirrorSessionCameraToReact, node, overlayIndex, panningRef, queryFeatureHits, queryHit, queryHitFeature, renderAttempt, rendererRef, rendererUnavailable, requestContextMenu, scene, selectionMethod, setContextMenu, setMarqueeOverlay, setMovePreview, shellContextMenuFallback, shellScope, userAdjustedCameraRef } = core;
  const pointer = useRef({
    leftPointer: null as number | null,
    middlePan: null as MiddlePan | null,
    marqueeTracking: false,
    marqueeActive: false,
    start: { x: 0, y: 0 } as SelectionMarqueePoint,
    points: [] as SelectionMarqueePoint[],
    move: null as FeatureMove | null,
  });
  const hover = useRef({ frame: 0, point: { x: 0, y: 0 } as SelectionMarqueePoint, run: (_point: SelectionMarqueePoint): void => {} });
  const cancelHover = useCallback(() => {
    cancelAnimationFrame(hover.current.frame);
    hover.current.frame = 0;
  }, []);
  useEffect(() => cancelHover, [cancelHover]);
  const marqueeFrame = useRef(0);
  const cancelMarqueeFrame = useCallback(() => {
    cancelAnimationFrame(marqueeFrame.current);
    marqueeFrame.current = 0;
  }, []);
  useEffect(() => cancelMarqueeFrame, [cancelMarqueeFrame]);
  const endMove = useCallback(() => {
    pointer.current.move = null;
    setMovePreview(null);
  }, []);

  const resetMarquee = useCallback(() => {
    cancelMarqueeFrame();
    pointer.current.marqueeTracking = false;
    pointer.current.marqueeActive = false;
    pointer.current.points = [];
    setMarqueeOverlay(null);
  }, []);

  /** 🕹️ `interactionSelect`/`clearSelection` against the framework-owned `"features"` domain's
   * `"feature"` granularity — the generic replacement for the deleted bespoke `setFeatureSelection`
   * action (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM), mirroring
   * `select_feature_action_args`/`layout_select_effect`'s hit/miss split: a miss redispatches
   * `clearSelection` rather than an empty-`targets` `interactionSelect` (`next_selection` treats an
   * empty `targets` as a no-op, not a clear). `crossing` is already baked into `hits` by the caller's
   * coverage-aware hit query, so it carries no separate wire argument. */
  const emitFeatureSelection = useCallback(
    (ids: readonly string[], mode: MergeMode, method: "pick" | SelectionMarqueeMethod) => {
      if (ids.length === 0) {
        dispatch("clearSelection");
        return;
      }
      dispatch("interactionSelect", mapFeatureSelectionActionArgs(ids, mode, method));
    },
    [dispatch],
  );

  const [gestureRecognizer] = useState(() => new GestureRecognizer());
  const touchContact = useRef<TouchContact | null>(null);

  useEffect(() => {
    cancelHover();
    const canvas = canvasRef.current;
    const release = (id: number) => {
      if (canvas?.hasPointerCapture?.(id)) canvas.releasePointerCapture(id);
    };
    if (pointer.current.leftPointer !== null) {
      release(pointer.current.leftPointer);
      pointer.current.leftPointer = null;
      resetMarquee();
      endMove();
    }
    if (touchContact.current && !touchContact.current.panning) {
      for (const { pointerId } of gestureRecognizer.pointers) {
        gestureRecognizer.up(pointerId);
        release(pointerId);
      }
      touchContact.current = null;
      endMove();
    }
    if (!panningRef.current && canvasRef.current) canvasRef.current.style.cursor = "";
  }, [editing.tool, selectionMethod, gestureRecognizer, cancelHover, resetMarquee, endMove, panningRef, canvasRef]);

  useEffect(() => {
    if (rendererUnavailable) {
      for (const contact of gestureRecognizer.pointers) gestureRecognizer.up(contact.pointerId);
      touchContact.current = null;
      pointer.current.leftPointer = null;
      pointer.current.middlePan = null;
      pointer.current.marqueeTracking = false;
      pointer.current.marqueeActive = false;
      cancelHover();
      cancelMarqueeFrame();
      endMove();
      return undefined;
    }
    const canvas = canvasRef.current;
    if (!canvas || !scene) return undefined;
    const lonLatAt = (point: SelectionMarqueePoint): MapLonLat | null => parseMapLonLat(rendererRef.current?.session.lonLatAtScreenJson(point.x, point.y));
    const beginMove = (start: SelectionMarqueePoint, event: PointerEvent): FeatureMove | null => {
      if (event.shiftKey || event.ctrlKey || event.metaKey || event.altKey || (editingRef.current?.tool ?? "select") !== "select") return null;
      const selection = parseMapLayerIds(scene.selectionJson);
      if (mapLayerIdsFlat(selection).length === 0) return null;
      const hit = queryHitFeature(start);
      const target = hit && resolveMapMoveTarget(hit, selection, overlayIndex);
      const from = target && lonLatAt(start);
      if (!target || !from) return null;
      const placed = rendererRef.current?.session.featureScreenJson(target.kind, target.featureId) ?? "null";
      const outline = parseMapScreenShape(placed) ?? [[start.x, start.y] as const];
      return { target, start, from, outline, holes: parseMapScreenHoles(placed), active: false };
    };
    const dragMove = (move: FeatureMove, point: SelectionMarqueePoint): void => {
      const offset = { x: point.x - move.start.x, y: point.y - move.start.y };
      if (!move.active && Math.hypot(offset.x, offset.y) < MAP_MARQUEE_THRESHOLD_PX) return;
      move.active = true;
      setCursor("grabbing");
      setMovePreview({ points: move.outline, holes: move.holes, offset });
    };
    const dropMove = (move: FeatureMove, point: SelectionMarqueePoint): void => {
      const to = lonLatAt(point);
      if (to) asPersonChoice(() => dispatch("moveFeature", mapMoveArgs(move.target, move.from, to)));
    };
    const paintMarquee = (): void => {
      marqueeFrame.current = 0;
      const { start, points } = pointer.current;
      const end = points[points.length - 1];
      const coverage = marqueeCoverageFromGesture({ method: selectionMethod, startX: start.x, endX: end.x, path: points });
      setMarqueeOverlay(selectionMethod === "lasso" ? { coverage, shape: "polygon", points: [...points] } : { coverage, shape: "rect", rect: screenRectFromPoints(points) ?? { x: 0, y: 0, width: 0, height: 0 } });
    };
    const extendMarquee = (point: SelectionMarqueePoint): void => {
      if (selectionMethod === "lasso") pointer.current.points.push(point);
      else pointer.current.points = [pointer.current.start, point];
    };
    const zoomTo = (camera: MapCamera): void => {
      userAdjustedCameraRef.current = true;
      rendererRef.current?.applyCameraToSession(camera);
      mirrorSessionCameraToReact();
      rendererRef.current?.scheduleRefreshTiles();
    };
    const pick = (point: SelectionMarqueePoint, event: PointerEvent, mode: MergeMode): void => {
      if (editingRef.current?.captures) {
        editingRef.current.click(point, event.altKey, event.timeStamp, event.pointerType);
        return;
      }
      const raw = queryHit(point);
      const cluster = parseMapClusterCamera(raw);
      if (cluster) {
        zoomTo(cluster);
        return;
      }
      const hit = parseMapHoveredFeature(raw);
      emitFeatureSelection(hit ? [hit.id] : [], mode, "pick");
    };
    hover.current.run = (point): void => {
      if (editingRef.current?.captures) return setCursor("");
      const raw = queryHit(point);
      const hit = parseMapHoveredFeature(raw);
      setCursor(hit || parseMapClusterCamera(raw) ? "pointer" : "");
      const nextHover = hit ? { kind: hit.kind, id: hit.id } : null;
      const currentHover = parseMapHoveredFeature(scene.hoverJson);
      if ((currentHover?.id ?? null) !== (nextHover?.id ?? null) || (currentHover?.kind ?? null) !== (nextHover?.kind ?? null)) {
        dispatch("interactionHover", mapFeatureHoverActionArgs(nextHover?.id));
      }
    };
    const setCursor = (cursor: "" | "pointer" | "grabbing"): void => {
      canvas.style.cursor = cursor;
    };
    const beginPan = (start: SelectionMarqueePoint): void => {
      setCursor("grabbing");
      panningRef.current = true;
      userAdjustedCameraRef.current = true;
      rendererRef.current?.session.pointerDownScreen(start.x, start.y, 1);
    };
    const endPan = (contact: PanContact): void => {
      setCursor("");
      rendererRef.current?.session.pointerUpScreen(contact.position.x, contact.position.y);
    };
    const movePan = (contact: PanContact, point: SelectionMarqueePoint): void => {
      if (point.x === contact.position.x && point.y === contact.position.y) return;
      contact.position = point;
      const renderer = rendererRef.current;
      if (!renderer) return;
      renderer.session.pointerMoveScreen(point.x, point.y);
      const camera = renderer.readCameraFromSession();
      if (camera) renderer.camera = camera;
      renderer.invalidate();
      renderer.scheduleRefreshTiles();
    };
    const moveTouch = (contact: TouchContact, point: SelectionMarqueePoint): void => {
      if (contact.move) {
        contact.position = point;
        dragMove(contact.move, point);
        return;
      }
      if (!contact.panning) {
        if (Math.hypot(point.x - contact.start.x, point.y - contact.start.y) < TOUCH_PAN_THRESHOLD_PX) return;
        contact.panning = true;
        beginPan(contact.start);
      }
      movePan(contact, point);
    };
    const publishFinishedCamera = (): void => {
      panningRef.current = false;
      mirrorSessionCameraToReact();
      rendererRef.current?.scheduleRefreshTiles();
    };
    const finishMiddlePan = (event: PointerEvent, pan: MiddlePan): void => {
      pointer.current.middlePan = null;
      if (event.type === "pointerup") movePan(pan, clientToLocal(event.clientX, event.clientY));
      endPan(pan);
      if (canvas.hasPointerCapture?.(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
      publishFinishedCamera();
    };
    const finishTouch = (event: PointerEvent): void => {
      if (!gestureRecognizer.pointers.some(({ pointerId }) => pointerId === event.pointerId)) return;
      event.stopPropagation();
      const verdict = gestureRecognizer.up(event.pointerId);
      if (canvas.hasPointerCapture?.(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
      if (verdict.kind === "pinchEnd") {
        publishFinishedCamera();
        return;
      }
      const contact = touchContact.current;
      if (!contact) return;
      touchContact.current = null;
      const point = event.type === "pointerup" ? clientToLocal(event.clientX, event.clientY) : null;
      if (point) moveTouch(contact, point);
      if (contact.move?.active) {
        endMove();
        if (point) dropMove(contact.move, point);
      } else if (contact.panning) {
        endPan(contact);
        publishFinishedCamera();
      } else if (point) {
        pick(point, event, marqueeModeFromModifiers(event, shellScope?.selection(windowInstanceId).get()));
      }
    };
    const onPointerDown = (event: PointerEvent): void => {
      event.stopPropagation();
      cancelHover();
      const point = clientToLocal(event.clientX, event.clientY);
      if (event.pointerType === "touch") {
        if (pointer.current.leftPointer !== null || pointer.current.middlePan) return;
        event.preventDefault();
        const verdict = gestureRecognizer.down({ pointerId: event.pointerId, ...point });
        capturePointerIfDownV1(canvas, event.pointerId);
        if (verdict.kind === "single") {
          touchContact.current = { start: point, position: point, panning: false, move: beginMove(point, event) };
        } else if (verdict.kind === "pinchBegin") {
          const contact = touchContact.current;
          if (contact?.panning) endPan(contact);
          touchContact.current = null;
          endMove();
          panningRef.current = true;
          userAdjustedCameraRef.current = true;
        }
        return;
      }
      if (gestureRecognizer.pointers.length > 0 || pointer.current.leftPointer !== null || pointer.current.middlePan) return;
      if (event.button === 0) {
        pointer.current.leftPointer = event.pointerId;
        pointer.current.move = beginMove(point, event);
        pointer.current.marqueeTracking = pointer.current.move === null && !editingRef.current?.captures;
        pointer.current.marqueeActive = false;
        pointer.current.start = point;
        pointer.current.points = [point];
        capturePointerIfDownV1(canvas, event.pointerId);
        return;
      }
      if (event.button === 1) {
        event.preventDefault();
        pointer.current.middlePan = { pointerId: event.pointerId, button: 1, position: point };
        capturePointerIfDownV1(canvas, event.pointerId);
        beginPan(point);
      }
    };
    const onPointerMove = (event: PointerEvent): void => {
      if (event.pointerType === "touch") {
        if (!gestureRecognizer.pointers.some(({ pointerId }) => pointerId === event.pointerId)) return;
      } else {
        const owner = pointer.current.leftPointer ?? pointer.current.middlePan?.pointerId;
        if (owner === undefined ? event.target !== canvas : event.pointerId !== owner) return;
      }
      const point = clientToLocal(event.clientX, event.clientY);
      if (event.pointerType === "touch") {
        event.stopPropagation();
        const verdict = gestureRecognizer.move({ pointerId: event.pointerId, ...point });
        if (verdict.kind === "pinch") {
          const renderer = rendererRef.current;
          const camera = renderer?.readCameraFromSession();
          if (!renderer || !camera) return;
          const rect = canvas.getBoundingClientRect();
          renderer.applyCameraToSession(applyPinchToCamera(camera, verdict.step, { w: rect.width, h: rect.height }, getTiledMapCameraLimits(renderer.session)));
          renderer.scheduleRefreshTiles();
        } else if (verdict.kind === "single" && touchContact.current) {
          moveTouch(touchContact.current, point);
        }
        return;
      }
      if (gestureRecognizer.pointers.length > 0) return;
      const pan = pointer.current.middlePan;
      if (pan) {
        if (pan.pointerId !== event.pointerId) return;
        event.stopPropagation();
        movePan(pan, point);
        return;
      }
      if (pointer.current.move) {
        event.stopPropagation();
        dragMove(pointer.current.move, point);
        return;
      }
      if (pointer.current.leftPointer !== null && editingRef.current?.captures) {
        const { start } = pointer.current;
        if (Math.hypot(point.x - start.x, point.y - start.y) < MAP_MARQUEE_THRESHOLD_PX) return;
        pointer.current.leftPointer = null;
        pointer.current.middlePan = { pointerId: event.pointerId, button: 0, position: start };
        beginPan(start);
        movePan(pointer.current.middlePan, point);
        return;
      }
      if (!pointer.current.marqueeTracking) {
        hover.current.point = point;
        hover.current.frame ||= requestAnimationFrame(() => {
          hover.current.frame = 0;
          hover.current.run(hover.current.point);
        });
        return;
      }
      event.stopPropagation();
      const distance = Math.hypot(point.x - pointer.current.start.x, point.y - pointer.current.start.y);
      if (!pointer.current.marqueeActive && distance >= MAP_MARQUEE_THRESHOLD_PX) {
        pointer.current.marqueeActive = true;
      }
      if (!pointer.current.marqueeActive) return;
      extendMarquee(point);
      marqueeFrame.current ||= requestAnimationFrame(paintMarquee);
    };
    const onPointerUp = (event: PointerEvent): void => {
      if (event.pointerType === "touch") return finishTouch(event);
      if (gestureRecognizer.pointers.length > 0) return;
      const pan = pointer.current.middlePan;
      if (pan?.button === event.button && pan.pointerId === event.pointerId) {
        event.stopPropagation();
        finishMiddlePan(event, pan);
        return;
      }
      if (event.button !== 0 || pointer.current.leftPointer !== event.pointerId) return;
      event.stopPropagation();
      const point = clientToLocal(event.clientX, event.clientY);
      pointer.current.leftPointer = null;
      if (canvas.hasPointerCapture?.(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
      const distance = Math.hypot(point.x - pointer.current.start.x, point.y - pointer.current.start.y);
      const mode = marqueeModeFromModifiers(event, shellScope?.selection(windowInstanceId).get());
      const method = selectionMethod;
      const move = pointer.current.move;
      if (move?.active) {
        setCursor("");
        endMove();
        dropMove(move, point);
        return;
      }
      pointer.current.move = null;
      if (pointer.current.marqueeActive && distance >= MAP_MARQUEE_THRESHOLD_PX) {
        extendMarquee(point);
        const { points } = pointer.current;
        const coverage = marqueeCoverageFromGesture({
          method,
          startX: pointer.current.start.x,
          endX: point.x,
          path: points,
        });
        emitFeatureSelection(mapLayerIdsFlat(queryFeatureHits(points, coverage === "partial")), mode, method);
      } else if (distance < MAP_MARQUEE_THRESHOLD_PX) {
        pick(point, event, mode);
      }
      resetMarquee();
    };
    const onPointerCancel = (event: PointerEvent): void => {
      if (event.pointerType === "touch") return finishTouch(event);
      if (gestureRecognizer.pointers.length > 0) return;
      const pan = pointer.current.middlePan;
      if (pan && pan.pointerId !== event.pointerId) return;
      if (!pan && pointer.current.leftPointer !== event.pointerId) return;
      pointer.current.leftPointer = null;
      setCursor("");
      resetMarquee();
      endMove();
      if (pan) finishMiddlePan(event, pan);
      else if (canvas.hasPointerCapture?.(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
    };
    const onEscape = (event: KeyboardEvent): void => {
      if (!(pointer.current.move || touchContact.current?.move) || !editorOwnsEscape(canvas, event)) return;
      event.preventDefault();
      event.stopPropagation();
      pointer.current.leftPointer = null;
      if (touchContact.current?.move) touchContact.current = null;
      setCursor("");
      endMove();
    };
    const onContextMenu = (event: globalThis.MouseEvent): void => {
      event.preventDefault();
      event.stopPropagation();
      if (!requestContextMenu || !scene) return;
      touchContact.current = null;
      pointer.current.leftPointer = null;
      endMove();
      resetMarquee();
      void startMenu(canvas, async (openMenu) => {
        const point = clientToLocal(event.clientX, event.clientY);
        const feature = queryHitFeature(point);
        const place = parseMapLonLat(rendererRef.current?.session.lonLatAtScreenJson(point.x, point.y));
        const hits = [...(feature ? [{ domain: feature.kind, id: feature.id }] : []), ...(place ? [{ domain: "coordinate", id: `${place[0]},${place[1]}` }] : [])];
        const selection = parseMapLayerIds(scene.selectionJson);
        const selectionGroups=overlayIndex.layers.flatMap(layer=>{const ids=selection[layer.id];return layer.granularity&&ids&&ids.length>0?[{domain:layer.granularity,ids:[...ids]}]:[];});
        const menu = await openMenu(
          requestContextMenu,
          {
            menu: { id: "tiledMap", args: null },
            surface: { surfaceId: node.surfaceId, kind: "tiledMap", hits, selection: selectionGroups },
            point: { x: event.clientX, y: event.clientY },
          },
          mapTiledContextMenu,
          shellContextMenuFallback,
        );
        if (!menu) return;
        setContextMenu({ position: { x: event.clientX, y: event.clientY }, ...menu });
      });
    };
    canvas.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerCancel);
    canvas.addEventListener("lostpointercapture", onPointerCancel);
    canvas.addEventListener("contextmenu", onContextMenu);
    window.addEventListener("keydown", onEscape, true);
    return () => {
      canvas.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointercancel", onPointerCancel);
      canvas.removeEventListener("lostpointercapture", onPointerCancel);
      canvas.removeEventListener("contextmenu", onContextMenu);
      window.removeEventListener("keydown", onEscape, true);
    };
  }, [startMenu, clientToLocal, dispatch, emitFeatureSelection, gestureRecognizer, mapTiledContextMenu, mirrorSessionCameraToReact, overlayIndex, queryFeatureHits, queryHit, queryHitFeature, renderAttempt, rendererUnavailable, requestContextMenu, resetMarquee, scene, selectionMethod, shellContextMenuFallback, shellScope, windowInstanceId]);
  return { emitFeatureSelection };
}

export type MapCore3 = MapCore2 & ReturnType<typeof useMapPointer>;
// #endregion TiledMapHost

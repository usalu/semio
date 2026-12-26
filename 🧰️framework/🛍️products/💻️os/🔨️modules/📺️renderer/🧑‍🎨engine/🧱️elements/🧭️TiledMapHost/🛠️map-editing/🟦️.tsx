/** 🛠️ TiledMapHost editing layer: draw and measure previews, vertex handles, the snap mark, the centre crosshair, the legend, the scale bar and the pointer readout over the map canvas. */
import { memo, useEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { Surface, useLabel, useUiTranslation } from "@semio-tech/ui-react";
import { formatArea, formatCoordinate, formatLength, pathLengthMetres, ringAreaSquareMetres, scaleBar } from "../📏️map-geodesy/🟦️.ts";
import { canFinishMapDraft, EMPTY_MAP_DRAFT, isMapPathTool, stepMapDraft, type MapDraft, type MapDraftAction } from "../🖊️map-draw/🟦️.ts";
import { mercatorView, roundMapPlace, type MapScreenPoint, type MapView } from "../🔭️map-view/🟦️.ts";
import { createMapSnapIndex, type MapSnapCandidate } from "../🧲️map-snap/🟦️.ts";
import { canSplitMapShape, editableMapShapes, isClosedMapShape, mapSegmentEnds, mapVertexArgs, mapVertexHandles, placeMapVertex, type MapVertexHandle, type MapVertexOperation } from "../🔺️map-vertices/🟦️.ts";
import { parseMapEditing, parseMapLayerIds, parseMapLonLat, type MapLonLat, type MapOverlayShape, type MapTool } from "../📐️map-parsing/🟦️.ts";
import type { MapCore2 } from "../🎞️map-render-effects/🟦️.ts";
import { MapActionBar, type MapAction } from "../🎛️map-actions/🟦️.tsx";
import { isCoarseMapPointer, MAP_CHIP_CONTRAST_CLASS, MAP_LINE_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";

type MapKey = Pick<KeyboardEvent, "key" | "altKey" | "ctrlKey" | "metaKey" | "preventDefault" | "stopPropagation">;

/** 🎛️ What the canvas pointer and key handlers ask of the editing layer. */
export type MapEditingControl = {
  readonly tool: MapTool;
  /** 🖱️ Whether a click or tap places a vertex instead of selecting. */
  readonly captures: boolean;
  readonly click: (point: MapScreenPoint, altKey: boolean, time: number, pointerType?: string) => void;
  readonly key: (event: MapKey) => boolean;
};

type Drag = { pointerId: number; shape: MapOverlayShape; handle: MapVertexHandle; start: MapScreenPoint; moved: boolean; at: MapLonLat | null; snapped: MapSnapCandidate | null };

const DRAG_THRESHOLD_PX = 3;
const COARSE_DRAG_THRESHOLD_PX = 6;
const HANDLE_FOCUS_ATTRIBUTE = "data-map-handle-index";
const NUDGE = new Map<string, readonly [number, number]>([["ArrowLeft", [-1, 0]], ["ArrowRight", [1, 0]], ["ArrowUp", [0, -1]], ["ArrowDown", [0, 1]]]);
const LEGEND_SWATCHES: Readonly<Record<string, string>> = { point: "var(--color-active-base)", line: "var(--color-tertiary)", area: "var(--color-secondary)" };

function hidden(layerVisibilityJson: string): ReadonlySet<string> {
  try {
    return new Set(Object.entries(JSON.parse(layerVisibilityJson) as Record<string, unknown>).filter(([, visible]) => visible === false).map(([id]) => id));
  } catch {
    return new Set();
  }
}

const points = (rows: readonly MapScreenPoint[]): string => rows.map(({ x, y }) => `${x},${y}`).join(" ");

/** 🔘️ One focusable, named vertex or midpoint handle. */
function VertexHandle({ handle, name, at, coarse, onFocus, onPointerDown, onKeyDown, onActivate }: { handle: MapVertexHandle; name: string; at: MapScreenPoint; coarse: boolean; onFocus: () => void; onPointerDown: (event: React.PointerEvent<HTMLButtonElement>) => void; onKeyDown: (event: React.KeyboardEvent<HTMLButtonElement>) => void; onActivate: () => void }) {
  const vertex = handle.kind === "vertex";
  const label = useLabel(vertex ? "ui.map.vertexHandle" : "ui.map.midpointHandle", { index: vertex ? handle.index + 1 : handle.index, name });
  return (
    <button type="button" aria-label={label} data-map-handle={handle.kind} data-map-handle-index={handle.index} onFocus={onFocus} onPointerDown={onPointerDown} onKeyDown={onKeyDown} onClick={(event) => { if (event.detail === 0) onActivate(); }} style={{ left: at.x, top: at.y, touchAction: "none" }} data-map-coarse={coarse ? "" : undefined} className={`absolute flex -translate-x-1/2 -translate-y-1/2 cursor-move items-center justify-center rounded-full focus-visible:outline-2 focus-visible:outline-ring ${vertex ? "z-[11]" : "z-10"} ${coarse ? "size-[44px]" : "size-6 [@media(pointer:coarse)]:size-[44px]"}`}>
      <span aria-hidden="true" className={vertex ? "block size-3 rounded-full border-2 border-[var(--color-active-base)] bg-[var(--canvas)] forced-colors:border-[CanvasText] contrast-more:border-4 [[data-contrast=more]_&]:border-4" : "block size-2 rounded-full border border-[var(--color-active-base)] bg-[var(--canvas)] opacity-80 forced-colors:border-[CanvasText] forced-colors:opacity-100 contrast-more:border-2 contrast-more:opacity-100 [[data-contrast=more]_&]:border-2 [[data-contrast=more]_&]:opacity-100"} />
    </button>
  );
}

/** ↕️ One button moving a legend layer towards the top or the bottom of the map, also by Alt and the arrow keys on either button. */
function LayerMove({ id, name, direction, end, onMove }: { id: string; name: string; direction: "up" | "down"; end: boolean; onMove: (direction: "up" | "down") => void }) {
  const label = useLabel(direction === "up" ? "ui.map.moveLayerUp" : "ui.map.moveLayerDown", { name });
  return (
    <button type="button" aria-label={label} title={label} aria-disabled={end || undefined} data-map-layer={id} data-map-layer-move={direction} onClick={() => onMove(direction)} onKeyDown={(event) => { if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) { event.preventDefault(); event.stopPropagation(); onMove(event.key === "ArrowUp" ? "up" : "down"); } }} className="pointer-events-auto flex size-6 cursor-pointer items-center justify-center rounded focus-visible:outline-2 focus-visible:outline-ring aria-disabled:cursor-default aria-disabled:opacity-40 [@media(pointer:coarse)]:size-[44px]">
      <span aria-hidden="true" className={`block size-1.5 border-t-2 border-l-2 border-current ${direction === "up" ? "translate-y-0.5 rotate-45" : "-translate-y-0.5 rotate-[225deg]"}`} />
    </button>
  );
}

type MapEditingProps = { core: MapCore2; control: { current: MapEditingControl | null } };
const EDITING_INPUTS = ["canvasRef", "clientToLocal", "containerRef", "dispatch", "frameListenersRef", "overlayIndex", "readContainerSize", "renderAttempt", "rendererRef", "scene"] as const;

/** 🪶️ The layer renders anew only when one of its inputs changes, not with every host render. */
const sameEditingInputs = (a: MapEditingProps, b: MapEditingProps): boolean => a.control === b.control && EDITING_INPUTS.every((key) => a.core[key] === b.core[key]);

/** 🛠️ Holds the draft, the vertex drag and the pointer place, and fills `control` for the canvas handlers. */
export const MapEditingLayer = memo(function MapEditingLayer({ core, control }: MapEditingProps) {
  const { canvasRef, clientToLocal, containerRef, dispatch, frameListenersRef, overlayIndex, readContainerSize, rendererRef, scene } = core;
  const { tool, snap } = useMemo(() => parseMapEditing(scene!.mapDescriptorJson), [scene!.mapDescriptorJson]);
  const language = useUiTranslation().i18n.resolvedLanguage!;
  const pathTool = isMapPathTool(tool) ? tool : null;
  const invisible = useMemo(() => hidden(scene!.layerVisibilityJson), [scene!.layerVisibilityJson]);

  const [view, setView] = useState<MapView | null>(null);
  const [pointer, setPointer] = useState<(MapScreenPoint & { alt: boolean }) | null>(null);
  const [keyDriven, setKeyDriven] = useState(false);
  const [drafted, setDrafted] = useState<{ tool: MapTool; draft: MapDraft }>({ tool, draft: EMPTY_MAP_DRAFT });
  const draftRef = useRef(drafted);
  if (draftRef.current.tool !== tool) draftRef.current = { tool, draft: EMPTY_MAP_DRAFT };
  const draft = drafted.tool === tool ? draftRef.current.draft : EMPTY_MAP_DRAFT;
  const [drag, setDrag] = useState<Drag | null>(null);
  const dragRef = useRef<Drag | null>(null);
  const updateDrag = (next: Drag | null): void => {
    dragRef.current = next;
    setDrag(next);
  };
  const [pending, setPending] = useState<{ index: typeof overlayIndex; rows: ReadonlyMap<string, readonly MapLonLat[]> }>({ index: overlayIndex, rows: new Map() });
  const shapes = useMemo(() => overlayIndex.shapes.filter((shape) => !invisible.has(shape.layerId)).map((shape) => {
    const coordinates = pending.index === overlayIndex ? pending.rows.get(`${shape.layerId}/${shape.id}`) : undefined;
    return coordinates ? { ...shape, coordinates } : shape;
  }), [invisible, overlayIndex, pending]);
  const selectionJson = scene!.selectionJson;
  const editable = useMemo(() => (tool === "editVertices" ? editableMapShapes(shapes, parseMapLayerIds(selectionJson)) : []), [selectionJson, shapes, tool]);

  const snapIndex = useMemo(() => {
    let index: ReturnType<typeof createMapSnapIndex<MapOverlayShape>> | null = null;
    return () => (index ??= createMapSnapIndex(shapes));
  }, [shapes]);

  const unproject = (point: MapScreenPoint): MapLonLat | null => parseMapLonLat(rendererRef.current?.session.lonLatAtScreenJson(point.x, point.y));
  const currentView = (): MapView | null => {
    const { w, h } = readContainerSize();
    return rendererRef.current ? mercatorView(unproject, w, h) : null;
  };
  const place = (on: MapView, point: MapScreenPoint, altKey: boolean, dragged?: Drag): { at: MapLonLat | null; snapped: MapSnapCandidate | null } => {
    const snapped = snap && !altKey ? snapIndex()(point, on.project, (shape, index) => dragged?.handle.kind === "vertex" && dragged.handle.index === index && dragged.shape.id === shape.id && dragged.shape.layerId === shape.layerId) : null;
    const free = snapped ? null : on.unproject(point);
    return { at: snapped?.at ?? (free && roundMapPlace(free)), snapped };
  };

  const run = (on: MapView, action: MapDraftAction): void => {
    if (!pathTool) return;
    const step = stepMapDraft(pathTool, draftRef.current.draft, action, on.project);
    draftRef.current = { tool, draft: step.draft };
    setDrafted(draftRef.current);
    if (step.commit) dispatch("drawFeature", { collection: step.commit.collection, coordinates: JSON.stringify(step.commit.coordinates), label: "" });
  };
  const click = (point: MapScreenPoint, altKey: boolean, time: number, pointerType?: string): void => {
    const on = currentView();
    const at = on && place(on, point, altKey).at;
    if (on && at) run(on, { type: "click", at, screen: point, time, coarse: isCoarseMapPointer(pointerType) });
  };
  const key = (event: MapKey): boolean => {
    if (!pathTool || event.ctrlKey || event.metaKey) return false;
    const on = currentView();
    if (!on) return false;
    const started = draftRef.current.draft.vertices.length > 0;
    if (event.key === " ") {
      const { at } = place(on, { x: on.width / 2, y: on.height / 2 }, false);
      if (at) run(on, { type: "place", at });
    }
    else if (event.key === "Enter" && started && !draftRef.current.draft.finished) run(on, { type: "finish" });
    else if (event.key === "Backspace" && started) run(on, { type: "back" });
    else if (event.key === "Escape" && started) run(on, { type: "cancel" });
    else return false;
    event.preventDefault();
    event.stopPropagation();
    return true;
  };
  control.current = { tool, captures: pathTool !== null, click, key };
  useEffect(() => () => { control.current = null; }, [control]);

  const commitVertex = (shape: MapOverlayShape, handle: MapVertexHandle, operation: MapVertexOperation, at: MapLonLat): void => {
    const coordinates = operation === "delete" ? shape.coordinates.filter((_, index) => index !== handle.index) : placeMapVertex(shape.coordinates, handle, at);
    const accepted = coordinates.length >= (isClosedMapShape(shape) ? 3 : 2);
    if (operation !== "move") {
      const index = operation === "delete" && handle.index === shape.coordinates.length - 1 ? handle.index - 1 : handle.index;
      setRefocus({ shapeId: shape.id, index });
    }
    if (accepted) {
      setPending((previous) => ({ index: overlayIndex, rows: new Map(previous.index === overlayIndex ? previous.rows : []).set(`${shape.layerId}/${shape.id}`, coordinates) }));
    }
    dispatch("editVertex", mapVertexArgs(shape, operation, handle.index, at));
  };
  const [refocus, setRefocus] = useState<{ shapeId: string; index: number } | null>(null);
  useEffect(() => {
    if (!refocus) return;
    const group = [...(containerRef.current?.querySelectorAll<HTMLElement>("[data-map-handles]") ?? [])].find((element) => element.dataset.mapHandles === refocus.shapeId);
    group?.querySelector<HTMLElement>(`[data-map-handle="vertex"][${HANDLE_FOCUS_ATTRIBUTE}="${refocus.index}"]`)?.focus();
    setRefocus(null);
  }, [containerRef, refocus]);
  const midpoint = (on: MapView, shape: MapOverlayShape, index: number): MapScreenPoint => {
    const [a, b] = mapSegmentEnds(shape, index).map(on.project);
    return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  };
  const insertMidpoint = (shape: MapOverlayShape, handle: MapVertexHandle): void => {
    const on = currentView();
    const at = on && on.unproject(midpoint(on, shape, handle.index));
    if (at) commitVertex(shape, handle, "insert", roundMapPlace(at));
  };

  const dragHandlers = useRef({ move: (_event: PointerEvent): void => {}, end: (_event: PointerEvent): void => {} });
  dragHandlers.current = {
    move: (event) => {
      const current = dragRef.current;
      const on = current && currentView();
      if (!current || !on || event.pointerId !== current.pointerId) return;
      const point = clientToLocal(event.clientX, event.clientY);
      if (!current.moved && Math.hypot(point.x - current.start.x, point.y - current.start.y) < (isCoarseMapPointer(event.pointerType) ? COARSE_DRAG_THRESHOLD_PX : DRAG_THRESHOLD_PX)) return;
      updateDrag({ ...current, moved: true, ...place(on, point, event.altKey, current) });
    },
    end: (event) => {
      if (event.type === "pointerup") dragHandlers.current.move(event);
      const current = dragRef.current;
      if (!current || event.pointerId !== current.pointerId) return;
      updateDrag(null);
      if (event.type !== "pointerup") return;
      if (current.moved) {
        if (current.at) commitVertex(current.shape, current.handle, current.handle.kind === "vertex" ? "move" : "insert", current.at);
      } else if (current.handle.kind === "midpoint") insertMidpoint(current.shape, current.handle);
    },
  };
  useEffect(() => {
    const move = (event: PointerEvent): void => dragHandlers.current.move(event);
    const end = (event: PointerEvent): void => dragHandlers.current.end(event);
    const cancel = (event: KeyboardEvent): void => {
      if (event.key !== "Escape" || !dragRef.current) return;
      event.preventDefault();
      event.stopPropagation();
      updateDrag(null);
    };
    const second = (event: PointerEvent): void => {
      if (event.pointerType === "touch" && dragRef.current && event.pointerId !== dragRef.current.pointerId) updateDrag(null);
    };
    window.addEventListener("pointerdown", second, true);
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
    window.addEventListener("keydown", cancel, true);
    return () => {
      window.removeEventListener("pointerdown", second, true);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      window.removeEventListener("keydown", cancel, true);
    };
  }, []);
  useEffect(() => updateDrag(null), [tool]);

  const [coarse, setCoarse] = useState(false);
  const [active, setActive] = useState<{ layerId: string; shapeId: string; index: number } | null>(null);
  useEffect(() => setActive(null), [tool, selectionJson]);
  useEffect(() => {
    const container = containerRef.current;
    if (!container) return undefined;
    const press = (event: PointerEvent): void => {
      setCoarse(isCoarseMapPointer(event.pointerType));
      if (event.target === canvasRef.current) setActive(null);
    };
    container.addEventListener("pointerdown", press, true);
    return () => container.removeEventListener("pointerdown", press, true);
  }, [canvasRef, containerRef]);

  useEffect(() => {
    let seen = "";
    const update = (): void => {
      const session = rendererRef.current?.session;
      if (!session) return;
      const next = `${session.cameraJson()}|${canvasRef.current?.width}x${canvasRef.current?.height}`;
      if (next === seen) return;
      const { w, h } = readContainerSize();
      const fitted = mercatorView((point) => parseMapLonLat(rendererRef.current?.session.lonLatAtScreenJson(point.x, point.y)), w, h);
      if (fitted) seen = next;
      setView(fitted);
    };
    const listeners = frameListenersRef.current;
    listeners.add(update);
    update();
    return () => { listeners.delete(update); };
  }, [canvasRef, frameListenersRef, readContainerSize, rendererRef]);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return undefined;
    let frame = 0;
    let latest: (MapScreenPoint & { alt: boolean }) | null = null;
    const publish = (): void => {
      frame = 0;
      setPointer(latest);
    };
    const move = (event: PointerEvent): void => {
      if (event.target instanceof Element && event.target.closest("[data-map-actions]")) return leave();
      setKeyDriven(false);
      latest = { ...clientToLocal(event.clientX, event.clientY), alt: event.altKey };
      frame ||= requestAnimationFrame(publish);
    };
    const leave = (): void => {
      latest = null;
      frame ||= requestAnimationFrame(publish);
    };
    container.addEventListener("pointermove", move);
    container.addEventListener("pointerdown", move);
    container.addEventListener("pointerleave", leave);
    return () => {
      cancelAnimationFrame(frame);
      container.removeEventListener("pointermove", move);
      container.removeEventListener("pointerdown", move);
      container.removeEventListener("pointerleave", leave);
    };
  }, [clientToLocal, containerRef]);

  const [keyboardFocus, setKeyboardFocus] = useState(false);
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return undefined;
    const focus = (): void => {
      let visible = true;
      try {
        visible = canvas.matches(":focus-visible");
      } catch {}
      setKeyboardFocus(visible);
    };
    const blur = (): void => setKeyboardFocus(false);
    const drive = (): void => setKeyDriven(true);
    canvas.addEventListener("focus", focus);
    canvas.addEventListener("keydown", focus);
    canvas.addEventListener("keydown", drive);
    canvas.addEventListener("blur", blur);
    return () => {
      canvas.removeEventListener("focus", focus);
      canvas.removeEventListener("keydown", focus);
      canvas.removeEventListener("keydown", drive);
      canvas.removeEventListener("blur", blur);
    };
  }, [canvasRef, core.renderAttempt]);

  const legendLabel = useLabel("ui.map.legend");
  const layerLabels: Record<string, ReturnType<typeof useLabel>> = { positions: useLabel("ui.map.layerPositions"), routes: useLabel("ui.map.layerRoutes"), regions: useLabel("ui.map.layerRegions") };
  const legend = useMemo(() => {
    const present = new Set(shapes.map((shape) => shape.layerId));
    return overlayIndex.layers.filter((layer) => present.has(layer.id)).reverse();
  }, [overlayIndex, shapes]);
  const legendRef = useRef<HTMLUListElement>(null);
  const movedRef = useRef<string | null>(null);
  useEffect(() => {
    if (movedRef.current) legendRef.current?.querySelector<HTMLButtonElement>(movedRef.current)?.focus();
    movedRef.current = null;
  }, [legend]);
  const moveLayer = (layerId: string, direction: "up" | "down") => {
    const at = legend.findIndex((layer) => layer.id === layerId);
    if (at === (direction === "up" ? 0 : legend.length - 1)) return;
    movedRef.current = `[data-map-layer="${layerId}"][data-map-layer-move="${direction}"]`;
    dispatch("moveLayer", { layerId, direction });
  };
  const read = view && keyDriven ? { x: view.width / 2, y: view.height / 2 } : pointer;
  const hovered = read && view ? view.unproject(read) : null;
  const scale = useMemo(() => {
    if (!view) return null;
    const ends = [{ x: view.width / 2 - 50, y: view.height / 2 }, { x: view.width / 2 + 50, y: view.height / 2 }].map(view.unproject);
    return ends[0] && ends[1] ? scaleBar(pathLengthMetres([ends[0], ends[1]]) / 100, 100, language) : null;
  }, [view, language]);

  const aim = view && pathTool && !draft.finished && pointer ? place(view, pointer, pointer.alt) : null;
  const path = aim?.at && draft.vertices.length > 0 ? [...draft.vertices, aim.at] : draft.vertices;
  const measured = (vertices: readonly MapLonLat[]) => ({ length: formatLength(pathLengthMetres(vertices), language), area: vertices.length >= 3 ? formatArea(ringAreaSquareMetres(vertices), language) : null });
  const running = measured(path);
  const settled = measured(draft.vertices);
  const lengthLabel = useLabel("ui.map.measureLength", { value: running.length });
  const areaLabel = useLabel("ui.map.measureArea", { value: running.area ?? "" });
  const settledLengthLabel = useLabel("ui.map.measureLength", { value: settled.length });
  const settledAreaLabel = useLabel("ui.map.measureArea", { value: settled.area ?? "" });
  const draftCountLabel = useLabel("ui.map.draftVertices", { count: draft.vertices.length });
  const scaleLabel = useLabel("ui.map.scaleBar", { value: scale?.text ?? "" });
  const pointerLabel = useLabel("ui.map.pointerPosition");

  const preview = drag?.moved && drag.at ? { closed: isClosedMapShape(drag.shape), coordinates: placeMapVertex(drag.shape.coordinates, drag.handle, drag.at) } : null;
  const snapped = drag ? drag.snapped : aim?.snapped;
  const closed = tool === "drawPolygon" || (tool === "measure" && path.length >= 3);
  const draftScreen = view ? path.map(view.project) : [];
  const Shape = closed && draftScreen.length >= 3 ? "polygon" : "polyline";
  const PreviewShape = preview?.closed ? "polygon" : "polyline";
  const onScreen = ({ x, y }: MapScreenPoint): boolean => !!view && x >= 0 && y >= 0 && x <= view.width && y <= view.height;

  const act = (action: MapDraftAction) => (keyboard: boolean): void => {
    const on = currentView();
    if (!on) return;
    run(on, action);
    if (keyboard) canvasRef.current?.focus({ preventScroll: true });
  };
  const actions: MapAction[] = [];
  if (pathTool && draft.vertices.length > 0) {
    if (!draft.finished) actions.push({ id: "finishDraft", disabled: !canFinishMapDraft(pathTool, draft.vertices), run: act({ type: "finish" }) }, { id: "undoVertex", run: act({ type: "back" }) });
    actions.push({ id: "cancelDraft", run: act({ type: "cancel" }) });
  }
  const chosen = active && editable.find((shape) => shape.layerId === active.layerId && shape.id === active.shapeId);
  if (active && chosen && active.index < chosen.coordinates.length) actions.push({ id: "deleteVertex", disabled: chosen.coordinates.length <= (isClosedMapShape(chosen) ? 3 : 2), run: () => commitVertex(chosen, { kind: "vertex", index: active.index }, "delete", chosen.coordinates[active.index]) });
  if (active && chosen && canSplitMapShape(chosen, active.index)) actions.push({ id: "splitRoute", run: () => { setActive(null); dispatch("splitRoute", { featureId: chosen.id, vertex: active.index + 1 }); } });

  const handleGroups = useMemo(() => (view ? editable.map((shape) => (
    <div key={`${shape.layerId}/${shape.id}`} data-map-handles={shape.id}>
      {mapVertexHandles(shape).map((handle) => {
        const dragged = drag?.moved && drag.at && drag.handle.kind === handle.kind && drag.handle.index === handle.index && drag.shape.id === shape.id ? drag.at : null;
        const at = dragged ? view.project(dragged) : handle.kind === "vertex" ? view.project(shape.coordinates[handle.index]) : midpoint(view, shape, handle.index);
        if (!onScreen(at)) return null;
        return (
          <VertexHandle
            key={`${handle.kind}-${handle.index}`}
            handle={handle}
            name={shape.label?.trim() ? shape.label : shape.id}
            at={at}
            coarse={coarse}
            onFocus={() => setActive(handle.kind === "vertex" ? { layerId: shape.layerId, shapeId: shape.id, index: handle.index } : null)}
            onActivate={() => { if (handle.kind === "midpoint") insertMidpoint(shape, handle); }}
            onPointerDown={(event) => {
              event.stopPropagation();
              if (event.button !== 0) return;
              event.currentTarget.focus();
              updateDrag({ pointerId: event.pointerId, shape, handle, start: clientToLocal(event.clientX, event.clientY), moved: false, at: null, snapped: null });
            }}
            onKeyDown={(event) => {
              const step = NUDGE.get(event.key);
              const on = handle.kind === "vertex" ? currentView() : null;
              if (!on || !(step || event.key === "Delete" || event.key === "Backspace")) return;
              event.preventDefault();
              event.stopPropagation();
              const vertex = shape.coordinates[handle.index];
              if (!step) {
                commitVertex(shape, handle, "delete", vertex);
                return;
              }
              const from = on.project(vertex);
              const size = event.shiftKey ? 10 : 1;
              const to = on.unproject({ x: from.x + step[0] * size, y: from.y + step[1] * size });
              if (to) commitVertex(shape, handle, "move", roundMapPlace(to));
            }}
          />
        );
      })}
    </div>
  )) : null), [coarse, dispatch, drag, editable, overlayIndex, view]);

  return (
    <>
      <svg aria-hidden="true" data-map-editing-preview="" className={`pointer-events-none absolute inset-0 z-10 size-full overflow-hidden ${MAP_LINE_CONTRAST_CLASS}`} fill="none" stroke="var(--color-active-base)" strokeWidth={2}>
        {draftScreen.length > 1 ? <Shape data-map-draft="" points={points(draftScreen)} strokeDasharray="6 4" fill={Shape === "polygon" ? "var(--color-active-base)" : "none"} fillOpacity={0.12} className={Shape === "polygon" ? "forced-colors:fill-[Highlight]" : undefined} /> : null}
        {view ? draft.vertices.map((vertex, index) => { const at = view.project(vertex); return <circle key={index} data-map-draft-vertex="" cx={at.x} cy={at.y} r={4} fill="var(--canvas)" className="forced-colors:fill-[Canvas]" />; }) : null}
        {view && preview ? <PreviewShape data-map-vertex-preview="" points={points(preview.coordinates.map(view.project))} strokeDasharray="6 4" /> : null}
        {view && snapped ? <rect data-map-snap="" x={view.project(snapped.at).x - 7} y={view.project(snapped.at).y - 7} width={14} height={14} stroke="var(--color-secondary)" className="forced-colors:stroke-[CanvasText]" /> : null}
        {view && pathTool && keyboardFocus ? <path data-map-crosshair="" d={`M${view.width / 2 - 10} ${view.height / 2}h20M${view.width / 2} ${view.height / 2 - 10}v20`} /> : null}
      </svg>
      {handleGroups}
      {pathTool && draft.vertices.length > 0 ? <p role="status" aria-live="polite" className="sr-only" data-map-draft-status="">{tool === "measure" ? <>{settledLengthLabel}{settled.area ? <> · {settledAreaLabel}</> : null}</> : draftCountLabel}</p> : null}
      {tool === "measure" && path.length >= 2 ? (
        <Surface overlay level="menu" fill="glass" data-glass-chip="" data-map-measure="" className={`pointer-events-none absolute top-[calc(var(--window-chrome-top-start,0px)+0.25rem)] @max-md:top-[calc(var(--window-chrome-top-end,0px)+3.25rem)] left-1/2 z-10 flex -translate-x-1/2 gap-2 px-2 py-1 text-xs whitespace-nowrap ${MAP_CHIP_CONTRAST_CLASS}`}>
          <span>{lengthLabel}</span>
          {running.area ? <span>{areaLabel}</span> : null}
        </Surface>
      ) : null}
      {legend.length > 0 ? (
        <Surface overlay level="menu" fill="glass" data-glass-chip="" role="group" aria-label={legendLabel} className={`pointer-events-none absolute top-[calc(var(--window-chrome-top-start,0px)+0.25rem)] @max-md:top-[calc(var(--window-chrome-top-end,0px)+3.25rem)] left-1 z-10 px-1.5 py-1 text-xs ${MAP_CHIP_CONTRAST_CLASS}`}>
          <ul ref={legendRef}>
            {legend.map((layer, index) => (
              <li key={layer.id} data-map-legend={layer.id} className="flex items-center gap-1.5">
                <span aria-hidden="true" className={`forced-colors:[forced-color-adjust:none] forced-colors:outline-1 forced-colors:outline-[CanvasText] ${layer.geometry === "point" ? "block size-2 rounded-full" : layer.geometry === "line" ? "block h-0.5 w-3" : "block size-2.5"}`} style={{ background: LEGEND_SWATCHES[layer.geometry] }} />
                <span className="grow">{layerLabels[layer.id] ?? layer.id}</span>
                {overlayIndex.reorderable && legend.length > 1 ? (
                  <span className="flex">
                    <LayerMove id={layer.id} name={String(layerLabels[layer.id] ?? layer.id)} direction="up" end={index === 0} onMove={(direction) => moveLayer(layer.id, direction)} />
                    <LayerMove id={layer.id} name={String(layerLabels[layer.id] ?? layer.id)} direction="down" end={index === legend.length - 1} onMove={(direction) => moveLayer(layer.id, direction)} />
                  </span>
                ) : null}
              </li>
            ))}
          </ul>
        </Surface>
      ) : null}
      <Surface overlay level="menu" fill="glass" data-glass-chip="" className={`pointer-events-none absolute bottom-[calc(var(--window-chrome-bottom-start,0px)+0.25rem)] left-1 z-10 flex flex-col items-start gap-0.5 px-1.5 py-0.5 text-[0.625rem] tabular-nums ${MAP_CHIP_CONTRAST_CLASS}`}>
        {hovered ? <span data-map-pointer-readout="" role="group" aria-label={pointerLabel}>{formatCoordinate(hovered, language)}</span> : null}
        {scale ? (
          <span role="img" aria-label={scaleLabel} data-map-scale-bar="" className="flex flex-col">
            <span>{scale.text}</span>
            <span className="block h-1 border-x border-b border-current" style={{ width: scale.widthPx }} />
          </span>
        ) : null}
      </Surface>
      <MapActionBar actions={actions} coarse={coarse} />
    </>
  );
}, sameEditingInputs);

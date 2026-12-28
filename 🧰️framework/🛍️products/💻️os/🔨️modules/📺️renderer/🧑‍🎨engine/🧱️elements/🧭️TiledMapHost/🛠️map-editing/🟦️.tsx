/** 🛠️ TiledMapHost editing layer: draw and measure previews, vertex handles, the snap mark, the centre crosshair, the legend, the scale bar and the pointer readout over the map canvas. */
import { editorOwnsEscape } from "../../⌨️editor-input/🟦️.ts";
import { asPersonChoice } from "../../🗣️Interpreter/🙋️person-choice/🟦️.ts";
import { createPortal, memo, useEffect, useId, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, useLabel, useUiTranslation } from "@semio-tech/ui-react";
import { formatArea, formatCoordinate, formatLength, pathLengthMetres, ringAreaSquareMetres, scaleBar } from "../📏️map-geodesy/🟦️.ts";
import { canFinishMapDraft, EMPTY_MAP_DRAFT, isMapPathTool, stepMapDraft, type MapDraft, type MapDraftAction } from "../🖊️map-draw/🟦️.ts";
import { mercatorView, roundMapPlace, type MapScreenPoint, type MapView } from "../🔭️map-view/🟦️.ts";
import { createMapSnapIndex, type MapSnapCandidate } from "../🧲️map-snap/🟦️.ts";
import { canSplitMapShape, editableMapShapes, editMapShape, isClosedMapShape, mapRing, mapSegmentEnds, mapVertexArgs, mapVertexHandles, placeMapVertex, type MapVertexHandle, type MapVertexOperation } from "../🔺️map-vertices/🟦️.ts";
import { parseMapEditing, parseMapLayerIds, parseMapLonLat, type MapClassLegend, type MapClassRow, type MapLonLat, type MapOverlayLayerInfo, type MapOverlayShape, type MapTool } from "../📐️map-parsing/🟦️.ts";
import type { MapCore2 } from "../🎞️map-render-effects/🟦️.ts";
import { useMapScreenView } from "../🎥️screen-view/🟦️.ts";
import { MapOverlayColumn, MapActionBar, type MapAction } from "../🎛️map-actions/🟦️.tsx";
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

type Drag = { owner: Element; pointerId: number; shape: MapOverlayShape; handle: MapVertexHandle; start: MapScreenPoint; moved: boolean; at: MapLonLat | null; snapped: MapSnapCandidate | null };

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
  const holeName = useLabel("ui.map.holeName", { name, ring: handle.ring });
  const label = useLabel(vertex ? "ui.map.vertexHandle" : "ui.map.midpointHandle", { index: vertex ? handle.index + 1 : handle.index, name: handle.ring > 0 ? String(holeName) : name });
  return (
    <button type="button" aria-label={label} data-map-handle={handle.kind} data-map-ring={handle.ring} data-map-handle-index={handle.index} onFocus={onFocus} onPointerDown={onPointerDown} onKeyDown={onKeyDown} onClick={(event) => { if (event.detail === 0) onActivate(); }} style={{ left: at.x, top: at.y, touchAction: "none" }} data-map-coarse={coarse ? "" : undefined} className={`absolute flex -translate-x-1/2 -translate-y-1/2 cursor-move items-center justify-center rounded-full focus-visible:outline-2 focus-visible:outline-ring ${vertex ? "z-[11]" : "z-10"} ${coarse ? "size-[44px]" : "size-6 [@media(pointer:coarse)]:size-[44px]"}`}>
      <span aria-hidden="true" className={vertex ? "block size-3 rounded-full border-2 border-[var(--color-active-base)] bg-[var(--canvas)] forced-colors:border-[CanvasText] contrast-more:border-4 [[data-contrast=more]_&]:border-4" : "block size-2 rounded-full border border-[var(--color-active-base)] bg-[var(--canvas)] opacity-80 forced-colors:border-[CanvasText] forced-colors:opacity-100 contrast-more:border-2 contrast-more:opacity-100 [[data-contrast=more]_&]:border-2 [[data-contrast=more]_&]:opacity-100"} />
    </button>
  );
}

/** ↕️ One button moving a legend layer towards the top or the bottom of the map, also by Alt and the arrow keys on either button. */
function LayerMove({ id, name, direction, end, onMove }: { id: string; name: string; direction: "up" | "down"; end: boolean; onMove: (direction: "up" | "down") => void }) {
  const label = useLabel(direction === "up" ? "ui.map.moveLayerUp" : "ui.map.moveLayerDown", { name });
  return (
    <button type="button" aria-label={label} title={label} aria-disabled={end || undefined} data-shared-border-cell="" data-map-layer={id} data-map-layer-move={direction} onClick={() => onMove(direction)} onKeyDown={(event) => { if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) { event.preventDefault(); event.stopPropagation(); onMove(event.key === "ArrowUp" ? "up" : "down"); } }} className="pointer-events-auto flex min-h-6 min-w-6 shrink-0 cursor-pointer items-center justify-center hover:bg-muted aria-disabled:cursor-default aria-disabled:opacity-40 pointer-coarse:min-h-[44px] pointer-coarse:min-w-[44px]">
      <span aria-hidden="true" className={`block size-1.5 border-t-2 border-l-2 border-current ${direction === "up" ? "translate-y-0.5 rotate-45" : "-translate-y-0.5 rotate-[225deg]"}`} />
    </button>
  );
}

type MapEditingProps = { core: MapCore2; control: { current: MapEditingControl | null }; dock: HTMLElement | null };
const EDITING_INPUTS = ["canvasRef", "clientToLocal", "containerRef", "dispatch", "frameListenersRef", "overlayIndex", "readContainerSize", "renderAttempt", "rendererRef", "scene"] as const;

/** 🪶️ The layer renders anew only when one of its inputs changes, not with every host render. */
const sameEditingInputs = (a: MapEditingProps, b: MapEditingProps): boolean => a.control === b.control && a.dock === b.dock && EDITING_INPUTS.every((key) => a.core[key] === b.core[key]);

/** 🛠️ Holds the draft, the vertex drag and the pointer place, and fills `control` for the canvas handlers. */
export const MapEditingLayer = memo(function MapEditingLayer({ core, control, dock }: MapEditingProps) {
  const { canvasRef, clientToLocal, containerRef, dispatch, frameListenersRef, overlayIndex, readContainerSize, rendererRef, scene } = core;
  const { tool, snap } = useMemo(() => parseMapEditing(scene!.mapDescriptorJson), [scene!.mapDescriptorJson]);
  const language = useUiTranslation().i18n.resolvedLanguage!;
  const pathTool = isMapPathTool(tool) ? tool : null;
  const invisible = useMemo(() => hidden(scene!.layerVisibilityJson), [scene!.layerVisibilityJson]);

  const view = useMapScreenView(core);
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
  const [pending, setPending] = useState<{ index: typeof overlayIndex; rows: ReadonlyMap<string, MapOverlayShape> }>({ index: overlayIndex, rows: new Map() });
  const shapes = useMemo(() => overlayIndex.shapes.filter((shape) => !invisible.has(shape.layerId)).map((shape) => (pending.index === overlayIndex ? (pending.rows.get(`${shape.layerId}/${shape.id}`) ?? shape) : shape)), [invisible, overlayIndex, pending]);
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
    const snapped = snap && !altKey ? snapIndex()(point, on.project, (shape, index, ring) => dragged?.handle.kind === "vertex" && dragged.handle.ring === ring && dragged.handle.index === index && dragged.shape.id === shape.id && dragged.shape.layerId === shape.layerId) : null;
    const free = snapped ? null : on.unproject(point);
    return { at: snapped?.at ?? (free && roundMapPlace(free)), snapped };
  };

  const run = (on: MapView, action: MapDraftAction): void => {
    if (!pathTool) return;
    const step = stepMapDraft(pathTool, draftRef.current.draft, action, on.project);
    draftRef.current = { tool, draft: step.draft };
    setDrafted(draftRef.current);
    const { commit } = step;
    if (commit) asPersonChoice(() => dispatch("drawFeature", { collection: commit.collection, coordinates: JSON.stringify(commit.coordinates), label: "" }));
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
    const next = editMapShape(shape, handle, operation, at);
    const count = mapRing(shape, handle.ring).length;
    if (operation !== "move" && !(operation === "delete" && handle.ring > 0 && count <= 3)) {
      const index = operation === "delete" && handle.index === count - 1 ? handle.index - 1 : handle.index;
      setRefocus({ shapeId: shape.id, ring: handle.ring, index });
    }
    if (next) {
      setPending((previous) => ({ index: overlayIndex, rows: new Map(previous.index === overlayIndex ? previous.rows : []).set(`${shape.layerId}/${shape.id}`, next) }));
    }
    asPersonChoice(() => dispatch("editVertex", mapVertexArgs(shape, operation, handle, at)));
  };
  const [refocus, setRefocus] = useState<{ shapeId: string; ring: number; index: number } | null>(null);
  useEffect(() => {
    if (!refocus) return;
    const group = [...(containerRef.current?.querySelectorAll<HTMLElement>("[data-map-handles]") ?? [])].find((element) => element.dataset.mapHandles === refocus.shapeId);
    group?.querySelector<HTMLElement>(`[data-map-handle="vertex"][data-map-ring="${refocus.ring}"][${HANDLE_FOCUS_ATTRIBUTE}="${refocus.index}"]`)?.focus();
    setRefocus(null);
  }, [containerRef, refocus]);
  const midpoint = (on: MapView, shape: MapOverlayShape, { ring, index }: MapVertexHandle): MapScreenPoint => {
    const [a, b] = mapSegmentEnds(shape, ring, index).map(on.project);
    return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  };
  const insertMidpoint = (shape: MapOverlayShape, handle: MapVertexHandle): void => {
    const on = currentView();
    const at = on && on.unproject(midpoint(on, shape, handle));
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
      if (!dragRef.current || !editorOwnsEscape(dragRef.current.owner, event)) return;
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
  const [active, setActive] = useState<{ layerId: string; shapeId: string; ring: number; index: number } | null>(null);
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
    const container = containerRef.current;
    if (!container) return undefined;
    let frame = 0;
    let latest: (MapScreenPoint & { alt: boolean }) | null = null;
    const publish = (): void => {
      frame = 0;
      setPointer(latest);
    };
    const move = (event: PointerEvent): void => {
      if (event.target instanceof Element && event.target.closest("[data-map-actions]")) return;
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

  const legend = useMemo(() => {
    const present = new Set(shapes.map((shape) => shape.layerId));
    return overlayIndex.layers.filter((layer) => present.has(layer.id)).reverse();
  }, [overlayIndex, shapes]);
  const read = view && keyDriven ? { x: view.width / 2, y: view.height / 2 } : pointer;
  const hovered = read && view ? view.unproject(read) : null;
  const scale = useMemo(() => {
    if (!view) return null;
    const pixels = Math.min(100, Math.floor(view.width / 2) - 12);
    if (pixels <= 0) return null;
    const ends = [-1, 1].map(sign => view.unproject({ x: (view.width + sign * pixels) / 2, y: view.height / 2 }));
    return ends[0] && ends[1] ? scaleBar(pathLengthMetres([ends[0], ends[1]]) / pixels, pixels, language) : null;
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

  const preview = drag?.moved && drag.at ? { closed: isClosedMapShape(drag.shape), coordinates: placeMapVertex(mapRing(drag.shape, drag.handle.ring), drag.handle, drag.at) } : null;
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
  if (active && chosen && active.index < mapRing(chosen, active.ring).length) {
    const handle: MapVertexHandle = { kind: "vertex", ring: active.ring, index: active.index };
    actions.push({ id: "deleteVertex", disabled: active.ring === 0 && chosen.coordinates.length <= (isClosedMapShape(chosen) ? 3 : 2), run: () => commitVertex(chosen, handle, "delete", mapRing(chosen, active.ring)[active.index]) });
  }
  if (active && chosen && canSplitMapShape(chosen, active.index)) actions.push({ id: "splitRoute", run: () => { setActive(null); asPersonChoice(() => dispatch("splitRoute", { featureId: chosen.id, vertex: active.index + 1 })); } });

  const handleGroups = useMemo(() => (view ? editable.map((shape) => (
    <div key={`${shape.layerId}/${shape.id}`} data-map-handles={shape.id}>
      {mapVertexHandles(shape).map((handle) => {
        const dragged = drag?.moved && drag.at && drag.handle.kind === handle.kind && drag.handle.ring === handle.ring && drag.handle.index === handle.index && drag.shape.id === shape.id ? drag.at : null;
        const at = dragged ? view.project(dragged) : handle.kind === "vertex" ? view.project(mapRing(shape, handle.ring)[handle.index]) : midpoint(view, shape, handle);
        if (!onScreen(at)) return null;
        return (
          <VertexHandle
            key={`${handle.kind}-${handle.ring}-${handle.index}`}
            handle={handle}
            name={shape.label?.trim() ? shape.label : shape.id}
            at={at}
            coarse={coarse}
            onFocus={() => setActive(handle.kind === "vertex" ? { layerId: shape.layerId, shapeId: shape.id, ring: handle.ring, index: handle.index } : null)}
            onActivate={() => { if (handle.kind === "midpoint") insertMidpoint(shape, handle); }}
            onPointerDown={(event) => {
              event.stopPropagation();
              if (event.button !== 0) return;
              event.currentTarget.focus();
              updateDrag({ owner: event.currentTarget, pointerId: event.pointerId, shape, handle, start: clientToLocal(event.clientX, event.clientY), moved: false, at: null, snapped: null });
            }}
            onKeyDown={(event) => {
              const step = NUDGE.get(event.key);
              const on = handle.kind === "vertex" ? currentView() : null;
              if (!on || !(step || event.key === "Delete" || event.key === "Backspace")) return;
              event.preventDefault();
              event.stopPropagation();
              const vertex = mapRing(shape, handle.ring)[handle.index];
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
      <MapOverlayColumn side="start">
        <MapLayerPanel legend={legend} reorderable={overlayIndex.reorderable === true} onMove={(layerId, direction) => dispatch("moveLayer", { layerId, direction })}
          classes={overlayIndex.classes} language={language}
          length={tool === "measure" && path.length >= 2 ? lengthLabel : null} area={running.area ? areaLabel : null} />
      </MapOverlayColumn>
      {dock ? createPortal(
        <>
          <MapActionBar actions={actions} coarse={coarse} />
          {hovered || scale ? (
            <SharedBorderRow overlay="menu" wrap data-map-readout="" className={`pointer-events-auto max-w-full shrink-0 text-[0.625rem] leading-tight tabular-nums [overflow-wrap:anywhere] ${MAP_CHIP_CONTRAST_CLASS}`}>
              {hovered ? <span data-shared-border-cell="" className="flex max-w-full items-center px-single" data-map-pointer-readout="" role="group" aria-label={pointerLabel}>{formatCoordinate(hovered, language)}</span> : null}
              {scale ? (
                <span data-shared-border-cell="" role="img" aria-label={scaleLabel} data-map-scale-bar="" className="flex max-w-full flex-col px-single py-1">
                  <span>{scale.text}</span>
                  <span className="block h-1 border-x border-b border-current" style={{ width: scale.widthPx }} />
                </span>
              ) : null}
            </SharedBorderRow>
          ) : null}
        </>,
        dock,
      ) : null}
    </>
  );
}, sameEditingInputs);

/** 🗂️ One class: its swatch and the values or the value range it stands for, numbers written the reader's way. */
function MapClass({ row, language }: { row: MapClassRow; language: string }) {
  const write = (value: string | number): string => (typeof value === "number" ? value.toLocaleString(language, { maximumFractionDigits: 6 }) : value);
  const yes = useLabel("ui.map.classYes");
  const no = useLabel("ui.map.classNo");
  const range = useLabel("ui.map.classRange", { min: write(row.min ?? 0), max: write(row.max ?? 0) });
  const listed = row.values?.map((value) => (typeof value === "boolean" ? String(value ? yes : no) : write(value))).join(", ");
  return (
    <li data-map-class={row.color} className="flex min-w-0 max-w-full items-center px-single py-1">
      <span aria-hidden="true" className="block size-2.5 shrink-0 forced-colors:[forced-color-adjust:none] forced-colors:outline-1 forced-colors:outline-[CanvasText]" style={{ background: row.color }} />
      <span className="min-w-0 ps-single">{listed ?? (row.min === row.max ? write(row.min ?? 0) : range)}</span>
    </li>
  );
}

/** 🗺️ One bounded stack for live measurements and the independently foldable layer list. */
function MapLayerPanel({ legend, classes, language, reorderable, onMove, length, area }: {
  readonly legend: readonly MapOverlayLayerInfo[];
  readonly classes: MapClassLegend | undefined;
  readonly language: string;
  readonly reorderable: boolean;
  readonly onMove: (layerId: string, direction: "up" | "down") => void;
  readonly length: ReturnType<typeof useLabel> | null;
  readonly area: ReturnType<typeof useLabel> | null;
}) {
  const legendLabel = useLabel("ui.map.legend");
  const layerLabels: Record<string, ReturnType<typeof useLabel>> = { positions: useLabel("ui.map.layerPositions"), routes: useLabel("ui.map.layerRoutes"), regions: useLabel("ui.map.layerRegions") };
  const legendRef = useRef<HTMLUListElement>(null);
  const classesId = useId();
  const movedRef = useRef<{ id: string; direction: string } | null>(null);
  useEffect(() => {
    const moved = movedRef.current;
    if (!moved) return;
    const buttons = legendRef.current?.querySelectorAll<HTMLButtonElement>("[data-map-layer-move]");
    Array.from(buttons ?? []).find(button => button.dataset.mapLayer === moved.id && button.dataset.mapLayerMove === moved.direction)?.focus();
    movedRef.current = null;
  }, [legend]);
  const moveLayer = (id: string, direction: "up" | "down") => {
    const at = legend.findIndex(layer => layer.id === id);
    if (at < 0 || at === (direction === "up" ? 0 : legend.length - 1)) return;
    movedRef.current = { id, direction };
    onMove(id, direction);
  };
  if (!legend.length && length === null) return null;
  return (
    <SharedBorderRow overlay="menu" orientation="vertical" data-map-overlays="" className={`pointer-events-auto min-h-0 max-h-[40%] max-w-full overflow-y-auto overscroll-contain text-xs [overflow-wrap:anywhere] ${MAP_CHIP_CONTRAST_CLASS}`}>
      {length !== null ? (
        <SharedBorderRow framed={false} wrap data-shared-border-cell="" data-map-measure="" className="shrink-0">
          <span data-shared-border-cell="" className="max-w-full px-single py-1">{length}</span>
          {area !== null ? <span data-shared-border-cell="" className="max-w-full px-single py-1">{area}</span> : null}
        </SharedBorderRow>
      ) : null}
      {legend.length > 0 ? (
        <details open data-shared-border-cell="" className="min-w-0 shrink-0">
          <summary className="cursor-pointer px-single py-1 pointer-coarse:py-3">{legendLabel}</summary>
          <ul ref={legendRef} aria-label={legendLabel} data-shared-border-cells="" data-orientation="vertical" className="m-0 list-none p-0">
            {legend.map((layer, index) => {
              const name = layerLabels[layer.id] ?? layer.id;
              return (
                <SharedBorderRow as="li" wrap framed={false} data-shared-border-cell="" key={layer.id} data-map-legend={layer.id}>
                  <div data-shared-border-cell="" className="flex min-w-0 max-w-full items-center px-single py-1">
                    <span aria-hidden="true" className={`shrink-0 forced-colors:[forced-color-adjust:none] forced-colors:outline-1 forced-colors:outline-[CanvasText] ${layer.geometry === "point" ? "block size-2 rounded-full" : layer.geometry === "line" ? "block h-0.5 w-3" : "block size-2.5"}`} style={{ background: LEGEND_SWATCHES[layer.geometry] }} />
                    <span className="min-w-0 ps-single">{name}</span>
                  </div>
                  {reorderable && legend.length > 1 ? (["up", "down"] as const).map(direction => (
                    <LayerMove key={direction} id={layer.id} name={String(name)} direction={direction} end={index === (direction === "up" ? 0 : legend.length - 1)} onMove={next => moveLayer(layer.id, next)} />
                  )) : null}
                </SharedBorderRow>
              );
            })}
          </ul>
          {classes ? (
            <>
              <p id={classesId} className="m-0 px-single pt-1 font-medium">{classes.attribute}</p>
              <ul aria-labelledby={classesId} data-map-classes={classes.attribute} className="m-0 list-none p-0">
                {classes.rows.map((row) => <MapClass key={row.color} row={row} language={language} />)}
              </ul>
            </>
          ) : null}
        </details>
      ) : null}
    </SharedBorderRow>
  );
}

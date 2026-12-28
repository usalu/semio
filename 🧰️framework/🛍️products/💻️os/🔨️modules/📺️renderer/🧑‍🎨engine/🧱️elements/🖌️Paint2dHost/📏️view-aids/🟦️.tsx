/** 📏️ Rulers, guides and grid over the paint canvas, the React twin of the wgpu host's `🧭️view-aids`: a drag out of a ruler
 * makes a guide, a drag back onto it removes one, and both also work from the keyboard. */
import { startsControlActivation } from "@semio-tech/ui/modules/dom-event-binding";
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject, type WheelEvent } from "../../⚛️react-port/🟦️.ts";
import { useTranslation } from "@semio-tech/ui-react";
import { followGuide, gridStep, linePositions, releaseGuide, rulerMinorCount, rulerStep, RULER_SIZE, type GuideDrag, type GuideEdit } from "../../../../../../../../🔨️modules/🗺️surface/🎨️paint/📏️rulers/🟦️.ts";
import { createSnapper, guideCoordinate, type Guide, type GuideAxis, type SnapBox, type SnapPoint, type SnapScene } from "../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧲️snapping/🟦️.ts";
import { screenToWorldLogical, type ObservedCameraRefV1 } from "../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { pixelLayers } from "../✍️editing/🟦️.ts";
import { hidePreviewed } from "../✍️editing/🔄️transform/🟦️.ts";

export type ViewAids = Readonly<{ rulers: boolean; grid: boolean; gridSpacing: number; guides: boolean; snapping: boolean; autoSelect: boolean }>;

const DEFAULT_VIEW_AIDS: ViewAids = { rulers: false, grid: false, gridSpacing: 32, guides: true, snapping: true, autoSelect: true };

const labels = {
  en: {
    horizontalRuler: "Horizontal ruler. Drag down or press Enter to add a horizontal guide.",
    verticalRuler: "Vertical ruler. Drag right or press Enter to add a vertical guide.",
    horizontal: "Horizontal guide", vertical: "Vertical guide",
    keys: "Arrows move 1 pixel, Shift and arrows 10. Delete removes the guide.",
    added: "Guide added", moved: "Guide moved", removed: "Guide removed", cancelled: "Cancelled",
  },
  de: {
    horizontalRuler: "Horizontales Lineal. Nach unten ziehen oder Eingabe drücken, um eine horizontale Hilfslinie anzulegen.",
    verticalRuler: "Vertikales Lineal. Nach rechts ziehen oder Eingabe drücken, um eine vertikale Hilfslinie anzulegen.",
    horizontal: "Horizontale Hilfslinie", vertical: "Vertikale Hilfslinie",
    keys: "Pfeiltasten verschieben um 1 Pixel, Umschalt und Pfeiltasten um 10. Entf entfernt die Hilfslinie.",
    added: "Hilfslinie angelegt", moved: "Hilfslinie verschoben", removed: "Hilfslinie entfernt", cancelled: "Abgebrochen",
  },
} as const;

type Page = Readonly<{ canvas: SnapBox | null; guides: readonly Guide[] }>;

function readPage(documentJson: string): Page {
  try {
    const document = JSON.parse(documentJson) as { canvas?: SnapBox; guides?: Guide[] };
    return { canvas: document.canvas ?? null, guides: document.guides ?? [] };
  } catch {
    return { canvas: null, guides: [] };
  }
}

function layerBoxes(documentJson: string, assetExtentsJson: string, excluded: readonly string[]): SnapBox[] {
  try {
    return pixelLayers(hidePreviewed(documentJson, excluded), assetExtentsJson).filter(layer => layer.visible).map(layer => {
      const [a, b, c, d, x, y] = layer.matrix as readonly [number, number, number, number, number, number];
      const corners = [[0, 0], [layer.width, 0], [layer.width, layer.height], [0, layer.height]].map(([px, py]) => [a * px! + c * py! + x, b * px! + d * py! + y] as const);
      const xs = corners.map(corner => corner[0]), ys = corners.map(corner => corner[1]);
      return { x: Math.min(...xs), y: Math.min(...ys), width: Math.max(...xs) - Math.min(...xs), height: Math.max(...ys) - Math.min(...ys) };
    });
  } catch {
    return [];
  }
}

function snapScene(page: Page, layers: readonly SnapBox[], aids: ViewAids, guides: readonly Guide[] = page.guides): SnapScene {
  return aids.snapping ? { canvas: page.canvas, guides: aids.guides ? guides : [], layers, grid: aids.grid ? aids.gridSpacing : null } : {};
}

/** 📮️ The arguments of a guide command: every number travels as `value`, as the panel's number inputs send it. */
export function guideActionArgs(edit: GuideEdit): Record<string, unknown> {
  if (edit.action === "removeGuide") return { index: edit.index };
  return edit.action === "addGuide" ? { axis: edit.axis, value: edit.position } : { index: edit.index, value: edit.position };
}

/** 🧲️ The snap of a view at one zoom: document points snap to what it shows, except the `selected` layers being dragged. */
export function viewSnapper(documentJson: string, assetExtentsJson: string, selected: readonly string[], aids: ViewAids, zoom: number) {
  const snapper = createSnapper(snapScene(readPage(documentJson), layerBoxes(documentJson, assetExtentsJson, selected), aids), zoom);
  return (point: SnapPoint): [number, number] => snapper.snap(point);
}

/** ⌨️ While Ctrl or Cmd is held a drag snaps to nothing. */
export const unlessHeld = (snap: (point: SnapPoint) => readonly [number, number], held: boolean) => held ? (point: SnapPoint): [number, number] => [point[0], point[1]] : snap;

/** 🧲️ The gesture snap hook of this view: document points snap to what the view shows, except the selected layers being dragged. */
export function useViewSnap(documentJson: string, assetExtentsJson: string, selectionJson: string, aids: ViewAids = DEFAULT_VIEW_AIDS, camera: RefObject<{ zoom: number }>) {
  const scene = useMemo(() => {
    let selected: string[] = [];
    try { selected = JSON.parse(selectionJson) as string[]; } catch { selected = []; }
    return snapScene(readPage(documentJson), layerBoxes(documentJson, assetExtentsJson, selected), aids);
  }, [documentJson, assetExtentsJson, selectionJson, aids.snapping, aids.guides, aids.grid, aids.gridSpacing]);
  return (point: SnapPoint): [number, number] => createSnapper(scene, camera.current?.zoom ?? 1).snap(point);
}

export function ViewAidsOverlay({ documentJson, assetExtentsJson, aids = DEFAULT_VIEW_AIDS, grabGuides, camera, container, dispatch, onWheel }: {
  readonly documentJson: string;
  readonly assetExtentsJson: string;
  readonly aids?: ViewAids;
  /** ✋️ Whether guides take the pointer: only while the layer tool is active. */
  readonly grabGuides: boolean;
  readonly camera: ObservedCameraRefV1;
  readonly container: RefObject<HTMLDivElement | null>;
  readonly dispatch: (action: string, args?: Record<string, unknown>) => void | Promise<unknown>;
  readonly onWheel: (event: WheelEvent<HTMLDivElement>) => void;
}) {
  const { i18n } = useTranslation();
  const language = i18n.resolvedLanguage?.split("-")[0];
  const text = language === "en" || language === "de" ? labels[language] : undefined;
  const page = useMemo(() => readPage(documentJson), [documentJson]);
  const layers = useMemo(() => layerBoxes(documentJson, assetExtentsJson, []), [documentJson, assetExtentsJson]);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [, setView] = useState(0);
  const [drag, setDrag] = useState<(GuideDrag & { readonly released?: boolean }) | null>(null);
  const [announcement, setAnnouncement] = useState("");
  const held = useRef<{ pointerId: number; drag: GuideDrag } | null>(null);

  useEffect(() => camera.subscribe(() => setView(value => value + 1)), [camera]);
  useEffect(() => {
    const host = container.current;
    if (!host) return;
    const measure = () => { const area = host.getBoundingClientRect(); setSize({ width: area.width, height: area.height }); };
    const observer = new ResizeObserver(measure);
    observer.observe(host);
    measure();
    return () => observer.disconnect();
  }, [container]);
  useEffect(() => { held.current = null; setDrag(null); }, [documentJson]);
  useEffect(() => {
    const active = held.current;
    if (active && (!aids.guides || (active.drag.index === null ? !aids.rulers : !grabGuides))) { held.current = null; setDrag(null); }
  }, [aids.guides, aids.rulers, grabGuides]);

  const view = camera.current;
  const toScreen = (value: number, coordinate: 0 | 1) => (value - (coordinate === 0 ? view.x : view.y)) * view.zoom + (coordinate === 0 ? size.width : size.height) / 2;
  const origin = screenToWorldLogical(0, 0, view, size.width, size.height), limit = screenToWorldLogical(size.width, size.height, view, size.width, size.height);
  const screenPoint = (event: PointerEvent<Element>): SnapPoint => {
    const area = container.current!.getBoundingClientRect();
    return [event.clientX - area.left, event.clientY - area.top];
  };
  const follow = (from: GuideDrag, screen: SnapPoint, held: boolean) => {
    const at = screenToWorldLogical(screen[0], screen[1], view, size.width, size.height);
    const others = page.guides.filter((_, index) => index !== from.index);
    return followGuide(from, [at.x, at.y], createSnapper(held ? {} : snapScene(page, layers, aids, others), view.zoom));
  };
  const publish = (edit: GuideEdit) => {
    setAnnouncement(text ? text[edit.action === "addGuide" ? "added" : edit.action === "moveGuide" ? "moved" : "removed"] : "");
    void dispatch(edit.action, guideActionArgs(edit));
  };

  const press = (event: PointerEvent<Element>, start: GuideDrag) => {
    if (event.button !== 0 || held.current) return;
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.setPointerCapture(event.pointerId);
    held.current = { pointerId: event.pointerId, drag: start };
    setDrag(start.index === null ? null : start);
  };
  const move = (event: PointerEvent<Element>) => {
    const active = held.current;
    if (!active || active.pointerId !== event.pointerId) return;
    active.drag = follow(active.drag, screenPoint(event), event.ctrlKey || event.metaKey);
    setDrag(active.drag);
  };
  const lift = (event: PointerEvent<Element>) => {
    const active = held.current;
    if (!active || active.pointerId !== event.pointerId) return;
    held.current = null;
    const screen = screenPoint(event);
    const free = event.ctrlKey || event.metaKey;
    const edit = releaseGuide(follow(active.drag, screen, free), screen, aids.rulers);
    if (!edit) { setDrag(null); return; }
    setDrag(edit.action === "removeGuide" ? null : { ...follow(active.drag, screen, free), released: true });
    publish(edit);
  };
  const abort = () => {
    if (!held.current) return;
    held.current = null;
    setDrag(null);
    setAnnouncement(text?.cancelled ?? "");
  };
  const abortPointer = (event: PointerEvent<Element>) => { if (held.current?.pointerId === event.pointerId) abort(); };
  const gesture = { onPointerMove: move, onPointerUp: lift, onPointerCancel: abortPointer, onLostPointerCapture: abortPointer };
  const heldKey = (event: KeyboardEvent<Element>): boolean => {
    if (!held.current) return false;
    if (event.key === "Escape") abort();
    else if (!["Delete", "Backspace", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key) && !startsControlActivation(event.nativeEvent)) return false;
    event.preventDefault();
    event.stopPropagation();
    return true;
  };

  const rulerKey = (event: KeyboardEvent<HTMLDivElement>, axis: GuideAxis) => {
    if (heldKey(event)) return;
    if (event.key === "Escape") { abort(); return; }
    if (!startsControlActivation(event.nativeEvent)) return;
    event.preventDefault();
    event.stopPropagation();
    const coordinate = guideCoordinate(axis);
    publish({ action: "addGuide", axis, position: Math.round(coordinate === 0 ? view.x : view.y) });
  };
  const guideKey = (event: KeyboardEvent<SVGGElement>, guide: Guide, index: number) => {
    if (heldKey(event)) return;
    if (event.key === "Escape") { abort(); return; }
    if (event.key === "Delete" || event.key === "Backspace") {
      event.preventDefault();
      event.stopPropagation();
      publish({ action: "removeGuide", index });
      return;
    }
    const step = event.key === (guide.axis === "horizontal" ? "ArrowUp" : "ArrowLeft") ? -1 : event.key === (guide.axis === "horizontal" ? "ArrowDown" : "ArrowRight") ? 1 : 0;
    if (!step) return;
    event.preventDefault();
    event.stopPropagation();
    publish({ action: "moveGuide", index, position: guide.position + step * (event.shiftKey ? 10 : 1) });
  };

  const gridPath = () => {
    const canvas = page.canvas;
    if (!aids.grid || !canvas) return "";
    const step = gridStep(aids.gridSpacing, view.zoom);
    const left = Math.max(canvas.x, origin.x), right = Math.min(canvas.x + canvas.width, limit.x);
    const top = Math.max(canvas.y, origin.y), bottom = Math.min(canvas.y + canvas.height, limit.y);
    if (!(right > left && bottom > top)) return "";
    return [
      ...linePositions(left, right, step).map(x => `M${toScreen(x, 0)} ${toScreen(top, 1)}V${toScreen(bottom, 1)}`),
      ...linePositions(top, bottom, step).map(y => `M${toScreen(left, 0)} ${toScreen(y, 1)}H${toScreen(right, 0)}`),
    ].join("");
  };
  const ruler = (coordinate: 0 | 1) => {
    const step = rulerStep(view.zoom), minor = step / rulerMinorCount(step);
    const low = coordinate === 0 ? origin.x : origin.y, high = coordinate === 0 ? limit.x : limit.y;
    const ticks = linePositions(low, high, minor).map(value => {
      const at = toScreen(value, coordinate);
      const major = Math.abs(value / step - Math.round(value / step)) < 1e-6;
      const length = major ? RULER_SIZE : RULER_SIZE / 4;
      return { at, major, value: Math.round(value), path: coordinate === 0 ? `M${at} ${RULER_SIZE}v${-length}` : `M${RULER_SIZE} ${at}h${-length}` };
    });
    return (
      <g className="pointer-events-none">
        <path d={ticks.map(tick => tick.path).join("")} className="stroke-muted-foreground" fill="none" />
        {ticks.filter(tick => tick.major).map(tick => (
          <text key={tick.value} className="fill-muted-foreground text-[9px]" transform={coordinate === 0 ? `translate(${tick.at + 2} 9)` : `translate(9 ${tick.at - 2}) rotate(-90)`}>{tick.value}</text>
        ))}
      </g>
    );
  };

  const shown: (Guide & { readonly index: number | null })[] = aids.guides
    ? page.guides.map((guide, index) => ({ axis: guide.axis, position: drag?.index === index ? drag.position : guide.position, index }))
    : [];
  if (drag && drag.index === null) shown.push({ axis: drag.axis, position: drag.position, index: null });
  const strip = (axis: GuideAxis) => {
    const across = axis === "horizontal";
    return (
      <div
        role="button"
        tabIndex={0}
        aria-label={text?.[across ? "horizontalRuler" : "verticalRuler"]}
        data-paint2d-ruler={axis}
        className={`pointer-events-auto absolute touch-none ${across ? "top-0 cursor-row-resize" : "left-0 cursor-col-resize"}`}
        style={across ? { left: RULER_SIZE, right: 0, height: RULER_SIZE } : { top: RULER_SIZE, bottom: 0, width: RULER_SIZE }}
        onPointerDown={event => {
          const screen = screenPoint(event), at = screenToWorldLogical(screen[0], screen[1], view, size.width, size.height);
          if (aids.guides) press(event, { index: null, axis, position: Math.round(across ? at.y : at.x) });
        }}
        onKeyDown={event => rulerKey(event, axis)}
        onWheel={onWheel}
        {...gesture}
      />
    );
  };

  return (
    <div className="pointer-events-none absolute inset-0 z-40 overflow-hidden" data-paint2d-view-aids="">
      <svg width={size.width} height={size.height} className="absolute inset-0">
        <path d={gridPath()} className="stroke-muted-foreground" strokeOpacity={0.45} fill="none" />
        {shown.map(guide => {
          const coordinate = guideCoordinate(guide.axis), at = toScreen(guide.position, coordinate);
          const line = coordinate === 1 ? { x1: 0, x2: size.width, y1: at, y2: at } : { x1: at, x2: at, y1: 0, y2: size.height };
          const index = guide.index;
          return (
            <g
              key={index ?? "new"}
              role="slider"
              tabIndex={index === null ? -1 : 0}
              aria-label={text?.[guide.axis]}
              aria-description={text?.keys}
              aria-orientation={guide.axis === "horizontal" ? "vertical" : "horizontal"}
              aria-valuenow={guide.position}
              className="outline-none [&:focus-visible>line:last-child]:stroke-2"
              onKeyDown={index === null ? undefined : event => guideKey(event, guide, index)}
            >
              {grabGuides && index !== null && (
                <line
                  {...line}
                  stroke="transparent"
                  strokeWidth={9}
                  className={`pointer-events-auto touch-none ${coordinate === 1 ? "cursor-row-resize" : "cursor-col-resize"}`}
                  onPointerDown={event => press(event, { index, axis: guide.axis, position: guide.position })}
                  {...gesture}
                />
              )}
              <line {...line} className="pointer-events-none stroke-accent" />
            </g>
          );
        })}
        {aids.rulers && (
          <>
            <path d={`M0 0H${size.width}V${RULER_SIZE}H${RULER_SIZE}V${size.height}H0Z`} className="fill-background" />
            {ruler(0)}
            {ruler(1)}
            <rect width={RULER_SIZE} height={RULER_SIZE} className="fill-background" />
          </>
        )}
      </svg>
      {aids.rulers && strip("horizontal")}
      {aids.rulers && strip("vertical")}
      <p role="status" className="sr-only">{announcement}</p>
    </div>
  );
}

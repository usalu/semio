/** 🔍️ The drawing preview as a sheet on a desk: wheel and pinch zoom at the pointer, drag pans, double click fits, and the
 * same by keyboard, see https://www.w3.org/TR/pointerevents3/. */
import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode, type WheelEvent } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import { GestureRecognizer, pinchWheelDelta, PINCH_WHEEL_PIXELS_PER_DOUBLING } from "../../../../../../../../🔨️modules/🕹️interaction/👆️gesture/🟦️.ts";
import { ownWheel } from "../../🛞️own-wheel/🟦️.ts";
import { SHEET_ZOOM_STEP, sheetCommand, sheetKeyCommand, sheetPercent, sheetPlacement, type Sheet, type SheetCommand, type SheetView } from "./🧮️math/🟦️.ts";

const SETTLE_MS = 150;
const CHECKERBOARD = "repeating-conic-gradient(#8f8f8f 0 25%, #a6a6a6 0 50%) 0 0 / 16px 16px";

export type SheetFrame = Readonly<{
  /** 📐️ Where the sheet is drawn; absent until the viewport is measured. */
  placement?: Readonly<{ left: number; top: number; width: number; height: number }>;
  /** 🔎️ The sheet width of the last view that came to rest. */
  settledWidth?: number;
  settledHeight?: number;
  paper: string;
}>;

/** 🪟️ Owns the view of one sheet and its controls. A new `sheetKey` (other surface or proportions) fits the sheet again. */
export function DrawingSheetView({ sheet, sheetKey, color, overlay, children }: Readonly<{ sheet: Sheet; sheetKey: string; color: string | null; overlay?: ReactNode; children: (frame: SheetFrame) => ReactNode }>) {
  const [stored, setStored] = useState<{ key: string; view: SheetView }>({ key: sheetKey, view: null });
  const [viewport, setViewport] = useState<readonly [number, number]>([0, 0]);
  const [element, setElement] = useState<HTMLDivElement | null>(null);
  const [settled, setSettled] = useState<{ width: number; height: number } | null>(null);
  const [checkered, setCheckered] = useState(false);
  const [announcedZoom, setAnnouncedZoom] = useState("");
  const gesture = useRef(new GestureRecognizer());
  const drag = useRef<{ pointerId: number; x: number; y: number } | null>(null);
  const gestureStart = useRef<{ key: string; view: SheetView } | null>(null);
  const view = stored.key === sheetKey ? stored.view : null;
  const measured = viewport[0] > 0 && viewport[1] > 0;
  const percent = measured ? sheetPercent(view, sheet, viewport) : null;
  const placed = measured ? sheetPlacement(view, sheet, viewport) : null;
  const placement = placed ? { left: placed.x, top: placed.y, width: placed.width, height: placed.height } : undefined;
  const labels = {
    view: useLabel("ui.host.drawingView"),
    help: useLabel("ui.host.drawingViewHelp"),
    controls: useLabel("ui.host.drawingViewControls"),
    zoomIn: useLabel("ui.host.zoomIn"),
    zoomOut: useLabel("ui.host.zoomOut"),
    fit: useLabel("ui.host.zoomFit"),
    actual: useLabel("ui.host.zoomActual"),
    transparent: useLabel("ui.host.transparentExport"),
    checkerboard: useLabel("ui.host.checkerboard"),
  };

  const run = useCallback((command: SheetCommand, anchor?: readonly [number, number]) => {
    if (!measured) return;
    setStored((previous) => ({ key: sheetKey, view: sheetCommand(previous.key === sheetKey ? previous.view : null, sheet, viewport, command, anchor) }));
  }, [measured, sheetKey, sheet, viewport]);

  const attach = useCallback((node: HTMLDivElement | null) => {
    ownWheel(node);
    setElement(node);
  }, []);
  useEffect(() => {
    if (!element) return;
    const measure = () => setViewport((previous) => previous[0] === element.clientWidth && previous[1] === element.clientHeight ? previous : [element.clientWidth, element.clientHeight]);
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [element]);
  const width = placement?.width, height = placement?.height;
  useEffect(() => {
    if (width === undefined || height === undefined) return;
    const timer = setTimeout(() => { setSettled({ width, height }); if (percent !== null) setAnnouncedZoom(`${percent} %`); }, settled ? SETTLE_MS : 0);
    return () => clearTimeout(timer);
  }, [width, height, percent]);

  const local = (event: { clientX: number; clientY: number }): [number, number] => {
    const bounds = element!.getBoundingClientRect();
    return [event.clientX - bounds.left, event.clientY - bounds.top];
  };
  const down = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button > 1) return;
    if (gesture.current.pointers.length === 0) gestureStart.current = { key: sheetKey, view };
    event.currentTarget.focus({ preventScroll: true });
    event.currentTarget.setPointerCapture?.(event.pointerId);
    const [x, y] = local(event);
    const verdict = gesture.current.down({ pointerId: event.pointerId, x, y });
    drag.current = verdict.kind === "single" ? { pointerId: event.pointerId, x, y } : null;
  };
  const move = (event: PointerEvent<HTMLDivElement>) => {
    const [x, y] = local(event);
    const verdict = gesture.current.move({ pointerId: event.pointerId, x, y });
    if (verdict.kind === "pinch") {
      const { scale, panX, panY, centroidX, centroidY } = verdict.step;
      run({ zoom: scale }, [centroidX - panX, centroidY - panY]);
      run({ pan: [panX, panY] });
      return;
    }
    const held = drag.current;
    if (verdict.kind !== "single" || held?.pointerId !== event.pointerId) return;
    drag.current = { pointerId: event.pointerId, x, y };
    run({ pan: [x - held.x, y - held.y] });
  };
  const up = (event: PointerEvent<HTMLDivElement>) => {
    gesture.current.up(event.pointerId);
    if (drag.current?.pointerId === event.pointerId) drag.current = null;
    if (gesture.current.pointers.length === 0) gestureStart.current = null;
  };
  const cancel = (target: HTMLDivElement, pointerId?: number) => {
    const pointers = gesture.current.pointers;
    if (!pointers.length || (pointerId !== undefined && !pointers.some((pointer) => pointer.pointerId === pointerId))) return false;
    const start = gestureStart.current;
    gesture.current = new GestureRecognizer();
    gestureStart.current = null;
    drag.current = null;
    if (start?.key === sheetKey) setStored(start);
    for (const pointer of pointers) if (target.hasPointerCapture?.(pointer.pointerId)) target.releasePointerCapture(pointer.pointerId);
    return true;
  };
  const wheel = (event: WheelEvent<HTMLDivElement>) => {
    const pixels = event.deltaY * (event.deltaMode === 1 ? 16 : 1);
    const delta = event.ctrlKey ? pinchWheelDelta(Math.exp(-pixels / 100)) : pixels;
    run({ zoom: 2 ** (-delta / PINCH_WHEEL_PIXELS_PER_DOUBLING) }, local(event));
  };
  const key = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape" && cancel(event.currentTarget)) { event.preventDefault(); event.stopPropagation(); return; }
    const command = event.ctrlKey || event.metaKey || event.altKey ? null : sheetKeyCommand(event.key);
    if (!command) return;
    event.preventDefault();
    event.stopPropagation();
    run(command);
  };

  const cell = "min-h-6 min-w-6 shrink-0 px-single py-0.5 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-[44px] pointer-coarse:min-w-[44px]";
  const button = (label: string, text: string, command: SheetCommand) => (
    <button data-shared-border-cell="" type="button" aria-label={label} title={label} className={cell} onClick={() => run(command)}>{text}</button>
  );
  return (
    <div className="flex min-h-0 flex-1 flex-col" style={{ paddingTop: "max(var(--window-chrome-top-start, 0px), var(--window-chrome-top-end, 0px))" }}>
      <div className="relative min-h-0 flex-1">
        <div
          ref={attach}
          role="group"
          tabIndex={0}
          aria-label={labels.view}
          aria-description={labels.help}
          data-drawing-viewport=""
          className="absolute inset-0 cursor-grab touch-none select-none overflow-hidden active:cursor-grabbing focus-visible:outline-2 focus-visible:-outline-offset-2"
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={up}
          onPointerCancel={(event) => { cancel(event.currentTarget, event.pointerId); }}
          onLostPointerCapture={(event) => { cancel(event.currentTarget, event.pointerId); }}
          onWheel={wheel}
          onKeyDown={key}
          onDoubleClick={() => run("fit")}
        >
          {children({ placement, settledWidth: settled?.width, settledHeight: settled?.height, paper: color ?? (checkered ? CHECKERBOARD : "#ffffff") })}
        </div>
        {overlay ? <div className="absolute inset-x-0 bottom-0 flex max-h-full bg-background/80">{overlay}</div> : null}
      </div>
      <SharedBorderRow orientation="horizontal" role="toolbar" aria-label={labels.controls} data-drawing-controls="" className="mx-auto max-w-full shrink-0 flex-wrap items-center justify-center text-xs">
        {button(labels.zoomOut, "−", { zoom: 1 / SHEET_ZOOM_STEP })}
        <output data-shared-border-cell="" aria-hidden="true" className="min-w-[6ch] px-single text-center font-mono tabular-nums">{percent !== null ? `${percent} %` : "–"}</output>
        <span data-drawing-zoom-status="" role="status" aria-live="polite" aria-atomic="true" className="sr-only">{announcedZoom}</span>
        {button(labels.zoomIn, "+", { zoom: SHEET_ZOOM_STEP })}
        {button(labels.fit, labels.fit, "fit")}
        {button(labels.actual, "100 %", "actual")}
        <span data-shared-border-cell="" dir="ltr" className="px-single font-mono opacity-70">{sheet.width} × {sheet.height} px</span>
        {color === null ? (
          <>
            <span data-shared-border-cell="" data-drawing-transparent="" className="px-single">{labels.transparent}</span>
            <button data-shared-border-cell="" type="button" aria-pressed={checkered} className={`${cell} aria-pressed:bg-muted`} onClick={() => setCheckered((previous) => !previous)}>{labels.checkerboard}</button>
          </>
        ) : null}
      </SharedBorderRow>
    </div>
  );
}

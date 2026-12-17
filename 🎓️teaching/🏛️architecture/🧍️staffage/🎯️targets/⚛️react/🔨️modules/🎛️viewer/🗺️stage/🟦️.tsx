/** 🗺️ The stage of the viewer: one figure in true paper size times a zoom, panned by drag, wheel and keys, on the ground the reader chose.
 *
 * Zoom is a screen transform only (zoom 1 = print size, `1 mm` = 96/25.4 px) and never changes the scene or its scale; pan is stored in paper millimetres so it survives a zoom. Every view shares one window around the model origin,
 * so switching views never moves the figure. Keys on the focused stage: `+` `-` zoom, `0` fit, `1` print size, Alt+arrows pan.
 *
 * @see ../../🧍️figure/🟦️.tsx — the figure
 * @see ../../🧮️pipeline/🟦️.ts — `SceneFrame`
 */
import { useCallback, useEffect, useId, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactElement } from "react";
import { CSS_PX_PER_MM } from "@teaching/staffage";
import type { Asset, DepictionOptions, DisplayRange, DrawingScene, EvaluatedState, FlowConditions, FlowField, FlowLayer, FlowMarkDetail, StructuralResult, ThermalField, EvaluationQuery, ForceQuantity, ItemValue, Language, StyleId, Styling, ThermalQuantity, View, Viewpoint, Environment } from "@teaching/staffage";
import type { StaffageClock } from "../../⏱️clock/🟦️.ts";
import { StaffageFigure } from "../../🧍️figure/🟦️.tsx";
import { useSize } from "../../🥞️levels/🟦️.tsx";
import type { SceneFrame } from "../../🧮️pipeline/🟦️.ts";
import type { Background } from "../../💾️persistence/🟦️.ts";
import { cn } from "../../🪟️chrome/🟦️.tsx";
import { FigureBoundary } from "../../🖼️previews/🟦️.tsx";
import { Notice } from "../../🪟️chrome/🟦️.tsx";

/** 🎨️ The ground colours of the stage. */
export const GROUND_COLOURS: Readonly<Record<Exclude<Background, "transparent">, string>> = { dark: "#001117", light: "#f7f3e3", paper: "#ffffff" };

/** ⚙️ The props of {@link Stage}. */
export type StageProps = {
  readonly asset: Asset;
  readonly query: EvaluationQuery;
  readonly clock: StaffageClock;
  readonly view: View;
  readonly style?: StyleId;
  readonly styling?: Styling;
  readonly viewpoint: Viewpoint;
  readonly scale: number;
  readonly language: Language;
  readonly theme: "light" | "dark";
  readonly ground: Background;
  readonly transparent: boolean;
  readonly frame: SceneFrame | undefined;
  readonly anchor: SceneFrame | undefined;
  readonly zoom: "fit" | number;
  readonly pan: { readonly xMm: number; readonly yMm: number };
  readonly onZoom: (zoom: "fit" | number, pan?: StageProps["pan"]) => void;
  readonly onPan: (pan: { readonly xMm: number; readonly yMm: number }) => void;
  readonly label: string;
  readonly help: string;
  readonly thermalQuantity: ThermalQuantity;
  readonly forceQuantity: ForceQuantity;
  readonly range: DisplayRange;
  readonly patterns: boolean;
  readonly diagrams: DepictionOptions["diagrams"];
  readonly environment: Environment | undefined;
  readonly flow?: readonly FlowLayer[];
  readonly flowConditions?: FlowConditions;
  readonly flowDetail?: FlowMarkDetail;
  readonly onFlow?: (flow: FlowField | null) => void;
  readonly onEvaluated: (frame: { state: EvaluatedState; thermal: ThermalField; structure: StructuralResult; scene: DrawingScene }) => void;
  readonly onInspect: (value: ItemValue | null, item: { bone?: string; region?: string } | null) => void;
  readonly onFit?: (zoom: number) => void;
  readonly sheet?: { readonly widthMm: number; readonly heightMm: number; readonly render: (zoom: number) => ReactElement };
  readonly className?: string;
};

const MIN_ZOOM = 0.05;
const MAX_ZOOM = 64;

/** 🗺️ The pannable, zoomable stage. */
export function Stage(props: StageProps): ReactElement {
  const { frame, zoom, pan, onZoom, onPan, ground, transparent } = props;
  const [attach, size] = useSize({ width: 800, height: 520 });
  const helpId = useId();
  const [drag, setDrag] = useState<{ readonly xMm: number; readonly yMm: number } | null>(null);
  const start = useRef<{ x: number; y: number; pan: { xMm: number; yMm: number } } | null>(null);
  const element = useRef<HTMLDivElement | null>(null);
  const touches = useRef(new Map<number, { x: number; y: number }>());
  const pinch = useRef<{ distance: number; zoom: number } | null>(null);
  const widthMm = props.sheet?.widthMm ?? (frame === undefined ? 100 : frame.maxX - frame.minX);
  const heightMm = props.sheet?.heightMm ?? (frame === undefined ? 100 : frame.maxY - frame.minY);
  const fit = Math.max(MIN_ZOOM, Math.min((size.width - 24) / (widthMm * CSS_PX_PER_MM), (size.height - 24) / (heightMm * CSS_PX_PER_MM), MAX_ZOOM));
  const effective = zoom === "fit" ? fit : zoom;
  const centre = (box: SceneFrame | undefined): { readonly x: number; readonly y: number } => (box === undefined ? { x: 0, y: 0 } : { x: (box.minX + box.maxX) / 2, y: (box.minY + box.maxY) / 2 });
  const shift = zoom === "fit" || props.sheet !== undefined ? { x: 0, y: 0 } : { x: centre(frame).x - centre(props.anchor).x, y: centre(frame).y - centre(props.anchor).y };
  const shown = drag ?? pan;
  const px = CSS_PX_PER_MM * effective;
  const planar = props.viewpoint === "plan" || props.sheet !== undefined;
  const zoomAt = (value: number, x: number, y: number): void => {
    const next = Number(Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, value)).toFixed(3));
    const box = element.current!.getBoundingClientRect();
    const factor = (1 / next - 1 / effective) / CSS_PX_PER_MM;
    onZoom(next, { xMm: pan.xMm + (x - box.left - box.width / 2) * factor, yMm: pan.yMm + (y - box.top - box.height / 2) * factor });
  };
  const latest = useRef({ effective, zoomAt });
  latest.current = { effective, zoomAt };
  useEffect(() => props.onFit?.(fit), [fit]);
  useEffect(() => {
    const node = element.current;
    if (node === null) return;
    const wheel = (event: WheelEvent): void => {
      event.preventDefault();
      const next = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, latest.current.effective * Math.exp(-event.deltaY * 0.0015)));
      latest.current.zoomAt(next, event.clientX, event.clientY);
    };
    node.addEventListener("wheel", wheel, { passive: false });
    return () => node.removeEventListener("wheel", wheel);
  }, []);
  const attachBoth = useCallback(
    (node: HTMLDivElement | null): void => {
      element.current = node;
      attach(node);
    },
    [attach],
  );
  const down = (event: PointerEvent<HTMLDivElement>): void => {
    if (event.button !== 0) return;
    if (planar && event.pointerType === "touch") {
      touches.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
      if (touches.current.size === 2) {
        const [a, b] = [...touches.current.values()];
        pinch.current = { distance: Math.hypot(a.x - b.x, a.y - b.y), zoom: effective };
        start.current = null;
        setDrag(null);
      }
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    if (pinch.current) return;
    start.current = { x: event.clientX, y: event.clientY, pan };
  };
  const move = (event: PointerEvent<HTMLDivElement>): void => {
    if (touches.current.has(event.pointerId)) {
      touches.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
      if (pinch.current && touches.current.size === 2) {
        const [a, b] = [...touches.current.values()];
        zoomAt(pinch.current.zoom * Math.hypot(a.x - b.x, a.y - b.y) / Math.max(1, pinch.current.distance), (a.x + b.x) / 2, (a.y + b.y) / 2);
        return;
      }
    }
    const origin = start.current;
    if (origin === null) return;
    setDrag({ xMm: origin.pan.xMm + (event.clientX - origin.x) / px, yMm: origin.pan.yMm + (event.clientY - origin.y) / px });
  };
  const cancelDrag = (): void => {
    start.current = null;
    setDrag(null);
  };
  const up = (event: PointerEvent<HTMLDivElement>): void => {
    touches.current.delete(event.pointerId);
    pinch.current = null;
    if (start.current !== null && drag !== null) onPan({ xMm: drag.xMm, yMm: drag.yMm });
    cancelDrag();
  };
  const key = (event: KeyboardEvent<HTMLDivElement>): void => {
    const step = (event.shiftKey ? 40 : 10) / px;
    if (event.altKey && event.key.startsWith("Arrow")) {
      event.preventDefault();
      event.stopPropagation();
      onPan({ xMm: pan.xMm + (event.key === "ArrowLeft" ? step : event.key === "ArrowRight" ? -step : 0), yMm: pan.yMm + (event.key === "ArrowUp" ? step : event.key === "ArrowDown" ? -step : 0) });
    } else if (event.key === "+" || event.key === "=") onZoom(Math.min(MAX_ZOOM, Number((effective * 1.25).toFixed(3))));
    else if (event.key === "-") onZoom(Math.max(MIN_ZOOM, Number((effective / 1.25).toFixed(3))));
    else if (event.key === "0") onZoom("fit");
    else if (event.key === "1") onZoom(1);
  };
  const colour = transparent ? undefined : GROUND_COLOURS[ground === "transparent" ? "paper" : ground];
  return (
    <div
      ref={attachBoth}
      role="group"
      tabIndex={0}
      aria-label={props.label}
      aria-describedby={helpId}
      aria-keyshortcuts="+ - 0 1 Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown"
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={(event) => { touches.current.delete(event.pointerId); pinch.current = null; cancelDrag(); }}
      onKeyDown={key}
      data-stage=""
      data-shared-border-cell=""
      data-border-probe-art=""
      data-zoom={effective.toFixed(3)}
      className={cn("relative h-[clamp(22rem,64vh,42rem)] w-full select-none overflow-hidden", ground === "transparent" && "staffage-checker", start.current === null ? "cursor-grab" : "cursor-grabbing", props.className)}
      style={{ backgroundColor: colour, touchAction: planar ? "none" : "pan-y pinch-zoom" }}
    >
      <span id={helpId} className="sr-only">
        {props.help}
      </span>
      <div className="absolute left-1/2 top-1/2" style={{ transform: `translate(-50%, -50%) translate(${(shown.xMm + shift.x) * px}px, ${(shown.yMm + shift.y) * px}px)` }}>
        {props.sheet !== undefined ? props.sheet.render(effective) : <FigureBoundary resetKey={props.asset} fallback={(message) => <Notice kind="error" title={props.asset.title[props.language]}>{message}</Notice>}>
          <StaffageFigure
            asset={props.asset}
            query={props.query}
            clock={props.clock}
            view={props.view}
            {...(props.style === undefined ? {} : { style: props.style })}
            {...(props.styling === undefined ? {} : { styling: props.styling })}
            viewpoint={props.viewpoint}
            scale={{ denominator: props.scale }}
            language={props.language}
            theme={props.theme}
            zoom={effective}
            fit="paper"
            transparent={transparent}
            {...(frame === undefined ? {} : { frame })}
            thermalQuantity={props.thermalQuantity}
            forceQuantity={props.forceQuantity}
            range={props.range}
            patterns={props.patterns}
            diagrams={props.diagrams}
            {...(props.environment === undefined ? {} : { environment: props.environment })}
            {...(props.flow === undefined ? {} : { flow: props.flow })}
            {...(props.flowConditions === undefined ? {} : { flowConditions: props.flowConditions })}
            {...(props.flowDetail === undefined ? {} : { flowDetail: props.flowDetail })}
            {...(props.onFlow === undefined ? {} : { onFlow: props.onFlow })}
            live
            onEvaluated={props.onEvaluated}
            onInspect={props.onInspect}
          />
        </FigureBoundary>}
      </div>
    </div>
  );
}

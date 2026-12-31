/** 📈️ Pointer and keyboard chart readout, using only the plot records the host already holds. */
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";
import { screenToWorldLogical, worldToScreenLogical, type ObservedCameraRefV1 } from "../📷️camera-math/🟦️.ts";
import { chartClampV1, chartNearestV1, chartReadoutV1, chartSentenceV1, chartStepV1, type ChartCursorV1 } from "./🧮️nearest/🟦️.ts";

function chartLabelPlacementV1(x: number, y: number, width: number, height: number) {
  const w = Math.max(0, width), h = Math.max(0, height);
  const ax = Math.min(w, Math.max(0, x)), ay = Math.min(h, Math.max(0, y));
  const right = w - ax >= ax, below = h - ay >= ay;
  const horizontal = right ? w - ax : ax, vertical = below ? h - ay : ay;
  const gx = Math.min(8, horizontal / 2), gy = Math.min(8, vertical / 2);
  const maxWidth = Math.min(256, horizontal - gx), maxHeight = vertical - gy;
  const borderWidth = Math.min(1, maxWidth / 2, maxHeight / 2);
  return { ...(right ? { left: ax - x + gx } : { right: x - ax + gx }), ...(below ? { top: ay - y + gy } : { bottom: y - ay + gy }), maxWidth, maxHeight, borderWidth, paddingInline: Math.min(8, Math.max(0, (maxWidth - 2 * borderWidth) / 2)), paddingBlock: Math.min(4, Math.max(0, (maxHeight - 2 * borderWidth) / 2)) };
}

export function CanvasChartReadoutV1({ layersJson, camera, surface, viewportWidth, viewportHeight, touchTap }: Readonly<{
  layersJson: string | undefined;
  camera: ObservedCameraRefV1;
  surface: { readonly current: HTMLElement | null };
  viewportWidth: number;
  viewportHeight: number;
  touchTap?: { current: ((clientX: number, clientY: number) => void) | null };
}>) {
  const chart = useMemo(() => chartReadoutV1(canvas2dLayerRecords(layersJson ?? "[]")), [layersJson]);
  const [hovered, setHovered] = useState<ChartCursorV1 | null>(null);
  const [keyed, setKeyed] = useState<ChartCursorV1 | null>(null);
  const [tapped, setTapped] = useState<ChartCursorV1 | null>(null);
  const [, setView] = useState(0);
  const hoverClient = useRef<readonly [number, number] | null>(null);
  useEffect(() => {
    hoverClient.current = null;
    setHovered(null);
    setTapped(null);
    const element = surface.current;
    if (!element || !chart) return undefined;
    let frame: number | null = null;
    const pointAt = (clientX: number, clientY: number) => {
      const box = element.getBoundingClientRect();
      const world = screenToWorldLogical(clientX - box.left, clientY - box.top, camera.current, box.width, box.height);
      return chartNearestV1(chart, world.x, world.y);
    };
    const updateHover = () => {
      const pointer = hoverClient.current;
      const next = pointer ? pointAt(...pointer) : null;
      setHovered((held) => (held?.series === next?.series && held?.point === next?.point ? held : next));
    };
    const clearHover = () => {
      hoverClient.current = null;
      updateHover();
    };
    const move = (event: PointerEvent) => {
      hoverClient.current = event.pointerType !== "touch" && event.buttons === 0 ? [event.clientX, event.clientY] : null;
      updateHover();
    };
    const selectTouchPoint = (clientX: number, clientY: number) => {
      clearHover();
      setKeyed(null);
      setTapped(pointAt(clientX, clientY));
    };
    if (touchTap) touchTap.current = selectTouchPoint;
    const unsubscribe = camera.subscribe(() => {
      if (frame !== null) return;
      frame = requestAnimationFrame(() => {
        frame = null;
        if (hoverClient.current) updateHover();
        setView((view) => view + 1);
      });
    });
    element.addEventListener("pointermove", move);
    element.addEventListener("pointerleave", clearHover);
    element.addEventListener("pointerdown", clearHover);
    element.addEventListener("pointercancel", clearHover);
    return () => {
      if (touchTap && touchTap.current === selectTouchPoint) touchTap.current = null;
      unsubscribe();
      if (frame !== null) cancelAnimationFrame(frame);
      element.removeEventListener("pointermove", move);
      element.removeEventListener("pointerleave", clearHover);
      element.removeEventListener("pointerdown", clearHover);
      element.removeEventListener("pointercancel", clearHover);
    };
  }, [chart, camera, surface, touchTap]);
  if (!chart) return null;
  const read = hovered ?? keyed ?? tapped;
  const cursor = read && chartClampV1(chart, read);
  const spoken = chartClampV1(chart, keyed ?? tapped ?? { series: 0, point: 0 });
  const point = cursor && chart.series[cursor.series]!.points[cursor.point]!;
  const { x: left, y: top } = point ? worldToScreenLogical(point[0], point[1], camera.current, viewportWidth, viewportHeight) : { x: 0, y: 0 };
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const step = chartStepV1(chart, keyed ?? tapped, event.key, event.shiftKey);
    if (!step) return;
    event.preventDefault();
    event.stopPropagation();
    hoverClient.current = null;
    setHovered(null);
    setTapped(null);
    setKeyed(step.cursor);
  };
  return (
    <>
      <div
        role="slider"
        tabIndex={0}
        data-chart-readout=""
        aria-label={chart.label}
        aria-description={chart.hint}
        aria-orientation="horizontal"
        aria-valuemin={1}
        aria-valuemax={chart.series[spoken.series]!.points.length}
        aria-valuenow={spoken.point + 1}
        aria-valuetext={chartSentenceV1(chart, spoken)}
        className="pointer-events-none absolute inset-0 z-30 focus-visible:outline focus-visible:outline-2 focus-visible:outline-ring"
        onFocus={() => setKeyed((held) => held ?? tapped ?? { series: 0, point: 0 })}
        onBlur={() => setKeyed(null)}
        onKeyDown={onKeyDown}
      />
      {cursor && point ? (
        <div aria-hidden="true" data-chart-readout-tip="" className="pointer-events-none absolute z-40" style={{ left, top }}>
          <span className="absolute -left-1.5 -top-1.5 h-3 w-3 rounded-full border-2 border-foreground bg-background forced-colors:border-[Highlight]" />
          <span data-chart-readout-label="" className="absolute border border-border bg-popover text-xs text-popover-foreground shadow" style={{ ...chartLabelPlacementV1(left, top, viewportWidth, viewportHeight), boxSizing: "border-box", width: "max-content", overflowWrap: "anywhere", overflowX: "hidden", overflowY: "auto" }}>
            {chartSentenceV1(chart, cursor)}
          </span>
        </div>
      ) : null}
    </>
  );
}

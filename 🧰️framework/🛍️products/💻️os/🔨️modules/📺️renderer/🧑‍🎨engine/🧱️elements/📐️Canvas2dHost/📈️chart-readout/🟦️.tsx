/** 📈️ The hover and keyboard readout of a chart canvas: a slider over the plot whose value text is the point read. It works
 * from the records the host already holds, so no pointer move reaches the app. */
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useEffect, useMemo, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";
import { screenToWorldLogical, type CanvasCamera } from "../📷️camera-math/🟦️.ts";
import { chartClampV1, chartNearestV1, chartReadoutV1, chartSentenceV1, chartStepV1, type ChartCursorV1 } from "./🧮️nearest/🟦️.ts";

export function CanvasChartReadoutV1({ layersJson, camera, surface, viewportWidth, viewportHeight }: Readonly<{ layersJson: string | undefined; camera: { readonly current: CanvasCamera }; surface: { readonly current: HTMLElement | null }; viewportWidth: number; viewportHeight: number }>) {
  const chart = useMemo(() => chartReadoutV1(canvas2dLayerRecords(layersJson ?? "[]")), [layersJson]);
  const [hovered, setHovered] = useState<ChartCursorV1 | null>(null);
  const [keyed, setKeyed] = useState<ChartCursorV1 | null>(null);
  const [, setView] = useState(0);
  useEffect(() => {
    setHovered(null);
    const element = surface.current;
    if (!element || !chart) return undefined;
    let frame = 0;
    const move = (event: PointerEvent) => {
      const box = element.getBoundingClientRect();
      const world = screenToWorldLogical(event.clientX - box.left, event.clientY - box.top, camera.current, box.width, box.height);
      const next = event.buttons === 0 ? chartNearestV1(chart, world.x, world.y) : null;
      setHovered((held) => (held?.series === next?.series && held?.point === next?.point ? held : next));
    };
    const leave = () => setHovered(null);
    const follow = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => setView((view) => view + 1));
    };
    element.addEventListener("pointermove", move);
    element.addEventListener("pointerleave", leave);
    element.addEventListener("pointerup", follow);
    element.addEventListener("wheel", follow, { passive: true });
    return () => {
      cancelAnimationFrame(frame);
      element.removeEventListener("pointermove", move);
      element.removeEventListener("pointerleave", leave);
      element.removeEventListener("pointerup", follow);
      element.removeEventListener("wheel", follow);
    };
  }, [chart, camera, surface]);
  if (!chart) return null;
  const read = hovered ?? keyed;
  const cursor = read && chartClampV1(chart, read);
  const spoken = chartClampV1(chart, keyed ?? { series: 0, point: 0 });
  const point = cursor && chart.series[cursor.series]!.points[cursor.point]!;
  const view = camera.current;
  const left = point ? (point[0] - view.x) * (view.zoom || 1) + viewportWidth / 2 : 0;
  const top = point ? (point[1] - view.y) * (view.zoom || 1) + viewportHeight / 2 : 0;
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const step = chartStepV1(chart, keyed, event.key, event.shiftKey);
    if (!step) return;
    event.preventDefault();
    event.stopPropagation();
    setHovered(null);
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
        onFocus={() => setKeyed((held) => held ?? { series: 0, point: 0 })}
        onBlur={() => setKeyed(null)}
        onKeyDown={onKeyDown}
      />
      {cursor && point ? (
        <div aria-hidden="true" data-chart-readout-tip="" className="pointer-events-none absolute z-40" style={{ left, top }}>
          <span className="absolute -left-1.5 -top-1.5 h-3 w-3 rounded-full border-2 border-foreground bg-background forced-colors:border-[Highlight]" />
          <span className="absolute bottom-2 w-max max-w-64 border border-border bg-popover px-2 py-1 text-xs text-popover-foreground shadow" style={left > viewportWidth / 2 ? { right: 8 } : { left: 8 }}>
            {chartSentenceV1(chart, cursor)}
          </span>
        </div>
      ) : null}
    </>
  );
}

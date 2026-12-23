/** 📍️ `PointPlot` — a curve through draggable points: the domain-neutral element behind the `semio.ui.point-plot@1`
 * extension.
 *
 * A press on a point drags it, a press elsewhere adds one and drags that. `onDrag` previews every step, `onCommit`
 * publishes the whole point list once — on release, or per key — and `onCancel` drops an open drag (Escape, lost pointer).
 * Every point is a tab stop: arrows move by one step (Shift: ten), Delete removes, `+` or Insert adds.
 *
 * @see ./📐️geometry/🟦️.ts
 */

import * as React from "react";
import { PLOT_HIT_RADIUS, hitPlot, insertPlotPoint, movePlotPoint, plotKey, plotPointLabel, plotSegments, projectPlot, unprojectPlot, type PlotPoint, type PlotSpec } from "./📐️geometry/🟦️.ts";

export type PointPlotLabels = { readonly plot: string; readonly point: string; readonly instructions: string };

export type PointPlotProps = {
  readonly id: string;
  readonly points: readonly PlotPoint[];
  readonly spec: PlotSpec;
  readonly labels: PointPlotLabels;
  readonly height: number;
  readonly disabled?: boolean;
  readonly onDrag?: (points: readonly PlotPoint[]) => void;
  readonly onCommit: (points: readonly PlotPoint[]) => void;
  readonly onCancel?: () => void;
};

type Drag = { readonly pointerId: number; readonly index: number; points: readonly PlotPoint[]; changed: boolean };

const UNIT = { x: 0, y: 0, width: 100, height: 100 } as const;
const samePoints = (left: readonly PlotPoint[], right: readonly PlotPoint[]): boolean => left.length === right.length && left.every((point, index) => point[0] === right[index]![0] && point[1] === right[index]![1]);

export function PointPlot({ id, points: published, spec, labels, height, disabled = false, onDrag, onCommit, onCancel }: PointPlotProps): React.ReactElement {
  const [draft, setDraft] = React.useState<readonly PlotPoint[] | null>(null);
  const [selected, setSelected] = React.useState(0);
  const area = React.useRef<HTMLDivElement>(null);
  const handles = React.useRef<(HTMLButtonElement | null)[]>([]);
  const drag = React.useRef<Drag | null>(null);
  const refocus = React.useRef(false);
  const publication = JSON.stringify(published);
  React.useEffect(() => {
    if (drag.current === null) setDraft(null);
  }, [publication]);
  const points = draft ?? published;
  const current = Math.min(selected, points.length - 1);
  React.useEffect(() => {
    if (!refocus.current) return;
    refocus.current = false;
    handles.current[current]?.focus();
  });

  const rect = () => {
    const box = area.current!.getBoundingClientRect();
    return { x: box.left, y: box.top, width: box.width, height: box.height };
  };
  const cancel = () => {
    const open = drag.current;
    drag.current = null;
    setDraft(null);
    if (open?.changed) onCancel?.();
  };
  const press = (event: React.PointerEvent<HTMLDivElement>) => {
    if (disabled || event.button !== 0 || drag.current !== null) return;
    event.preventDefault();
    const pointer: PlotPoint = [event.clientX, event.clientY];
    const bounds = rect();
    let index = hitPlot(spec, bounds, points, pointer);
    let next = points;
    if (index === null) {
      const added = insertPlotPoint(spec, points, unprojectPlot(spec, bounds, pointer));
      if (!added) return;
      index = added.selected;
      next = added.points;
    }
    drag.current = { pointerId: event.pointerId, index, points: next, changed: next !== points };
    event.currentTarget.setPointerCapture?.(event.pointerId);
    setSelected(index);
    refocus.current = true;
    setDraft(next);
    if (next !== points) onDrag?.(next);
  };
  const move = (event: React.PointerEvent<HTMLDivElement>) => {
    const open = drag.current;
    if (!open || open.pointerId !== event.pointerId) return;
    const next = movePlotPoint(spec, open.points, open.index, unprojectPlot(spec, rect(), [event.clientX, event.clientY]));
    if (samePoints(next, open.points)) return;
    open.points = next;
    open.changed = true;
    setDraft(next);
    onDrag?.(next);
  };
  const release = (event: React.PointerEvent<HTMLDivElement>) => {
    const open = drag.current;
    if (!open || open.pointerId !== event.pointerId) return;
    drag.current = null;
    if (open.changed) onCommit(open.points);
    else setDraft(null);
  };
  const key = (event: React.KeyboardEvent<HTMLButtonElement>, index: number) => {
    if (event.key === "Escape" && drag.current !== null) {
      event.preventDefault();
      event.stopPropagation();
      cancel();
      return;
    }
    if (disabled || event.key === "Tab" || event.ctrlKey || event.metaKey || event.altKey || drag.current !== null) return;
    const edit = plotKey(spec, points, index, event.key, event.shiftKey);
    if (!edit) return;
    event.preventDefault();
    event.stopPropagation();
    setSelected(edit.selected);
    refocus.current = true;
    if (edit.points === points) return;
    setDraft(edit.points);
    onCommit(edit.points);
  };

  const segments = plotSegments(points, spec.interpolation);
  const at = (point: PlotPoint) => projectPlot(spec, UNIT, point).join(" ");
  const path =
    points.length === 0
      ? ""
      : `M ${at([spec.domain.x[0], points[0]![1]])} L ${at(points[0]!)} ${segments.map(([, out, into, end]) => `C ${at(out)} ${at(into)} ${at(end)}`).join(" ")} L ${at([spec.domain.x[1], points[points.length - 1]![1]])}`;
  return (
    <div role="group" aria-label={labels.plot} aria-describedby={`${id}.instructions`} data-slot="point-plot" id={id} className="bg-element/20 w-full min-w-0 select-none" style={{ height, padding: PLOT_HIT_RADIUS }}>
      <span id={`${id}.instructions`} className="sr-only">
        {labels.instructions}
      </span>
      <div ref={area} data-slot="point-plot-area" className="relative h-full w-full touch-none" onPointerDown={press} onPointerMove={move} onPointerUp={release} onPointerCancel={cancel} onLostPointerCapture={cancel}>
        <svg aria-hidden="true" className="pointer-events-none absolute inset-0 h-full w-full overflow-visible" viewBox="0 0 100 100" preserveAspectRatio="none">
          {[0, 25, 50, 75, 100].map((share) => (
            <path key={share} d={`M ${share} 0 V 100 M 0 ${share} H 100`} className="stroke-muted-foreground/30" fill="none" strokeWidth={1} vectorEffect="non-scaling-stroke" />
          ))}
          <path data-slot="point-plot-curve" d={path} className="stroke-foreground" fill="none" strokeWidth={1.5} vectorEffect="non-scaling-stroke" />
        </svg>
        {points.map((point, index) => {
          const [left, top] = projectPlot(spec, UNIT, point);
          const name = plotPointLabel(labels.point, points, index);
          return (
            <button
              key={index}
              ref={(element) => {
                handles.current[index] = element;
              }}
              type="button"
              role="slider"
              aria-label={name}
              aria-valuemin={spec.domain.y[0]}
              aria-valuemax={spec.domain.y[1]}
              aria-valuenow={point[1]}
              aria-valuetext={name}
              data-slot="point-plot-point"
              data-selected={index === current}
              disabled={disabled}
              onFocus={() => setSelected(index)}
              onKeyDown={(event) => key(event, index)}
              className="border-foreground bg-background data-[selected=true]:bg-active-base focus-visible:ring-emphasized absolute h-3 w-3 -translate-x-1/2 -translate-y-1/2 rounded-full border outline-hidden focus-visible:ring-2 disabled:opacity-50"
              style={{ left: `${left}%`, top: `${top}%` }}
            />
          );
        })}
      </div>
    </div>
  );
}

/** 🧭️ A floor-plan drawing surface for adding route waypoints with a pointer or keyboard. */
import { useId, useLayoutEffect, useRef, useState, type ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import { useArchive } from "../../../🧭️context/🟦️.tsx";
import { snap } from "../../🧱️compose/🟦️.ts";
import { PAD_PX } from "../../📐️geometry/🟦️.ts";
import type { Point } from "../../🚶️movement/🟦️.ts";
import { keyAction } from "../../🧲️keys/🟦️.ts";

export function PathSurface({ origin, lengthM, depthM, metrePx, add, finish }: {
  readonly origin: Point;
  readonly lengthM: number;
  readonly depthM: number;
  readonly metrePx: number;
  readonly add: (point: Point) => void;
  readonly finish: () => void;
}): ReactElement {
  const { t, language } = useArchive();
  const instructions = useId();
  const surface = useRef<HTMLButtonElement>(null);
  const marker = useRef<HTMLSpanElement>(null);
  const keyboardMove = useRef(false);
  const bounded = (xM: number, zM: number): Point => ({ xM: Math.max(0, Math.min(lengthM, xM)), zM: Math.max(-depthM / 2, Math.min(depthM / 2, zM)) });
  const [cursor, setCursor] = useState(() => bounded(origin.xM, origin.zM));
  const point = bounded(cursor.xM, cursor.zM);
  useLayoutEffect(() => { surface.current?.focus({ preventScroll: true }); }, []);
  useLayoutEffect(() => {
    if (!keyboardMove.current) return;
    keyboardMove.current = false;
    marker.current?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  }, [cursor]);
  return (
    <button ref={surface} type="button" data-path-surface="" aria-label={t("playground.path.target")} aria-describedby={instructions}
      className="absolute z-[30000] cursor-crosshair touch-manipulation border-0 bg-transparent p-0 focus-visible:outline-2 focus-visible:outline-current"
      style={{ left: PAD_PX, top: PAD_PX, width: lengthM * metrePx, height: depthM * metrePx }}
      onClick={(event) => {
        if (event.detail === 0) { add(point); return; }
        const bounds = event.currentTarget.getBoundingClientRect();
        if (bounds.width <= 0 || bounds.height <= 0) return;
        const next = bounded(Number(snap((event.clientX - bounds.left) * lengthM / bounds.width).toFixed(3)), Number(snap(depthM / 2 - (event.clientY - bounds.top) * depthM / bounds.height).toFixed(3)));
        setCursor(next);
        add(next);
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          finish();
          return;
        }
        const key = keyAction(event);
        if (key?.kind !== "move" && key?.kind !== "lateral") return;
        event.preventDefault();
        event.stopPropagation();
        keyboardMove.current = true;
        setCursor(key.kind === "move" ? bounded(point.xM + key.deltaM, point.zM) : bounded(point.xM, point.zM + key.deltaM));
      }}>
      <span id={instructions} className="sr-only">{t("playground.path.instructions")}</span>
      <span aria-live="polite" className="sr-only">{t("playground.path.position", { x: formatNumber(point.xM, 2, language), z: formatNumber(point.zM, 2, language) })}</span>
      <span ref={marker} aria-hidden="true" className="pointer-events-none absolute h-5 w-5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-current bg-background/70 outline outline-background" style={{ left: point.xM * metrePx, top: (depthM / 2 - point.zM) * metrePx }} />
    </button>
  );
}

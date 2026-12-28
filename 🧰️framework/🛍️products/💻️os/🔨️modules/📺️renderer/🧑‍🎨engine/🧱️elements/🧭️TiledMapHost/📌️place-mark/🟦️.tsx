/** 📌️ TiledMapHost place mark: the temporary marker of a searched place or the own position with its accuracy circle, following the camera. */
import type { MapView } from "../🔭️map-view/🟦️.ts";
import { useMapScreenView } from "../🎥️screen-view/🟦️.ts";
import { MAP_LINE_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";
import type { MapMark } from "../🧭️map-navigation/🟦️.ts";
import type { MapCore3 } from "../👆️map-pointer/🟦️.ts";

/** ⭕️ The mark on screen: its point and the radius in pixels of its accuracy. */
export function placeMapMark(view: MapView, { at, accuracy }: MapMark): { readonly x: number; readonly y: number; readonly radius: number } {
  const point = view.project(at);
  const north = accuracy ? view.project([at[0], Math.min(85, at[1] + accuracy / 111_320)]) : point;
  return { ...point, radius: Math.abs(point.y - north.y) };
}

export function MapPlaceMark({ core, mark }: { core: MapCore3; mark: MapMark }) {
  const view = useMapScreenView(core);
  if (!view) return null;
  const { x, y, radius } = placeMapMark(view, mark);
  return (
    <svg aria-hidden="true" data-map-place-mark="" className={`pointer-events-none absolute inset-0 z-10 size-full overflow-hidden ${MAP_LINE_CONTRAST_CLASS}`} stroke="var(--color-active-base)" strokeWidth={2}>
      {radius > 8 ? <circle data-map-accuracy="" cx={x} cy={y} r={radius} fill="var(--color-active-base)" fillOpacity={0.12} /> : null}
      <circle data-map-mark-point="" cx={x} cy={y} r={7} fill="var(--color-active-base)" stroke="var(--canvas)" />
      <circle cx={x} cy={y} r={12} fill="none" />
    </svg>
  );
}

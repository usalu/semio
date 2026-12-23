import { pasteClientPointV1, type MediaPointV1 } from "../🖼️media-clipboard/🧭️route/🟦️.ts";

/** 📍️ Where a client point of the browser lies inside a mounted drawing surface, in that surface's own world units. */
export type SurfacePointMapperV1 = (clientX: number, clientY: number) => Readonly<{ x: number; y: number }> | undefined;

const mappers = new WeakMap<object, SurfacePointMapperV1>();
let pointer: MediaPointV1 | undefined;
let tracking = false;
const track = (event: Event): void => {
  const { clientX, clientY } = event as PointerEvent;
  pointer = { x: clientX, y: clientY };
};

/** 📌️ Publishes the mapper of one surface element; returns the release function. */
export function registerSurfacePointV1(element: object, mapper: SurfacePointMapperV1): () => void {
  mappers.set(element, mapper);
  if (!tracking && typeof window !== "undefined") {
    tracking = true;
    for (const type of ["pointermove", "pointerdown"]) window.addEventListener(type, track, { capture: true, passive: true });
  }
  return () => {
    if (mappers.get(element) === mapper) mappers.delete(element);
  };
}

/** 🔎️ The world point under a client point, or undefined for a surface that publishes no mapper. */
export function surfacePointV1(element: object, clientX: number, clientY: number): Readonly<{ x: number; y: number }> | undefined {
  const point = mappers.get(element)?.(clientX, clientY);
  return point !== undefined && Number.isFinite(point.x) && Number.isFinite(point.y) ? point : undefined;
}

/** 🎯️ The world point a paste into one window's drawing surface lands on, or undefined when it shows none. */
export function pasteSurfacePointV1(windowId: string | undefined): Readonly<{ x: number; y: number }> | undefined {
  if (typeof document === "undefined") return undefined;
  const surface = Array.from(document.querySelectorAll("[data-drawing-surface]")).find((element) => windowId === undefined || element.getAttribute("data-window-instance-id") === windowId);
  if (surface === undefined) return undefined;
  const box = surface.getBoundingClientRect();
  const client = pasteClientPointV1(pointer, { x: box.left, y: box.top, width: box.width, height: box.height });
  return surfacePointV1(surface, client.x, client.y);
}

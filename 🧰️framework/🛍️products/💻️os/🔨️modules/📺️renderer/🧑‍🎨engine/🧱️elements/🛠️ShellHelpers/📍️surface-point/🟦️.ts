import { pasteClientPointV1, type MediaPointV1 } from "../🖼️media-clipboard/🧭️route/🟦️.ts";

/** 📍️ Where a client point of the browser lies inside a mounted drawing surface, in that surface's own world units. */
export type SurfacePointMapperV1 = (clientX: number, clientY: number) => Readonly<{ x: number; y: number }> | undefined;

type SurfaceMapping = {
  readonly element: HTMLElement;
  readonly project: SurfacePointMapperV1;
  pointer?: MediaPointV1;
  release(): void;
};
const mappers = new WeakMap<Element, SurfaceMapping>();
const windows = new WeakMap<object, Map<string, Set<SurfaceMapping>>>();

/** 📌️ Keep the last pointer on the exact canvas whose camera can project it. */
export function registerSurfacePointV1(element: HTMLElement, project: SurfacePointMapperV1, shell: object, windowId: string): () => void {
  mappers.get(element)?.release();
  const panes = windows.get(shell) ?? new Map<string, Set<SurfaceMapping>>();
  windows.set(shell, panes);
  const views = panes.get(windowId) ?? new Set<SurfaceMapping>();
  panes.set(windowId, views);
  const track = ({ clientX: x, clientY: y }: PointerEvent) => { mapping.pointer = { x, y }; };
  const clear = () => { delete mapping.pointer; };
  const mapping: SurfaceMapping = {
    element, project,
    release() {
      if (!views.delete(mapping)) return;
      if (!views.size) panes.delete(windowId);
      mappers.delete(element);
      element.removeEventListener("pointermove", track, true);
      element.removeEventListener("pointerdown", track, true);
      element.removeEventListener("pointerleave", clear);
      element.removeEventListener("pointercancel", clear);
    },
  };
  views.add(mapping);
  mappers.set(element, mapping);
  element.addEventListener("pointermove", track, { capture: true, passive: true });
  element.addEventListener("pointerdown", track, { capture: true, passive: true });
  element.addEventListener("pointerleave", clear);
  element.addEventListener("pointercancel", clear);
  return mapping.release;
}

/** 🔎️ Projects a client coordinate through the addressed canvas. */
export function surfacePointV1(element: Element, clientX: number, clientY: number): MediaPointV1 | undefined {
  const point = mappers.get(element)?.project(clientX, clientY);
  return point !== undefined && Number.isFinite(point.x) && Number.isFinite(point.y) ? point : undefined;
}

/** 🎯️ Resolve a paste only inside its shell and window. Ambiguous canvases require focus. */
export function pasteSurfacePointV1(shell: object, windowId: string | undefined): MediaPointV1 | undefined {
  if (!windowId) return undefined;
  const views = windows.get(shell)?.get(windowId);
  if (!views) return undefined;
  let candidate: { mapping: SurfaceMapping; box: DOMRect } | undefined;
  let ambiguous = false;
  for (const mapping of views) {
    const { element } = mapping;
    if (!element.isConnected) continue;
    const box = element.getBoundingClientRect();
    if (box.width <= 0 || box.height <= 0) continue;
    if (element.contains(element.ownerDocument.activeElement)) {
      candidate = { mapping, box };
      ambiguous = false;
      break;
    }
    if (candidate) ambiguous = true;
    else candidate = { mapping, box };
  }
  if (!candidate || ambiguous) return undefined;
  const { mapping, box } = candidate;
  const client = pasteClientPointV1(mapping.pointer, box);
  return surfacePointV1(mapping.element, client.x, client.y);
}

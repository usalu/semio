/** 🛞️ A surface that scrolls and zooms by itself: as its `ref`, this keeps the page from scrolling or zooming along with the wheel and the trackpad pinch.
 *
 * 🧱️ React listens passively at its root, where `preventDefault` does nothing.
 * @see https://developer.mozilla.org/docs/Web/API/EventTarget/addEventListener#passive */
export function ownWheel(element: HTMLElement | null): void {
  element?.addEventListener("wheel", keepPageStill, { passive: false });
}

function keepPageStill(event: Event): void {
  event.preventDefault();
}

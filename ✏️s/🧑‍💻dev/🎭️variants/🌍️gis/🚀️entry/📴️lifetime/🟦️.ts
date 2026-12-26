/** 📴 Disposes the GIS session on page exit and keeps it alive during a browser history restore. */
export function onGisPageExit(target: EventTarget, dispose: () => void): () => void {
  const remove = () => target.removeEventListener("pagehide", hide);
  const hide = (event: Event) => {
    if ((event as PageTransitionEvent).persisted) return;
    remove();
    dispose();
  };
  target.addEventListener("pagehide", hide);
  return remove;
}

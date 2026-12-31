/** 🖥️ Watches the current display scale of the window that owns a canvas. */
export function watchCanvasPixelRatio(view: Window | null, onChange: () => void): () => void {
  if (view === null) return () => {};
  let ratio = view.devicePixelRatio || 1;
  let query: MediaQueryList | undefined;
  let onQuery: (() => void) | undefined;
  let disposed = false;
  const observe = () => {
    if (disposed) return;
    const next = view.devicePixelRatio || 1;
    if (next === ratio) return;
    ratio = next;
    arm();
    onChange();
  };
  const arm = () => {
    if (onQuery) query?.removeEventListener("change", onQuery);
    query = view.matchMedia?.(`(resolution: ${ratio}dppx)`);
    const ownQuery = query;
    onQuery = () => { if (!disposed && query === ownQuery) observe(); };
    query?.addEventListener("change", onQuery);
  };
  arm();
  view.addEventListener("resize", observe);
  return () => {
    disposed = true;
    if (onQuery) query?.removeEventListener("change", onQuery);
    view.removeEventListener("resize", observe);
  };
}

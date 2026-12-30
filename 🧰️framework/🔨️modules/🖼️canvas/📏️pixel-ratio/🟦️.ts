/** 🖥️ Watches the current display scale of the window that owns a canvas. */
export function watchCanvasPixelRatio(view: Window, onChange: () => void): () => void {
  let ratio = view.devicePixelRatio || 1;
  let query: MediaQueryList | undefined;
  const observe = () => {
    const next = view.devicePixelRatio || 1;
    if (next === ratio) return;
    ratio = next;
    arm();
    onChange();
  };
  const arm = () => {
    query?.removeEventListener("change", observe);
    query = view.matchMedia?.(`(resolution: ${ratio}dppx)`);
    query?.addEventListener("change", observe);
  };
  arm();
  view.addEventListener("resize", observe);
  return () => {
    query?.removeEventListener("change", observe);
    view.removeEventListener("resize", observe);
  };
}

/** 🧭 Preserve the chosen viewing angle while resetting only framing. */
export function applyFitOrientation(source: string): string {
  const before = "  const fit = () => setDirection(viewportDirection(camera));";
  const after = "  const fit = () => { camera.zoom = 1; camera.panX = 0; camera.panY = 0; redraw(); };";
  if (source.split(before).length !== 2) throw new Error("Fit source anchor changed");
  return source.replace(before, after);
}

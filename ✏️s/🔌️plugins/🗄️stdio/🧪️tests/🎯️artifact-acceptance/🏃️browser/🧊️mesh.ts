/** 🧊 Checks actual current-revision draw receipts from the selected s Mesh window. */
export function nativeMeshDrawnV1(windowId: string, document: Document = globalThis.document): boolean {
  const target = document.getElementById(windowId);
  if (target?.getAttribute("data-slot") !== "window") return false;
  return [...target.querySelectorAll<HTMLCanvasElement>("canvas[data-world-geometry-drawn]")].some(canvas => {
    const { worldGeometryDrawn, worldGeometryVertices, worldGeometryRevision } = canvas.dataset;
    const surface = canvas.parentElement?.closest<HTMLElement>("[data-world-geometry-revision]");
    const box = canvas.getBoundingClientRect();
    const vertices = Number(worldGeometryVertices);
    return !!worldGeometryDrawn && !!worldGeometryRevision && surface?.dataset.worldGeometryRevision === worldGeometryRevision
      && Number.isSafeInteger(vertices) && vertices > 0 && box.width > 0 && box.height > 0 && document.defaultView?.getComputedStyle(canvas).visibility === "visible";
  });
}

/** 🎬️ Finds a settled rendered example frame in the browser's Energy model window. */
export function readFirstVisitFrame(element: Element): {camera: string; revision: string | null} | null {
  const canvas = element.querySelector("canvas");
  if (!canvas || canvas.width === 0 || canvas.height === 0 || element.querySelector('[data-slot="world-canvas-fault"], [data-shell-fault-boundary]')) return null;
  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return null;
  const camera = element.getAttribute("data-viewport-camera-json");
  const geometry = element.getAttribute("data-meshes-json");
  if (!camera || !geometry) return null;
  try {
    const pose = JSON.parse(camera), meshes = JSON.parse(geometry);
    const vector = (coordinates: unknown): coordinates is number[] => Array.isArray(coordinates) && coordinates.length === 3 && coordinates.every(Number.isFinite);
    if (!Array.isArray(meshes) || !meshes.length || !vector(pose?.position) || !vector(pose.target)
      || !pose.position.some((value, index) => value !== pose.target[index])) return null;
    return {camera: JSON.stringify(pose), revision: element.getAttribute("data-world-geometry-revision")};
  } catch {return null;}
}

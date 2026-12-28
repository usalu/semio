/** 🧾️ Batches actual draw receipts for one committed scene revision. */
type Receipt = { revision: string; ids: Set<string>; pending: boolean; instance: string; mesh: string; vertices: number };
const receipts = new WeakMap<HTMLCanvasElement, Receipt>();
export function recordWorldDraw(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, visualCurrent: boolean, id: string, instance: string, mesh: string, vertices: number): void {
  if (!visualCurrent || !revision || surface.dataset.worldGeometryRevision !== revision || vertices <= 0) return;
  let receipt = receipts.get(canvas);
  if (!receipt || receipt.revision !== revision) {
    receipt = { revision, ids: new Set(), pending: false, instance, mesh, vertices };
    receipts.set(canvas, receipt);
  }
  receipt.ids.add(id); receipt.instance = instance; receipt.mesh = mesh; receipt.vertices = vertices;
  if (receipt.pending) return;
  receipt.pending = true;
  const batch = receipt;
  queueMicrotask(() => {
    batch.pending = false;
    if (!canvas.isConnected || !surface.isConnected || surface.dataset.worldGeometryRevision !== revision || receipts.get(canvas) !== batch) return;
    canvas.dataset.worldGeometryRevision = revision;
    canvas.dataset.worldGeometryDrawnIds = JSON.stringify([...batch.ids]);
    canvas.dataset.worldGeometryDrawn = batch.instance;
    canvas.dataset.worldGeometryMesh = batch.mesh;
    canvas.dataset.worldGeometryVertices = String(batch.vertices);
  });
}

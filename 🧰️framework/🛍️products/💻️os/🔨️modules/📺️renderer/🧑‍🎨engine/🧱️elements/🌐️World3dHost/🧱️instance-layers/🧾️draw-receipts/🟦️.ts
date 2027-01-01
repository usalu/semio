/** 🧾️ Batches actual draw receipts for one committed scene revision. */
type DrawSource = { instance: string; source: string; bytes: number };
type Receipt = { surface: HTMLElement; revision: string; ids: Set<string>; pending: boolean; instance: string; mesh: string; vertices: number; sources: Map<string, DrawSource>; byInstance: Map<string, string>; sourceBytes: number };
const MAX_DRAW_SOURCES = 1024;
const MAX_DRAW_SOURCE_BYTES = 1024 * 1024;
const receipts = new WeakMap<HTMLCanvasElement, Receipt>();
export function recordWorldDraw(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, visualCurrent: boolean, id: string, instance: string, mesh: string, vertices: number, source?: string): void {
  if (!visualCurrent || !revision || surface.dataset.worldGeometryRevision !== revision || vertices <= 0) return;
  let receipt = receipts.get(canvas);
  if (!receipt || receipt.revision !== revision || receipt.surface !== surface) {
    receipt = { surface, revision, ids: new Set(), pending: false, instance, mesh, vertices, sources: new Map(), byInstance: new Map(), sourceBytes: 0 };
    receipts.set(canvas, receipt);
  }
  receipt.ids.add(id); receipt.instance = instance; receipt.mesh = mesh; receipt.vertices = vertices;
  if ((instance.length + mesh.length) * 2 <= MAX_DRAW_SOURCE_BYTES) {
    const key = JSON.stringify([instance, mesh]);
    const priorKey = receipt.byInstance.get(instance);
    const prior = priorKey === undefined ? undefined : receipt.sources.get(priorKey);
    if (prior && priorKey !== undefined) { receipt.sourceBytes -= prior.bytes; receipt.sources.delete(priorKey); receipt.byInstance.delete(instance); }
    const bytes = 2 * (key.length + (source?.length ?? 0));
    if (source && bytes <= MAX_DRAW_SOURCE_BYTES) {
      while (receipt.sources.size >= MAX_DRAW_SOURCES || receipt.sourceBytes + bytes > MAX_DRAW_SOURCE_BYTES) {
        const oldest = receipt.sources.keys().next().value!;
        const discarded = receipt.sources.get(oldest)!;
        receipt.sourceBytes -= discarded.bytes;
        receipt.sources.delete(oldest);
        receipt.byInstance.delete(discarded.instance);
      }
      receipt.sources.set(key, { instance, source, bytes });
      receipt.byInstance.set(instance, key);
      receipt.sourceBytes += bytes;
    }
  }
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

/** 🪪️ Reads a bounded, revision-current instance draw without copying its source into the DOM. */
export function readWorldDrawSourceV1(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, instance: string, mesh: string): Readonly<{ revision: string; instance: string; mesh: string; source: string }> | undefined {
  const receipt = receipts.get(canvas);
  if (!receipt || receipt.surface !== surface || receipt.revision !== revision || receipt.pending || !canvas.isConnected || !surface.isConnected || surface.dataset.worldGeometryRevision !== receipt.revision || canvas.dataset.worldGeometryRevision !== receipt.revision || (instance.length + mesh.length) * 2 > MAX_DRAW_SOURCE_BYTES) return undefined;
  const source = receipt.sources.get(JSON.stringify([instance, mesh]))?.source;
  return source === undefined ? undefined : { revision: receipt.revision, instance, mesh, source };
}

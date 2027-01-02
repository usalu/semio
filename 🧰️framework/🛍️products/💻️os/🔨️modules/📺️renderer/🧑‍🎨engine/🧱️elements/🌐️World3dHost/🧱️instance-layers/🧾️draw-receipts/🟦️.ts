/** 🧾️ Batches actual draw receipts for one committed scene revision. */
type DrawSource = { mesh: string; source: string; bytes: number; committedRevision?: string };
type Receipt = { surface: HTMLElement; revision: string; ids: Set<string>; pending: boolean; glbDrawn: boolean; glbPublished: boolean; instance: string; mesh: string; vertices: number; sources: Map<string, DrawSource>; sourceBytes: number };
const MAX_DRAW_SOURCES = 1024;
const MAX_DRAW_SOURCE_BYTES = 1024 * 1024;
const receipts = new WeakMap<HTMLCanvasElement, Receipt>();
type GlbDrawTarget = Readonly<{ surface: HTMLElement; revision: string; instance: string; mesh: string; source: string; committedRevision?: string }>;
export type WorldGlbDrawReceiptV1 = Readonly<{ revision: string; instance: string; mesh: string; source: string; committedRevision?: string; vertices: number }>;
type GlbDrawWatch = { target: GlbDrawTarget; complete: (receipt: WorldGlbDrawReceiptV1) => void; queued: boolean; drawn?: WorldGlbDrawReceiptV1 };
const glbDrawWatches = new WeakMap<HTMLCanvasElement, GlbDrawWatch>();
const glbDrawListeners = new WeakMap<HTMLCanvasElement, Set<() => void>>();

function currentDrawSurface(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string): boolean {
  return canvas.isConnected && surface.isConnected && surface.dataset.worldGeometryRevision === revision &&
    canvas.closest("[data-meshes-json]") === surface;
}
function retireWorldDrawDiagnostics(canvas: HTMLCanvasElement): void {
  receipts.delete(canvas);
  delete canvas.dataset.worldGeometryRevision;
  delete canvas.dataset.worldGeometryDrawnIds;
  delete canvas.dataset.worldGeometryDrawn;
  delete canvas.dataset.worldGeometryMesh;
  delete canvas.dataset.worldGeometryVertices;
}

/** 🧹️ Retires draw ownership when the mounted canvas loses or replaces its renderer context. */
export function retireWorldDrawV1(canvas: HTMLCanvasElement): void {
  glbDrawWatches.delete(canvas);
  retireWorldDrawDiagnostics(canvas);
}

/** 🎯️ Owns one future, exact GLB draw on the live canvas and discards any superseded watch. */
export function watchWorldGlbDrawV1(canvas: HTMLCanvasElement, target: GlbDrawTarget, complete: (receipt: WorldGlbDrawReceiptV1) => void): () => void {
  if (!target.instance || !target.mesh || !target.source || !currentDrawSurface(canvas, target.surface, target.revision) ||
      (target.committedRevision !== undefined && (target.committedRevision.length !== 64 || !/^[0-9a-f]{64}$/u.test(target.committedRevision)))) return () => {};
  const watch: GlbDrawWatch = { target: { ...target }, complete, queued: false };
  glbDrawWatches.set(canvas, watch);
  return () => { if (glbDrawWatches.get(canvas) === watch) glbDrawWatches.delete(canvas); };
}

/** 📍️ Allows an already-reported instance to publish a subsequent frame to its exact watcher. */
export function needsWorldGlbDrawV1(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, instance: string): boolean {
  const target = glbDrawWatches.get(canvas)?.target;
  return target?.surface === surface && target.revision === revision && target.instance === instance;
}

function observeWorldGlbDraw(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, instance: string, mesh: string, vertices: number, source: string | undefined, committedRevision: string | undefined): void {
  const watch = glbDrawWatches.get(canvas);
  if (!watch || watch.target.surface !== surface || watch.target.revision !== revision || watch.target.instance !== instance) return;
  if (source !== watch.target.source || mesh !== watch.target.mesh ||
      (watch.target.committedRevision !== undefined && watch.target.committedRevision !== committedRevision)) {
    watch.drawn = undefined;
    return;
  }
  watch.drawn = { revision, instance, mesh, source, vertices, ...(committedRevision === undefined ? {} : { committedRevision }) };
  if (watch.queued) return;
  watch.queued = true;
  queueMicrotask(() => {
    watch.queued = false;
    if (glbDrawWatches.get(canvas) !== watch) return;
    if (!currentDrawSurface(canvas, surface, revision)) { glbDrawWatches.delete(canvas); return; }
    const drawn = watch.drawn;
    if (!drawn) return;
    glbDrawWatches.delete(canvas);
    try { watch.complete(drawn); } catch (error) { console.warn("[world] draw observer failed", error); }
  });
}

export function recordWorldDraw(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, visualCurrent: boolean, id: string, instance: string, mesh: string, vertices: number, source?: string, committedRevision?: string, alreadyReported = false): void {
  if (!visualCurrent || !revision || vertices <= 0 || !currentDrawSurface(canvas, surface, revision)) return;
  observeWorldGlbDraw(canvas, surface, revision, instance, mesh, vertices, source, committedRevision);
  if (alreadyReported) return;
  let receipt = receipts.get(canvas);
  if (!receipt || receipt.revision !== revision || receipt.surface !== surface) {
    receipt = { surface, revision, ids: new Set(), pending: false, glbDrawn: false, glbPublished: false, instance, mesh, vertices, sources: new Map(), sourceBytes: 0 };
    receipts.set(canvas, receipt);
  }
  receipt.ids.add(id); receipt.instance = instance; receipt.mesh = mesh; receipt.vertices = vertices;
  const prior = receipt.sources.get(instance);
  if (prior !== undefined) {
    receipt.sourceBytes -= prior.bytes;
    receipt.sources.delete(instance);
  }
  if (source) receipt.glbDrawn = true;
  const validRevision = typeof committedRevision === "string" && committedRevision.length === 64 && /^[0-9a-f]{64}$/u.test(committedRevision) ? committedRevision : undefined;
  const bytes = 2 * (instance.length + mesh.length + (source?.length ?? 0) + (validRevision?.length ?? 0));
  if (source && bytes <= MAX_DRAW_SOURCE_BYTES) {
    while (receipt.sources.size >= MAX_DRAW_SOURCES || receipt.sourceBytes + bytes > MAX_DRAW_SOURCE_BYTES) {
      const oldest = receipt.sources.keys().next().value!;
      const discarded = receipt.sources.get(oldest)!;
      receipt.sourceBytes -= discarded.bytes;
      receipt.sources.delete(oldest);
    }
    receipt.sources.set(instance, { mesh, source, bytes, committedRevision: validRevision });
    receipt.sourceBytes += bytes;
  }
  if (receipt.pending) return;
  receipt.pending = true;
  const batch = receipt;
  queueMicrotask(() => {
    batch.pending = false;
    if (receipts.get(canvas) !== batch) return;
    if (!currentDrawSurface(canvas, surface, revision)) { retireWorldDrawDiagnostics(canvas); return; }
    canvas.dataset.worldGeometryRevision = revision;
    canvas.dataset.worldGeometryDrawnIds = JSON.stringify([...batch.ids]);
    canvas.dataset.worldGeometryDrawn = batch.instance;
    canvas.dataset.worldGeometryMesh = batch.mesh;
    canvas.dataset.worldGeometryVertices = String(batch.vertices);
    if (!batch.glbDrawn || batch.glbPublished) return;
    batch.glbPublished = true;
    const listeners = glbDrawListeners.get(canvas);
    if (!listeners) return;
    for (const listener of [...listeners]) {
      if (receipts.get(canvas) !== batch || !currentDrawSurface(canvas, surface, revision)) break;
      if (!listeners.has(listener)) continue;
      try { listener(); } catch (error) { console.warn("[world] draw observer failed", error); }
    }
  });
}

/** 🪪️ Reads a bounded, revision-current instance draw without copying its source into the DOM. */
export function readWorldDrawSourceV1(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string, instance: string, mesh: string, expectedCommittedRevision?: string): Readonly<{ revision: string; instance: string; mesh: string; source: string; committedRevision?: string }> | undefined {
  const receipt = receipts.get(canvas);
  if (!receipt || receipt.surface !== surface || receipt.revision !== revision) return undefined;
  if (!currentDrawSurface(canvas, surface, revision)) { retireWorldDrawDiagnostics(canvas); return undefined; }
  if (receipt.pending || canvas.dataset.worldGeometryRevision !== revision) return undefined;
  const drawn = receipt.sources.get(instance);
  if (!drawn || drawn.mesh !== mesh || (expectedCommittedRevision !== undefined && drawn.committedRevision !== expectedCommittedRevision)) return undefined;
  return { revision, instance, mesh, source: drawn.source, ...(drawn.committedRevision === undefined ? {} : { committedRevision: drawn.committedRevision }) };
}


/** 🖼️ Checks whether a GLB has actually drawn on this canvas for the current World surface. */
export function hasWorldGlbDrawV1(canvas: HTMLCanvasElement, surface: HTMLElement, revision: string): boolean {
  const receipt = receipts.get(canvas);
  if (!receipt || receipt.surface !== surface || receipt.revision !== revision) return false;
  if (!currentDrawSurface(canvas, surface, revision)) { retireWorldDrawDiagnostics(canvas); return false; }
  return receipt.glbPublished;
}

/** 👂️ Announces the first published GLB draw for each live scene revision on this canvas. */
export function subscribeWorldGlbDrawV1(canvas: HTMLCanvasElement, listener: () => void): () => void {
  const listeners = glbDrawListeners.get(canvas) ?? new Set<() => void>();
  const notify = () => listener();
  listeners.add(notify);
  glbDrawListeners.set(canvas, listeners);
  return () => {
    listeners.delete(notify);
    if (listeners.size === 0 && glbDrawListeners.get(canvas) === listeners) glbDrawListeners.delete(canvas);
  };
}

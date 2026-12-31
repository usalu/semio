import schema from "./🧬️schema/🔣️.json";

export const MAX_EXACT_CUTTERS = schema.properties.cutters.maxItems;

/** 🪚️ Exact input bytes and placements in the stock's coordinate system. */
export interface ExactCutWorkerRequest {
  readonly stock: Uint8Array;
  readonly cutters: readonly { readonly bytes: Uint8Array; readonly relativeTransform: Float64Array }[];
  readonly tolerance: number;
}
/** 🧾️ Identity of the live native solid that supplied this preview and its role proof. */
export interface ExactPreviewCertificate {
  readonly family: "bore" | "orthogonal";
  readonly solidLabel: string;
  readonly cutterCount: number;
}

export interface ExactPreviewLabel {
  readonly id: number;
  readonly label: string;
}

/** 🧊️ An owned preview; no native handles cross the worker boundary. */
export interface ExactCutWorkerResult {
  readonly positions: Float32Array; readonly normals: Float32Array; readonly indices: Uint32Array;
  readonly faceIds: Uint32Array; readonly triangleSources: Uint8Array;
  readonly edgePositions: Float32Array; readonly edgeIds: Uint32Array; readonly edgeSeams: Uint8Array;
  readonly vertexIds: Uint32Array;
  readonly edgeSources?: Uint8Array;
  readonly edgeFeatures?: Uint8Array;
  readonly certificate: ExactPreviewCertificate;
  readonly labels: { readonly faces: readonly ExactPreviewLabel[]; readonly edges: readonly ExactPreviewLabel[] };
}
/** 📈️ A bounded pipeline stage and optional native job progress. */
export interface ExactCutProgress { readonly stage: "initialize" | "import" | "placement" | "difference" | "preview" | "retire"; readonly cutter?: number; readonly phase?: string; readonly turns?: number; readonly completed?: number; readonly total?: number; }
export interface ExactCutOptions { readonly signal?: AbortSignal; readonly onProgress?: (progress: ExactCutProgress) => void; }
export interface ExactWorkerEndpoint {
  postMessage(message: unknown, transfer: Transferable[]): void;
  addEventListener(type: "message", listener: (event: MessageEvent) => void): void;
  addEventListener(type: "error" | "messageerror", listener: (event: Event) => void): void;
  removeEventListener(type: "message", listener: (event: MessageEvent) => void): void;
  removeEventListener(type: "error" | "messageerror", listener: (event: Event) => void): void;
  start?(): void;
  terminate?(): void;
  close?(): void;
}
export type ExactWorkerCommand = { readonly kind: "run"; readonly id: number; readonly request: ExactCutWorkerRequest } | { readonly kind: "cancel"; readonly id: number } | { readonly kind: "close" };
export type ExactWorkerReply = { readonly kind: "ready"; readonly id: number } | { readonly kind: "progress"; readonly id: number; readonly progress: ExactCutProgress } | { readonly kind: "result"; readonly id: number; readonly result: ExactCutWorkerResult } | { readonly kind: "error"; readonly id: number; readonly error: string } | { readonly kind: "closed" };

/** 📏️ Rejects unbounded or malformed inputs before any transfer or native admission. */
export function validateExactCutRequest(request: ExactCutWorkerRequest): void {
  const bytes = (value: Uint8Array) => value instanceof Uint8Array && value.byteLength >= schema.$defs.bytes.minItems && value.byteLength <= schema.$defs.bytes.maxItems;
  if (!request || !bytes(request.stock) || !Array.isArray(request.cutters) || request.cutters.length > MAX_EXACT_CUTTERS || !Number.isFinite(request.tolerance) || request.tolerance <= 0) throw new Error("geometry.exact-worker-request");
  for (const cutter of request.cutters) {
    if (!cutter || !bytes(cutter.bytes) || !(cutter.relativeTransform instanceof Float64Array) || cutter.relativeTransform.length !== schema.properties.cutters.items.properties.relativeTransform.minItems || !cutter.relativeTransform.every(Number.isFinite)) throw new Error("geometry.exact-worker-request");
  }
}

/** 🏷️ Checks a persistent unsigned nonzero native topology label without narrowing it to a JS number. */
export function isExactPreviewLabel(value: unknown): value is string {
  return typeof value === "string" && /^[1-9][0-9]{0,19}$/.test(value) && (value.length < 20 || value <= "18446744073709551615");
}

/** 🔐️ Ensures each used ordinal has one persistent label in its own topology domain. */
export function validateExactPreviewIdentity({ certificate, labels, faceIds, triangleSources, edgeIds, edgeSeams, edgeSources, edgeFeatures }: ExactCutWorkerResult, expectedCutterCount?: number): void {
  if (!certificate || (certificate.family !== "bore" && certificate.family !== "orthogonal")
    || !isExactPreviewLabel(certificate.solidLabel) || !Number.isInteger(certificate.cutterCount)
    || certificate.cutterCount < 1 || certificate.cutterCount > MAX_EXACT_CUTTERS
    || (expectedCutterCount !== undefined && certificate.cutterCount !== expectedCutterCount)
    || (certificate.family === "bore" && certificate.cutterCount !== 1)
    || (certificate.family === "orthogonal" && edgeSeams.some(Boolean))) {
    throw new Error("geometry.exact-preview-certificate");
  }
  const consistent = (ids: Uint32Array, sources: Uint8Array, error: string, features?: Uint8Array) => {
    if (!(sources instanceof Uint8Array) || sources.length !== ids.length) throw new Error(error);
    const proof = new Map<number, number>();
    for (const [at, id] of ids.entries()) {
      const source = sources[at]!, feature = features?.[at] ?? 0;
      const flags = source * 2 + feature;
      const known = proof.get(id);
      if (source > certificate.cutterCount || feature > 1 || (known !== undefined && known !== flags)) throw new Error(error);
      proof.set(id, flags);
    }
  };
  consistent(faceIds, triangleSources, "geometry.exact-preview-faces");
  if (certificate.family === "orthogonal") {
    if (!edgeSources || !(edgeFeatures instanceof Uint8Array) || edgeFeatures.length !== edgeIds.length) throw new Error("geometry.exact-preview-edges");
    consistent(edgeIds, edgeSources, "geometry.exact-preview-edges", edgeFeatures);
    const exposed = new Set(triangleSources);
    if (edgeSources.some(source => !exposed.has(source))) throw new Error("geometry.exact-preview-edges");
  } else if (edgeSources !== undefined || edgeFeatures !== undefined) {
    throw new Error("geometry.exact-preview-edges");
  }
  const checkLabels = (entries: readonly ExactPreviewLabel[], ids: Uint32Array) => {
    const remaining = new Set(ids);
    if (!Array.isArray(entries) || entries.length !== remaining.size) throw new Error("geometry.exact-preview-labels");
    const used = new Set<string>();
    for (const entry of entries) {
      if (!entry || !remaining.delete(entry.id) || !isExactPreviewLabel(entry.label) || used.has(entry.label)) {
        throw new Error("geometry.exact-preview-labels");
      }
      used.add(entry.label);
    }
  };
  if (!labels) throw new Error("geometry.exact-preview-labels");
  checkLabels(labels.faces, faceIds);
  checkLabels(labels.edges, edgeIds);
}

/** 👷️ Creates one isolated worker client; input buffers are copied before transfer. */
export function createExactSolidWorkerPort(factory: () => ExactWorkerEndpoint, configuration: { readonly startupTimeoutMs?: number; readonly idleTimeoutMs?: number; readonly shutdownTimeoutMs?: number } = {}) {
  const timeout = configuration.shutdownTimeoutMs ?? 5000, startupTimeout = configuration.startupTimeoutMs ?? 30000;
  const idleTimeout = configuration.idleTimeoutMs ?? 90000;
  if ([startupTimeout, idleTimeout, timeout].some(value => !Number.isFinite(value) || value <= 0)) throw new RangeError("geometry.exact-worker-timeout");
  const worker = factory();
  type Pending = { id: number; request: ExactCutWorkerRequest; transfer: Transferable[]; resolve: (value: ExactCutWorkerResult) => void; reject: (error: Error) => void; progress?: (value: ExactCutProgress) => void; callbackError?: Error; ready: boolean; cancelled: boolean; cleanup: () => void };
  let next = 0, closed = false, closing: Promise<void> | undefined, broken: Error | undefined;
  let active: Pending | undefined, timer: ReturnType<typeof setTimeout> | undefined, startupTimer: ReturnType<typeof setTimeout> | undefined;
  let stallTimer: ReturnType<typeof setTimeout> | undefined;
  let finishClose: (() => void) | undefined;
  const queue: Pending[] = [];
  const clearDeadline = () => { if (timer !== undefined) clearTimeout(timer); timer = undefined; };
  const clearStartup = () => { if (startupTimer !== undefined) clearTimeout(startupTimer); startupTimer = undefined; };
  const clearStall = () => { if (stallTimer !== undefined) clearTimeout(stallTimer); stallTimer = undefined; };
  const release = () => { clearStartup(); clearStall(); clearDeadline(); worker.removeEventListener("message", listener); worker.removeEventListener("error", fault); worker.removeEventListener("messageerror", fault); worker.terminate?.(); worker.close?.(); };
  const fail = (error: Error) => {
    if (broken) return;
    broken = error; closed = true; clearStartup(); clearStall(); clearDeadline();
    if (active) { const pending = active; active = undefined; pending.cleanup(); pending.reject(pending.callbackError ?? (pending.cancelled ? new Error("geometry.exact-solid-cancelled") : error)); }
    for (const pending of queue.splice(0)) { pending.cleanup(); pending.reject(error); }
    if (finishClose) finishClose(); else release();
  };
  const fault = (event: Event) => fail(new Error("message" in event && typeof event.message === "string" && event.message ? event.message : "geometry.exact-worker-transport"));
  const renewStall = () => {
    clearStall();
    if (!closed && active?.ready && !active.cancelled && !active.callbackError) {
      stallTimer = setTimeout(() => fail(new Error("geometry.exact-worker-stalled")), idleTimeout);
    }
  };
  const deadline = (error: Error) => { if (timer === undefined) timer = setTimeout(() => fail(error), timeout); };
  const post = (message: ExactWorkerCommand, transfer: Transferable[] = []) => {
    try { worker.postMessage(message, transfer); }
    catch (error) { fail(error instanceof Error ? error : new Error(String(error))); }
  };
  const pump = () => {
    if (closed || active || !queue.length) return;
    active = queue.shift()!;
    startupTimer = setTimeout(() => fail(new Error("geometry.exact-worker-startup-timeout")), startupTimeout);
    post({ kind: "run", id: active.id, request: active.request }, active.transfer);
  };
  const listener = (event: MessageEvent) => {
    const reply = event.data as ExactWorkerReply;
    if (reply?.kind === "closed") {
      if (!finishClose) { fail(new Error("geometry.exact-worker-closed")); return; }
      if (active) { const pending = active; active = undefined; pending.cleanup(); pending.reject(pending.callbackError ?? new Error("geometry.exact-worker-closed")); }
      finishClose?.(); return;
    }
    if (!active || reply?.id !== active.id) return;
    if (reply.kind === "ready") { active.ready = true; clearStartup(); renewStall(); return; }
    if (reply.kind === "progress") {
      renewStall();
      try { active.progress?.(reply.progress); }
      catch (error) {
        active.callbackError = error instanceof Error ? error : new Error(String(error));
        clearStartup(); clearStall(); deadline(active.callbackError); post({ kind: "cancel", id: active.id });
      }
      return;
    }
    if (reply.kind !== "result" && reply.kind !== "error") return;
    if (reply.kind === "error" && !active.ready) { fail(new Error(reply.error)); return; }
    const pending = active; active = undefined; pending.cleanup(); clearStartup(); clearStall();
    if (!closed) clearDeadline();
    if (pending.callbackError) pending.reject(pending.callbackError);
    else if (pending.cancelled) pending.reject(new Error("geometry.exact-solid-cancelled"));
    else if (reply.kind === "result") pending.resolve(reply.result); else pending.reject(new Error(reply.error));
    pump();
  };
  worker.addEventListener("message", listener); worker.addEventListener("error", fault); worker.addEventListener("messageerror", fault); worker.start?.();
  return {
    get closed(): boolean { return closed; },
    render(request: ExactCutWorkerRequest, options: ExactCutOptions = {}): Promise<ExactCutWorkerResult> {
      if (closed) return Promise.reject(broken ?? new Error("geometry.exact-worker-closed"));
      if (queue.length >= 8) return Promise.reject(new Error("geometry.exact-worker-queue-full"));
      try { validateExactCutRequest(request); } catch (error) { return Promise.reject(error); }
      if (options.signal?.aborted) return Promise.reject(new Error("geometry.exact-solid-cancelled"));
      const stock = new Uint8Array(request.stock);
      const cutters = request.cutters.map(cutter => ({
        bytes: new Uint8Array(cutter.bytes),
        relativeTransform: new Float64Array(cutter.relativeTransform),
      }));
      const copy: ExactCutWorkerRequest = { stock, cutters, tolerance: request.tolerance };
      const transfer = [stock.buffer, ...cutters.flatMap(cutter => [cutter.bytes.buffer, cutter.relativeTransform.buffer])];
      const id = ++next;
      return new Promise((resolve, reject) => {
        const cancelled = new Error("geometry.exact-solid-cancelled");
        const cancel = () => {
          if (active?.id === id) { active.cancelled = true; clearStartup(); clearStall(); deadline(cancelled); post({ kind: "cancel", id }); return; }
          const index = queue.findIndex(pending => pending.id === id);
          if (index >= 0) { const [pending] = queue.splice(index, 1); pending.cleanup(); pending.reject(cancelled); }
        };
        options.signal?.addEventListener("abort", cancel, { once: true });
        queue.push({ id, request: copy, transfer, resolve, reject, ready: false, cancelled: false, progress: options.onProgress, cleanup: () => options.signal?.removeEventListener("abort", cancel) });
        pump();
      });
    },
    close(): Promise<void> {
      if (closing) return closing;
      closed = true; clearStartup(); clearStall();
      for (const pending of queue.splice(0)) { pending.cleanup(); pending.reject(new Error("geometry.exact-worker-closed")); }
      if (broken) return Promise.resolve();
      closing = new Promise(resolve => {
        finishClose = () => { finishClose = undefined; release(); resolve(); };
        deadline(new Error("geometry.exact-worker-closed"));
        post({ kind: "close" });
      });
      return closing;
    },
  };
}

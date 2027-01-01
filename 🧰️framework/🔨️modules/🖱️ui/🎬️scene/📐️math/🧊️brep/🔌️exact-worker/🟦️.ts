import schema from "./🧬️schema/🔣️.json";
import { isBrepSourceCarrier } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts";

export const MAX_EXACT_CUTTERS = schema.properties.cutters.maxItems;
export const MAX_EXACT_PREVIEW_SCALARS = schema.$defs.floats.maxItems;
export const MAX_EXACT_PREVIEW_LABELS = schema.$defs.result.properties.labels.properties.edges.maxItems;
export const MAX_EXACT_SOURCE_BYTES = schema.$defs.sourceBytes.maxItems;
export const MAX_EXACT_SOURCE_PACK_BYTES = schema.$defs.sourcePackBytes.const;
export const MAX_EXACT_PAIRED_SOURCE_BYTES = schema.$defs.pairedSourceBudget.const;

/** 📦️ Checks the bounded SBRP envelope admitted to paired native intake. */
export function isExactPairedSource(value: unknown): value is Uint8Array {
  if (!(value instanceof Uint8Array) || !(value.buffer instanceof ArrayBuffer) ||
    value.byteLength < schema.$defs.sourceBytes.minItems || value.byteLength > MAX_EXACT_SOURCE_BYTES) return false;
  try {
    return isBrepSourceCarrier(value) && new DataView(value.buffer, value.byteOffset, value.byteLength).getUint32(9, true) <= MAX_EXACT_SOURCE_PACK_BYTES;
  } catch { return false; }
}

/** 🪚️ Exact GLB or topology operands and placements in the stock's coordinate system. */
export interface ExactCutWorkerRequest {
  readonly stock: Uint8Array;
  readonly stockFormat?: "topology";
  readonly stockSource?: Uint8Array;
  readonly cutters: readonly { readonly bytes: Uint8Array; readonly relativeTransform: Float64Array; readonly format?: "topology"; readonly source?: Uint8Array }[];
  readonly tolerance: number;
}
/** 🧬️ A separation proof can admit original topology bytes directly in an operand's local frame. */
export type ExactSeparationWorkerRequest = ExactCutWorkerRequest;
/** 🧾️ Identity of the live native solid that supplied this preview and its role proof. */
export interface ExactPreviewCertificate {
  readonly family: "bore" | "multi-bore" | "orthogonal" | "sphere";
  readonly solidLabel: string;
  readonly cutterCount: number;
}

export interface ExactPreviewLabel {
  readonly id: number;
  readonly label: string;
}

/** ⭕️ Physical intersection circle in the stock's native frame, keyed by its sampled edge ordinal. */
export interface ExactSphereRim {
  readonly edgeId: number;
  readonly center: readonly [number, number, number];
  readonly normal: readonly [number, number, number];
  readonly radius: number;
}

/** 🧊️ An owned preview; no native handles cross the worker boundary. */
export interface ExactCutWorkerResult {
  readonly positions: Float32Array; readonly normals: Float32Array; readonly indices: Uint32Array;
  readonly faceIds: Uint32Array; readonly triangleSources: Uint8Array;
  readonly edgePositions: Float32Array; readonly edgeIds: Uint32Array; readonly edgeSeams: Uint8Array;
  readonly vertexIds: Uint32Array;
  readonly edgeSources?: Uint8Array;
  readonly edgeFeatures?: Uint8Array;
  readonly sphereRim?: ExactSphereRim;
  readonly certificate: ExactPreviewCertificate;
  readonly labels: { readonly faces: readonly ExactPreviewLabel[]; readonly edges: readonly ExactPreviewLabel[] };
}
/** 📈️ A bounded pipeline stage and optional native job progress. */
export interface ExactCutProgress { readonly stage: "initialize" | "import" | "placement" | "separation" | "difference" | "preview" | "retire"; readonly cutter?: number; readonly phase?: string; readonly turns?: number; readonly completed?: number; readonly total?: number; }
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
type ExactWorkerOperation = "run" | "separation";
export type ExactWorkerCommand = { readonly kind: "run"; readonly id: number; readonly request: ExactCutWorkerRequest } | { readonly kind: "separation"; readonly id: number; readonly request: ExactSeparationWorkerRequest } | { readonly kind: "cancel"; readonly id: number } | { readonly kind: "close" };
type ExactWorkerSuccess = { readonly kind: "result"; readonly id: number; readonly result: ExactCutWorkerResult } | { readonly kind: "separation"; readonly id: number; readonly disjoint: boolean };
export type ExactWorkerReply = { readonly kind: "ready"; readonly id: number } | { readonly kind: "progress"; readonly id: number; readonly progress: ExactCutProgress } | ExactWorkerSuccess | { readonly kind: "error"; readonly id: number; readonly error: string } | { readonly kind: "closed" };

/** 📏️ Rejects unbounded or malformed inputs before any transfer or native admission. */
export function validateExactCutRequest(request: ExactCutWorkerRequest): void {
  validateOperands(request);
}

/** 🔬️ Bounds mixed exact GLB and canonical topology operands before transfer or native decoding. */
export function validateExactSeparationRequest(request: ExactSeparationWorkerRequest): void {
  validateOperands(request);
}

function validateOperands(request: ExactCutWorkerRequest): void {
  let pairedBytes = 0;
  const paired = (value: Uint8Array | undefined, format: unknown) => {
    if (value === undefined) return true;
    if (format !== "topology" || !isExactPairedSource(value)) return false;
    pairedBytes += value.byteLength;
    return pairedBytes <= MAX_EXACT_PAIRED_SOURCE_BYTES;
  };
  const bytes = (value: Uint8Array, format: unknown) => {
    if (format !== undefined && format !== "topology") return false;
    const bounds = format === "topology" ? schema.$defs.topologyBytes : schema.$defs.bytes;
    return value instanceof Uint8Array && value.byteLength >= bounds.minItems && value.byteLength <= bounds.maxItems;
  };
  if (!request || !bytes(request.stock, request.stockFormat) || !paired(request.stockSource, request.stockFormat) || !Array.isArray(request.cutters) || request.cutters.length < schema.properties.cutters.minItems || request.cutters.length > MAX_EXACT_CUTTERS || !Number.isFinite(request.tolerance) || request.tolerance <= 0) throw new Error("geometry.exact-worker-request");
  for (const cutter of request.cutters) {
    if (!cutter || !bytes(cutter.bytes, cutter.format) || !paired(cutter.source, cutter.format) || !(cutter.relativeTransform instanceof Float64Array) || cutter.relativeTransform.length !== schema.properties.cutters.items.properties.relativeTransform.minItems || !cutter.relativeTransform.every(Number.isFinite)) throw new Error("geometry.exact-worker-request");
  }
}

/** 🏷️ Checks a persistent unsigned nonzero native topology label without narrowing it to a JS number. */
export function isExactPreviewLabel(value: unknown): value is string {
  return typeof value === "string" && /^[1-9][0-9]{0,19}$/.test(value) && (value.length < 20 || value <= "18446744073709551615");
}

/** 🔐️ Ensures each used ordinal has one persistent label in its own topology domain. */
export function validateExactPreviewIdentity({ certificate, labels, faceIds, triangleSources, edgeIds, edgeSeams, edgeSources, edgeFeatures, sphereRim }: ExactCutWorkerResult, expectedCutterCount?: number): void {
  if (faceIds.length > schema.$defs.result.properties.triangleSources.maxItems
    || edgeIds.length > schema.$defs.flags.maxItems || edgeSeams.length > schema.$defs.flags.maxItems
    || (labels && (labels.faces?.length > MAX_EXACT_PREVIEW_LABELS || labels.edges?.length > MAX_EXACT_PREVIEW_LABELS))) {
    throw new Error("geometry.exact-preview-size");
  }
  if (!certificate || (certificate.family !== "bore" && certificate.family !== "multi-bore" && certificate.family !== "orthogonal" && certificate.family !== "sphere")
    || !isExactPreviewLabel(certificate.solidLabel) || !Number.isInteger(certificate.cutterCount)
    || certificate.cutterCount < 1 || certificate.cutterCount > MAX_EXACT_CUTTERS
    || (expectedCutterCount !== undefined && certificate.cutterCount !== expectedCutterCount)
    || ((certificate.family === "bore" || certificate.family === "sphere") && certificate.cutterCount !== 1)
    || (certificate.family === "multi-bore" && certificate.cutterCount < 2)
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
    return proof;
  };
  const faceRoles = consistent(faceIds, triangleSources, "geometry.exact-preview-faces");
  if (certificate.family === "sphere") {
    const vector = (coordinates: unknown): coordinates is readonly [number, number, number] =>
      Array.isArray(coordinates) && coordinates.length === 3 && Array.from(coordinates).every(Number.isFinite);
    if (!sphereRim || !Number.isInteger(sphereRim.edgeId) || !vector(sphereRim.center) || !vector(sphereRim.normal)
      || Math.abs(Math.hypot(...sphereRim.normal) - 1) > 1e-10 || !Number.isFinite(sphereRim.radius) || sphereRim.radius <= 0
      || faceRoles.size !== 2 || new Set(faceRoles.values()).size !== 2
      || !edgeIds.includes(sphereRim.edgeId) || edgeSeams.length !== edgeIds.length
      || edgeSeams.some((seam, index) => seam !== Number(edgeIds[index] !== sphereRim.edgeId))) {
      throw new Error("geometry.exact-preview-sphere-rim");
    }
  } else if (sphereRim !== undefined) {
    throw new Error("geometry.exact-preview-sphere-rim");
  }
  if (certificate.family === "orthogonal" || certificate.family === "multi-bore") {
    if (!edgeSources || !(edgeFeatures instanceof Uint8Array) || edgeFeatures.length !== edgeIds.length) throw new Error("geometry.exact-preview-edges");
    const edgeRoles = consistent(edgeIds, edgeSources, "geometry.exact-preview-edges", edgeFeatures);
    const exposed = new Set(triangleSources);
    if (edgeSources.some(source => !exposed.has(source))) throw new Error("geometry.exact-preview-edges");
    if (certificate.family === "multi-bore") {
      if (!(edgeSeams instanceof Uint8Array) || edgeSeams.length !== edgeIds.length
        || edgeSeams.some((seam, at) => seam !== Number(edgeFeatures[at] === 0) || seam === 1 && edgeSources[at] === 0)) {
        throw new Error("geometry.exact-preview-edges");
      }
      const rims = new Map<number, number>();
      for (const flags of edgeRoles.values()) {
        const source = flags >> 1;
        if (source > 0 && (flags & 1) !== 0) rims.set(source, (rims.get(source) ?? 0) + 1);
      }
      for (let source = 1; source <= certificate.cutterCount; source++) {
        if (!exposed.has(source) || rims.get(source) !== 2) throw new Error("geometry.exact-preview-edges");
      }
    }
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
  type Pending = { kind: ExactWorkerOperation; id: number; request: ExactSeparationWorkerRequest; transfer: Transferable[]; receive: (reply: ExactWorkerSuccess) => void; reject: (error: Error) => void; progress?: (value: ExactCutProgress) => void; callbackError?: Error; ready: boolean; cancelled: boolean; cleanup: () => void };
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
    post({ kind: active.kind, id: active.id, request: active.request }, active.transfer);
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
    if (reply.kind !== "result" && reply.kind !== "separation" && reply.kind !== "error") return;
    if (reply.kind === "error" && !active.ready) { fail(new Error(reply.error)); return; }
    if (reply.kind === "separation" && (!active.ready || typeof reply.disjoint !== "boolean")) {
      fail(new Error("geometry.exact-worker-result")); return;
    }
    if (reply.kind !== "error" && reply.kind !== (active.kind === "run" ? "result" : "separation")) {
      fail(new Error("geometry.exact-worker-result")); return;
    }
    const pending = active; active = undefined; pending.cleanup(); clearStartup(); clearStall();
    if (!closed) clearDeadline();
    if (pending.callbackError) pending.reject(pending.callbackError);
    else if (pending.cancelled) pending.reject(new Error("geometry.exact-solid-cancelled"));
    else if (reply.kind === "error") pending.reject(new Error(reply.error)); else pending.receive(reply);
    pump();
  };
  worker.addEventListener("message", listener); worker.addEventListener("error", fault); worker.addEventListener("messageerror", fault); worker.start?.();
  const enqueue = <T>(kind: ExactWorkerOperation, request: ExactSeparationWorkerRequest, options: ExactCutOptions, interpret: (reply: ExactWorkerSuccess) => T | undefined): Promise<T> => {
    if (closed) return Promise.reject(broken ?? new Error("geometry.exact-worker-closed"));
    if (queue.length >= 8) return Promise.reject(new Error("geometry.exact-worker-queue-full"));
    try { validateOperands(request); } catch (error) { return Promise.reject(error); }
    if (options.signal?.aborted) return Promise.reject(new Error("geometry.exact-solid-cancelled"));
    const stock = new Uint8Array(request.stock);
    const stockSource = request.stockSource && new Uint8Array(request.stockSource);
    const cutters = request.cutters.map(cutter => ({
      ...(cutter.format === "topology" ? { format: cutter.format } : {}),
      ...(cutter.source === undefined ? {} : { source: new Uint8Array(cutter.source) }),
      bytes: new Uint8Array(cutter.bytes),
      relativeTransform: new Float64Array(cutter.relativeTransform),
    }));
    const copy: ExactSeparationWorkerRequest = { stock, cutters, tolerance: request.tolerance, ...(request.stockFormat === "topology" ? { stockFormat: request.stockFormat } : {}), ...(stockSource ? { stockSource } : {}) };
    const transfer = [stock.buffer, ...(stockSource ? [stockSource.buffer] : []), ...cutters.flatMap(cutter => [cutter.bytes.buffer, cutter.relativeTransform.buffer, ...(cutter.source ? [cutter.source.buffer] : [])])];
    const id = ++next;
    return new Promise((resolve, reject) => {
      const cancelled = new Error("geometry.exact-solid-cancelled");
      const cancel = () => {
        if (active?.id === id) { active.cancelled = true; clearStartup(); clearStall(); deadline(cancelled); post({ kind: "cancel", id }); return; }
        const index = queue.findIndex(pending => pending.id === id);
        if (index >= 0) { const [pending] = queue.splice(index, 1); pending.cleanup(); pending.reject(cancelled); }
      };
      options.signal?.addEventListener("abort", cancel, { once: true });
      queue.push({ kind, id, request: copy, transfer, receive: reply => {
        const value = interpret(reply);
        if (value === undefined) reject(new Error("geometry.exact-worker-result")); else resolve(value);
      }, reject, ready: false, cancelled: false, progress: options.onProgress, cleanup: () => options.signal?.removeEventListener("abort", cancel) });
      pump();
    });
  };
  return {
    get closed(): boolean { return closed; },
    render(request: ExactCutWorkerRequest, options: ExactCutOptions = {}): Promise<ExactCutWorkerResult> {
      return enqueue("run", request, options, reply => reply.kind === "result" ? reply.result : undefined);
    },
    proveSeparation(request: ExactSeparationWorkerRequest, options: ExactCutOptions = {}): Promise<boolean> {
      return enqueue("separation", request, options, reply => reply.kind === "separation" ? reply.disjoint : undefined);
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

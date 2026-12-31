import schema from "./🧬️schema/🔣️.json";

/** 🪚️ Exact input bytes and placements in the stock's coordinate system. */
export interface ExactCutWorkerRequest {
  readonly stock: Uint8Array;
  readonly cutters: readonly { readonly bytes: Uint8Array; readonly relativeTransform: Float64Array }[];
  readonly tolerance: number;
}
/** 🧊️ An owned preview; no native handles cross the worker boundary. */
export interface ExactCutWorkerResult {
  readonly positions: Float32Array; readonly normals: Float32Array; readonly indices: Uint32Array;
  readonly faceIds: Uint32Array; readonly triangleRoles: Uint8Array;
  readonly edgePositions: Float32Array; readonly edgeIds: Uint32Array; readonly edgeSeams: Uint8Array;
  readonly vertexIds: Uint32Array;
  readonly labels?: { readonly faces?: readonly string[]; readonly edges?: readonly string[] };
}
/** 📈️ A bounded pipeline stage and optional native job progress. */
export interface ExactCutProgress { readonly stage: "import" | "placement" | "difference" | "preview" | "retire"; readonly cutter?: number; readonly phase?: string; readonly turns?: number; readonly completed?: number; readonly total?: number; }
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
export type ExactWorkerReply = { readonly kind: "progress"; readonly id: number; readonly progress: ExactCutProgress } | { readonly kind: "result"; readonly id: number; readonly result: ExactCutWorkerResult } | { readonly kind: "error"; readonly id: number; readonly error: string } | { readonly kind: "closed" };

/** 📏️ Rejects unbounded or malformed inputs before any transfer or native admission. */
export function validateExactCutRequest(request: ExactCutWorkerRequest): void {
  const bytes = (value: Uint8Array) => value instanceof Uint8Array && value.byteLength >= schema.$defs.bytes.minItems && value.byteLength <= schema.$defs.bytes.maxItems;
  if (!request || !bytes(request.stock) || !Array.isArray(request.cutters) || request.cutters.length > schema.properties.cutters.maxItems || !Number.isFinite(request.tolerance) || request.tolerance <= 0) throw new Error("geometry.exact-worker-request");
  for (const cutter of request.cutters) {
    if (!cutter || !bytes(cutter.bytes) || !(cutter.relativeTransform instanceof Float64Array) || cutter.relativeTransform.length !== schema.properties.cutters.items.properties.relativeTransform.minItems || !cutter.relativeTransform.every(Number.isFinite)) throw new Error("geometry.exact-worker-request");
  }
}

/** 👷️ Creates one isolated worker client; input buffers are copied before transfer. */
export function createExactSolidWorkerPort(factory: () => ExactWorkerEndpoint) {
  const worker = factory();
  let next = 0, closed = false, closing: Promise<void> | undefined, broken: Error | undefined;
  let active: { id: number; resolve: (value: ExactCutWorkerResult) => void; reject: (error: Error) => void; progress?: (value: ExactCutProgress) => void; callbackError?: Error; cleanup: () => void } | undefined;
  let finishClose: (() => void) | undefined;
  const listener = (event: MessageEvent) => {
    const reply = event.data as ExactWorkerReply;
    if (reply?.kind === "closed") { finishClose?.(); return; }
    if (!active || reply?.id !== active.id) return;
    if (reply.kind === "progress") {
      try { active.progress?.(reply.progress); }
      catch (error) {
        active.callbackError = error instanceof Error ? error : new Error(String(error));
        try { worker.postMessage({ kind: "cancel", id: active.id } satisfies ExactWorkerCommand, []); }
        catch (transport) { fault({ message: transport instanceof Error ? transport.message : String(transport) } as unknown as Event); }
      }
      return;
    }
    if (reply.kind !== "result" && reply.kind !== "error") return;
    const pending = active; active = undefined; pending.cleanup();
    if (pending.callbackError) pending.reject(pending.callbackError);
    else if (reply.kind === "result") pending.resolve(reply.result); else pending.reject(new Error(reply.error));
  };
  const release = () => { worker.removeEventListener("message", listener); worker.removeEventListener("error", fault); worker.removeEventListener("messageerror", fault); worker.terminate?.(); worker.close?.(); };
  const fault = (event: Event) => {
    broken = new Error("message" in event && typeof event.message === "string" && event.message ? event.message : "geometry.exact-worker-transport");
    closed = true;
    if (active) { const pending = active; active = undefined; pending.cleanup(); pending.reject(broken); }
    if (finishClose) finishClose(); else release();
  };
  worker.addEventListener("message", listener); worker.addEventListener("error", fault); worker.addEventListener("messageerror", fault); worker.start?.();
  return {
    get closed(): boolean { return closed; },
    render(request: ExactCutWorkerRequest, options: ExactCutOptions = {}): Promise<ExactCutWorkerResult> {
      if (closed) return Promise.reject(broken ?? new Error("geometry.exact-worker-closed"));
      if (active) return Promise.reject(new Error("geometry.exact-worker-active"));
      try { validateExactCutRequest(request); } catch (error) { return Promise.reject(error); }
      if (options.signal?.aborted) return Promise.reject(new Error("geometry.exact-solid-cancelled"));
      const copy: ExactCutWorkerRequest = { stock: request.stock.slice(), tolerance: request.tolerance, cutters: request.cutters.map(cutter => ({ bytes: cutter.bytes.slice(), relativeTransform: cutter.relativeTransform.slice() })) };
      const transfer: Transferable[] = [copy.stock.buffer as ArrayBuffer, ...copy.cutters.flatMap(cutter => [cutter.bytes.buffer as ArrayBuffer, cutter.relativeTransform.buffer as ArrayBuffer])];
      const id = ++next;
      return new Promise((resolve, reject) => {
        const cancel = () => {
          try { worker.postMessage({ kind: "cancel", id } satisfies ExactWorkerCommand, []); }
          catch (error) { fault({ message: error instanceof Error ? error.message : String(error) } as unknown as Event); }
        };
        options.signal?.addEventListener("abort", cancel, { once: true });
        active = { id, resolve, reject, progress: options.onProgress, cleanup: () => options.signal?.removeEventListener("abort", cancel) };
        try { worker.postMessage({ kind: "run", id, request: copy } satisfies ExactWorkerCommand, transfer); }
        catch (error) { fault({ message: error instanceof Error ? error.message : String(error) } as unknown as Event); }
      });
    },
    close(): Promise<void> {
      if (closing) return closing;
      closed = true;
      if (broken) return Promise.resolve();
      closing = new Promise(resolve => {
        finishClose = () => { release(); resolve(); };
        try { worker.postMessage({ kind: "close" } satisfies ExactWorkerCommand, []); }
        catch (error) { fault({ message: error instanceof Error ? error.message : String(error) } as unknown as Event); }
      });
      return closing;
    },
  };
}

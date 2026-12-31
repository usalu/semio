import sessionSchema from "./🧬️schema/🔣️.json";

/** 🌐️ One CAD engine owns one concrete Rust geometry session and its bounded retirement cursor. */
export interface BrowserGeometrySession {
  brep_invoke(method: string, argumentsJson: string): string;
  begin_close(): void;
  close_step(maximumItems:number,maximumCopyBytes:number,maximumCapacityBytes:number,maximumReleaseBytes:number,maximumDepth:number):string;
  next_close_copy_byte_demand():number;
  next_close_capacity_byte_demand(copyBytes:number):number;
  next_close_release_byte_demand():number;
  next_close_depth_demand():number;
  cancel_close(): void;
  resume_close(): void;
  terminal_is_empty(): boolean;
  free(): void;
}
/** 🧬️ Requires the complete current browser session before adopting generated bindings. */
export function requireBrowserGeometrySessionV1(value:unknown):BrowserGeometrySession {
  if(!isBrowserGeometrySessionV1(value))throw Error("geometry.current-browser-binding-required: regenerate and qualify the complete session binding");
  return value;
}
function isBrowserGeometrySessionV1(value:unknown):value is BrowserGeometrySession {
  if(value===null||typeof value!=="object")return false;
  return ["brep_invoke","begin_close","close_step","next_close_copy_byte_demand","next_close_capacity_byte_demand","next_close_release_byte_demand","next_close_depth_demand","cancel_close","resume_close","terminal_is_empty","free"].every(name=>typeof Reflect.get(value,name)==="function");
}
export interface ExactSolidProgress { readonly phase: "working" | "retiring"; readonly turns: number; readonly completed?: number; readonly total?: number; }
export interface ExactSolidOptions { readonly signal?: AbortSignal; readonly onProgress?: (progress: ExactSolidProgress) => void; }
export interface ExactPreviewMesh {
  readonly positions: Float32Array; readonly normals: Float32Array; readonly indices: Uint32Array;
  readonly faceIds: Uint32Array; readonly triangleRoles: Uint8Array; readonly edgePositions: Float32Array;
  readonly edgeIds: Uint32Array; readonly edgeSeams: Uint8Array; readonly vertexIds: Uint32Array;
}
type ExactSolidRequest = { readonly kind: "difference"; readonly stock: string; readonly cutter: string }
  | { readonly kind: "placement"; readonly source: string; readonly affine: Float64Array };
export interface GeometryCloseReceipt { phase:"blocked" | "pending" | "complete"; items:number; copyBytes:number; capacityBytes:number; releaseBytes:number; }
export interface GeometryCloseOptions { maximumItems?:number; maximumCopyBytes?:number; maximumCapacityBytes?:number; maximumReleaseBytes?:number; maximumDepth?:number; cancelled?:() => boolean; onProgress?:(receipt:GeometryCloseReceipt) => void; }
async function initializeBindings() {
  const bindings = await import("@semio-tech/s-spatial-kernel-semio-session");
  await bindings.default();
  return bindings;
}
let initializedBindings:ReturnType<typeof initializeBindings> | undefined;
async function openSession(): Promise<BrowserGeometrySession> {
  const bindings = await (initializedBindings ??= initializeBindings());
  return requireBrowserGeometrySessionV1(new bindings.BrowserSession());
}
/** ⏱️ How long a close runs its bounded steps before it yields the thread, so a long retirement neither freezes the host nor pays a timer round trip per step. */
const CLOSE_SLICE_MILLISECONDS = 8;
const PREVIEW_CHUNK_SCALARS = 1024;
const MAX_PREVIEW_SCALARS = 8192;

function readPreviewStream<T extends Float32Array | Uint32Array>(read: (offset: number, count: number) => unknown, array: { new(length: number): T; readonly prototype: T }, check: () => void): T {
  const chunks: T[] = [];
  let length = 0;
  for (;;) {
    check();
    const chunk = read(length, PREVIEW_CHUNK_SCALARS);
    if (!(chunk instanceof array) || chunk.length > PREVIEW_CHUNK_SCALARS || length + chunk.length > MAX_PREVIEW_SCALARS) {
      throw new Error("geometry.exact-preview-stream");
    }
    chunks.push(chunk);
    length += chunk.length;
    if (chunk.length < PREVIEW_CHUNK_SCALARS) break;
  }
  const result = new array(length);
  let offset = 0;
  for (const chunk of chunks) { result.set(chunk, offset); offset += chunk.length; }
  return result;
}

export class SemioGeometrySession {
  private readonly session:Promise<BrowserGeometrySession>;
  private exactJob: { readonly stop: AbortController; readonly completion: Promise<unknown> } | undefined;
  constructor(factory:() => Promise<BrowserGeometrySession> = openSession) { this.session=factory(); }
  private readonly lifecycle: { closed:boolean; terminal:boolean; closing:Promise<void> | null } = { closed:false,terminal:false,closing:null };
  async invoke<T = unknown>(method: string, args: Record<string, unknown>): Promise<T> {
    const session = await this.session;
    if (this.lifecycle.closed) throw new Error("geometry.session-closed");
    const raw = JSON.parse(session.brep_invoke(method, JSON.stringify(args))) as { error?: string };
    if (raw.error) throw new Error(`semio.geometry.${method}: ${raw.error}`);
    return raw as T;
  }
  /** 📥️ Admits exact GLB bytes through the native owner and returns a session-local handle. */
  async importExactGlb(bytes: Uint8Array): Promise<string> {
    const { minimum, maximum } = sessionSchema.$defs.SemioExactGlbByteLengthV1;
    if (bytes.byteLength < minimum || bytes.byteLength > maximum) throw new Error("geometry.exact-glb-size");
    const session = await this.session;
    if (this.lifecycle.closed) throw new Error("geometry.session-closed");
    const importExact: unknown = Reflect.get(session, "import_exact_glb");
    if (typeof importExact !== "function") throw new Error("geometry.exact-glb-binding-required");
    try {
      const handle: unknown = importExact.call(session, bytes);
      if (typeof handle !== "string" || handle.length < sessionSchema.$defs.SemioExactSolidHandleV1.minLength) {
        throw new Error("geometry.exact-glb-handle");
      }
      return handle;
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  }
  /** 🪚️ Runs a certified difference under the same native owner and drains cancellation before returning. */
  exactDifference(stock: string, cutter: string, options: ExactSolidOptions = {}): Promise<string> {
    return this.startExactSolid({ kind: "difference", stock, cutter }, options);
  }
  /** 🧭️ Places a certified solid by a finite row-major affine transform, if the native proof survives it. */
  exactPlacement(source: string, affine: Float64Array, options: ExactSolidOptions = {}): Promise<string> {
    if (affine.length !== sessionSchema.$defs.SemioExactAffineV1.minItems || !affine.every(Number.isFinite)) {
      return Promise.reject(new Error("geometry.exact-affine"));
    }
    return this.startExactSolid({ kind: "placement", source, affine: affine.slice() }, options);
  }
  private startExactSolid(request: ExactSolidRequest, options: ExactSolidOptions): Promise<string> {
    return this.startExactWork(stop => this.runExactSolid(request, options, stop));
  }
  private startExactWork<T>(operation: (stop: AbortSignal) => Promise<T>): Promise<T> {
    if (this.lifecycle.closed) return Promise.reject(new Error("geometry.session-closed"));
    if (this.exactJob) return Promise.reject(new Error("geometry.exact-solid-active"));
    const stop = new AbortController();
    const completion = operation(stop.signal);
    this.exactJob = { stop, completion };
    const complete = () => { this.exactJob = undefined; };
    void completion.then(complete, complete);
    return completion;
  }
  private async runExactSolid(request: ExactSolidRequest, options: ExactSolidOptions, stop: AbortSignal): Promise<string> {
    const session = await this.session;
    const aborted = () => stop.aborted || options.signal?.aborted === true;
    if (aborted()) throw new Error("geometry.exact-solid-cancelled");
    const begin: unknown = Reflect.get(session, request.kind === "difference" ? "begin_exact_difference" : "begin_exact_placement");
    const step: unknown = Reflect.get(session, "step_exact_solid");
    const cancel: unknown = Reflect.get(session, "cancel_exact_solid");
    if (typeof begin !== "function" || typeof step !== "function" || typeof cancel !== "function") {
      throw new Error("geometry.exact-solid-binding-required");
    }
    let started = false, cancelling = false, terminal = false, turns = 0;
    const drain = async (cleanup: boolean): Promise<string | undefined> => {
      let sliceStart = performance.now();
      for (;;) {
        if ((cleanup || aborted()) && !cancelling) {
          cancel.call(session);
          cancelling = true;
        }
        const raw: unknown = step.call(session);
        if (typeof raw !== "string") throw new Error("geometry.exact-solid-receipt");
        const receipt = JSON.parse(raw) as { phase?: unknown; handle?: unknown } | null;
        const phase = receipt?.phase;
        if (phase === "cancelled") { terminal = true; return undefined; }
        if (phase === "ready" && typeof receipt?.handle === "string" && receipt.handle.length >= sessionSchema.$defs.SemioExactSolidHandleV1.minLength) {
          terminal = true;
          return receipt.handle;
        }
        if (phase !== "working" && phase !== "retiring") throw new Error("geometry.exact-solid-receipt");
        turns += 1;
        if (!cancelling) options.onProgress?.({ phase, turns });
        if (performance.now() - sliceStart >= CLOSE_SLICE_MILLISECONDS) {
          await new Promise<void>(resolve => setTimeout(resolve, 0));
          sliceStart = performance.now();
        }
      }
    };
    try {
      if (request.kind === "difference") begin.call(session, request.stock, request.cutter);
      else begin.call(session, request.source, request.affine);
      started = true;
      const handle = await drain(false);
      if (handle === undefined) throw new Error("geometry.exact-solid-cancelled");
      return handle;
    } catch (error) {
      if (started && !terminal) await drain(true);
      throw error instanceof Error ? error : new Error(String(error));
    }
  }
  /** 🖼️ Reads a certified result in bounded typed chunks and retires the native preview before resolving. */
  previewExact(handle: string, tolerance: number, options: ExactSolidOptions = {}): Promise<ExactPreviewMesh> {
    if (!(tolerance > 0) || !Number.isFinite(tolerance)) return Promise.reject(new Error("geometry.exact-preview-tolerance"));
    return this.startExactWork(stop => this.runExactPreview(handle, tolerance, options, stop));
  }
  private async runExactPreview(handle: string, tolerance: number, options: ExactSolidOptions, stop: AbortSignal): Promise<ExactPreviewMesh> {
    const session = await this.session;
    const check = () => {
      if (stop.aborted || options.signal?.aborted) throw new Error("geometry.exact-solid-cancelled");
    };
    const binding = (name: string) => {
      const method: unknown = Reflect.get(session, name);
      if (typeof method !== "function") throw new Error("geometry.exact-preview-binding-required");
      return (...args: unknown[]): unknown => method.apply(session, args);
    };
    const begin = binding("begin_exact_preview"), step = binding("step_exact_preview"), close = binding("close_exact_preview");
    const float = binding("exact_preview_floats"), index = binding("exact_preview_indices");
    const role = binding("exact_preview_face_role"), seam = binding("exact_preview_edge_seam");
    const drain = async (closing: boolean) => {
      let sliceStart = performance.now(), turns = 0;
      for (;;) {
        if (!closing) check();
        const raw = step();
        if (typeof raw !== "string") throw new Error("geometry.exact-preview-receipt");
        const receipt = JSON.parse(raw) as { phase?: unknown; completed?: unknown; total?: unknown } | null;
        if (receipt?.phase === (closing ? "closed" : "ready")) return;
        if (closing ? receipt?.phase !== "retiring" : receipt?.phase !== "working") throw new Error("geometry.exact-preview-receipt");
        if (!closing && typeof receipt?.completed === "number" && typeof receipt.total === "number") {
          options.onProgress?.({ phase: "working", turns: ++turns, completed: receipt.completed, total: receipt.total });
        }
        if (performance.now() - sliceStart >= CLOSE_SLICE_MILLISECONDS) {
          await new Promise<void>(resolve => setTimeout(resolve, 0));
          sliceStart = performance.now();
        }
      }
    };
    check();
    let started = false;
    try {
      begin(handle, tolerance);
      started = true;
      await drain(false);
      const floats = (key: string) => readPreviewStream((offset, count) => float(key, offset, count), Float32Array, check);
      const uints = (key: string) => readPreviewStream((offset, count) => index(key, offset, count), Uint32Array, check);
      const positions = floats("positions"), normals = floats("normals"), edgePositions = floats("edgePositions");
      const indices = uints("indices"), faceIds = uints("faceIds"), edgeIds = uints("edgeIds"), vertexIds = uints("vertexIds");
      if (positions.length !== normals.length || positions.length !== vertexIds.length * 3 || indices.length !== faceIds.length * 3
        || edgePositions.length !== edgeIds.length * 6 || indices.some(point => point >= vertexIds.length)) throw new Error("geometry.exact-preview-layout");
      const roles = new Map<number, number>();
      const triangleRoles = new Uint8Array(faceIds.length);
      for (const [at, face] of faceIds.entries()) {
        let value: unknown = roles.get(face);
        if (value === undefined) { value = role(face); if (value === 0 || value === 1) roles.set(face, value); }
        if (value !== 0 && value !== 1) throw new Error("geometry.exact-preview-face-role");
        triangleRoles[at] = value;
      }
      const seams = new Map<number, boolean>();
      const edgeSeams = new Uint8Array(edgeIds.length);
      for (const [at, edge] of edgeIds.entries()) {
        let value: unknown = seams.get(edge);
        if (value === undefined) { value = seam(edge); if (typeof value === "boolean") seams.set(edge, value); }
        if (typeof value !== "boolean") throw new Error("geometry.exact-preview-edge-role");
        edgeSeams[at] = Number(value);
      }
      return { positions, normals, indices, faceIds, triangleRoles, edgePositions, edgeIds, edgeSeams, vertexIds };
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    } finally {
      if (started) { close(); await drain(true); }
    }
  }
  close(options:GeometryCloseOptions = {}): Promise<void> {
    if (this.lifecycle.terminal) return Promise.resolve();
    if (this.lifecycle.closing) return this.lifecycle.closing;
    const maximumItems = options.maximumItems ?? 1;
    const explicit=[options.maximumCopyBytes,options.maximumCapacityBytes,options.maximumReleaseBytes,options.maximumDepth].filter((value):value is number=>value!==undefined);
    if (!Number.isSafeInteger(maximumItems) || maximumItems<1 || maximumItems>0xffff_ffff || !explicit.every(value=>Number.isSafeInteger(value) && value>=0 && value<=0xffff_ffff)) return Promise.reject(new Error("geometry.close-positive-grants-required"));
    this.lifecycle.closed = true;
    const operation = this.retire(maximumItems,options);
    this.lifecycle.closing = operation;
    void operation.then(() => { this.lifecycle.closing = null; },() => { this.lifecycle.closing = null; });
    return operation;
  }
  private async retire(maximumItems:number,options:GeometryCloseOptions): Promise<void> {
    const exact = this.exactJob;
    if (exact) {
      exact.stop.abort();
      await exact.completion.catch(() => undefined);
    }
    const session = await this.session;
    session.begin_close(); session.resume_close();
    let sliceStart = performance.now();
    for (;;) {
      if (options.cancelled?.()) { session.cancel_close(); throw new Error("geometry.close-cancelled"); }
      const copyDemand=session.next_close_copy_byte_demand();
      const capacityDemand=session.next_close_capacity_byte_demand(copyDemand);
      const releaseDemand=session.next_close_release_byte_demand();
      const depthDemand=session.next_close_depth_demand();
      const copy=options.maximumCopyBytes ?? copyDemand,capacity=options.maximumCapacityBytes ?? capacityDemand,release=options.maximumReleaseBytes ?? releaseDemand,depth=options.maximumDepth ?? depthDemand;
      if (copy<copyDemand || capacity<capacityDemand || release<releaseDemand || depth<depthDemand) throw new Error("geometry.close-grant-refused");
      const receipt = JSON.parse(session.close_step(maximumItems,copy,capacity,release,depth)) as GeometryCloseReceipt & { error?:string };
      if (receipt.error) throw new Error(receipt.error);
      options.onProgress?.(receipt);
      if (receipt.phase === "complete") {
        if (!session.terminal_is_empty()) throw new Error("geometry.close-terminal-owner-retained");
        session.free(); this.lifecycle.terminal = true; return;
      }
      if (performance.now() - sliceStart >= CLOSE_SLICE_MILLISECONDS) {
        await new Promise<void>(resolve => setTimeout(resolve,0));
        sliceStart = performance.now();
      }
    }
  }
}

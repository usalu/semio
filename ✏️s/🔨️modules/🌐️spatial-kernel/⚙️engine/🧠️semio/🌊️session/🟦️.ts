import sessionSchema from "./🧬️schema/🔣️.json";
import { isExactPreviewLabel, MAX_EXACT_CUTTERS, validateExactPreviewIdentity, type ExactCutWorkerResult, type ExactPreviewLabel, type ExactSphereRim } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";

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
export type ExactPreviewMesh = ExactCutWorkerResult;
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
  /** 🌱️ Awaits the owned browser session before geometry admission begins. */
  async ready(): Promise<void> { await this.session; if (this.lifecycle.closed) throw new Error("geometry.session-closed"); }
  async invoke<T = unknown>(method: string, args: Record<string, unknown>): Promise<T> {
    const session = await this.session;
    if (this.lifecycle.closed) throw new Error("geometry.session-closed");
    const raw = JSON.parse(session.brep_invoke(method, JSON.stringify(args))) as { error?: string };
    if (raw.error) throw new Error(`semio.geometry.${method}: ${raw.error}`);
    return raw as T;
  }
  /** 📥️ Admits exact GLB bytes through the native owner and returns a session-local handle. */
  importExactGlb(bytes: Uint8Array): Promise<string> {
    return this.importExactSource(bytes, "glb", sessionSchema.$defs.SemioExactGlbByteLengthV1);
  }
  /** 🧬️ Admits original canonical topology bytes directly into the native session. */
  importExactTopology(bytes: Uint8Array): Promise<string> {
    return this.importExactSource(bytes, "topology", sessionSchema.$defs.SemioExactTopologyByteLengthV1);
  }
  /** 📦️ Admits topology only when its original bounded Pack source independently corresponds. */
  importExactTopologyWithSource(topology: Uint8Array, source: Uint8Array): Promise<string> {
    const { minimum, maximum } = sessionSchema.$defs.SemioExactSourceCarrierByteLengthV1;
    if (!(source instanceof Uint8Array) || source.byteLength < minimum || source.byteLength > maximum) {
      return Promise.reject(new Error("geometry.exact-source-carrier-size"));
    }
    return this.importExactSource(topology, "topology-with-source", sessionSchema.$defs.SemioExactTopologyByteLengthV1, source);
  }
  private async importExactSource(bytes: Uint8Array, format: "glb" | "topology" | "topology-with-source", { minimum, maximum }: { minimum: number; maximum: number }, source?: Uint8Array): Promise<string> {
    if (!(bytes instanceof Uint8Array) || bytes.byteLength < minimum || bytes.byteLength > maximum) throw new Error("geometry.exact-" + format + "-size");
    const inputs = source ? [new Uint8Array(bytes), new Uint8Array(source)] : [bytes];
    const session = await this.session;
    if (this.lifecycle.closed) throw new Error("geometry.session-closed");
    const importExact: unknown = Reflect.get(session, "import_exact_" + format.replaceAll("-", "_"));
    if (typeof importExact !== "function") throw new Error("geometry.exact-" + format + "-binding-required");
    try {
      const handle: unknown = importExact.apply(session, inputs);
      if (typeof handle !== "string" || handle.length < sessionSchema.$defs.SemioExactSolidHandleV1.minLength) {
        throw new Error("geometry.exact-" + format + "-handle");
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
  /** 📐️ Asks the current native owner to certify strict separation of two claimed solids. */
  exactSolidsDisjoint(stock: string, cutter: string, options: Pick<ExactSolidOptions, "signal"> = {}): Promise<boolean> {
    return this.startExactWork(async stop => {
      const session = await this.session;
      if (stop.aborted || options.signal?.aborted) throw new Error("geometry.exact-solid-cancelled");
      const prove: unknown = Reflect.get(session, "exact_solids_disjoint");
      if (typeof prove !== "function") throw new Error("geometry.exact-separation-binding-required");
      return prove.call(session, stock, cutter) === true;
    });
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
    const readFaceSource = binding("exact_preview_face_source"), seam = binding("exact_preview_edge_seam");
    const previewFamily = binding("exact_preview_family"), previewSourceLabel = binding("exact_preview_source_label");
    const componentLabel = binding("exact_preview_component_label"), previewCutterCount = binding("exact_preview_cutter_count");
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
      let readSliceStarted = performance.now();
      const yieldRead = () => {
        if (performance.now() - readSliceStarted < CLOSE_SLICE_MILLISECONDS) return;
        return new Promise<void>(resolve => setTimeout(resolve, 0)).then(() => {
          check();
          readSliceStarted = performance.now();
        });
      };
      const floats = (key: string) => readPreviewStream((offset, count) => float(key, offset, count), Float32Array, check);
      const uints = (key: string) => readPreviewStream((offset, count) => index(key, offset, count), Uint32Array, check);
      const positions = floats("positions"), normals = floats("normals"), edgePositions = floats("edgePositions");
      const indices = uints("indices"), faceIds = uints("faceIds"), edgeIds = uints("edgeIds"), vertexIds = uints("vertexIds");
      if (positions.length !== normals.length || positions.length !== vertexIds.length * 3 || indices.length !== faceIds.length * 3
        || edgePositions.length !== edgeIds.length * 6 || indices.some(point => point >= vertexIds.length)) throw new Error("geometry.exact-preview-layout");
      const family = previewFamily(), solidLabel = previewSourceLabel(), cutterCount = previewCutterCount();
      if ((family !== "bore" && family !== "orthogonal" && family !== "sphere" && family !== "multi-bore") || !isExactPreviewLabel(solidLabel)
        || typeof cutterCount !== "number" || !Number.isInteger(cutterCount) || cutterCount < 1 || cutterCount > MAX_EXACT_CUTTERS
        || ((family === "bore" || family === "sphere") && cutterCount !== 1) || (family === "multi-bore" && cutterCount < 2)) {
        throw new Error("geometry.exact-preview-certificate");
      }
      const readLabel = (domain: "face" | "edge", id: number): ExactPreviewLabel => {
        check();
        const label = componentLabel(domain, id);
        if (!isExactPreviewLabel(label)) throw new Error("geometry.exact-preview-labels");
        return { id, label };
      };
      const faces: ExactPreviewLabel[] = [], edges: ExactPreviewLabel[] = [];
      const sources = new Map<number, number>();
      const validSource = (value: unknown): value is number => typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= cutterCount;
      const triangleSources = new Uint8Array(faceIds.length);
      for (const [at, face] of faceIds.entries()) {
        let value = sources.get(face);
        if (value === undefined) {
          const nativeSource = readFaceSource(face);
          if (!validSource(nativeSource)) throw new Error("geometry.exact-preview-face-source");
          value = nativeSource;
          sources.set(face, value);
          faces.push(readLabel("face", face));
          const pending = yieldRead();
          if (pending) await pending;
        }
        triangleSources[at] = value;
      }
      const hasEdgeProof = family === "orthogonal" || family === "multi-bore";
      const readEdgeSource = hasEdgeProof ? binding("exact_preview_edge_source") : undefined;
      const readEdgeFeature = hasEdgeProof ? binding("exact_preview_edge_feature") : undefined;
      const edgeSources = readEdgeSource ? new Uint8Array(edgeIds.length) : undefined;
      const edgeFeatures = readEdgeFeature ? new Uint8Array(edgeIds.length) : undefined;
      const edgeSeams = new Uint8Array(edgeIds.length);
      const edgeProof = new Map<number, { seam: number; source: number; feature: number }>();
      for (const [at, edge] of edgeIds.entries()) {
        let proof = edgeProof.get(edge);
        if (!proof) {
          const nativeSeam = seam(edge);
          const nativeSource = readEdgeSource ? readEdgeSource(edge) : 0;
          const nativeFeature = readEdgeFeature ? readEdgeFeature(edge) : false;
          if (typeof nativeSeam !== "boolean" || !validSource(nativeSource) || typeof nativeFeature !== "boolean") {
            throw new Error("geometry.exact-preview-edge-source");
          }
          proof = { seam: Number(nativeSeam), source: nativeSource, feature: Number(nativeFeature) };
          edgeProof.set(edge, proof);
          edges.push(readLabel("edge", edge));
          const pending = yieldRead();
          if (pending) await pending;
        }
        edgeSeams[at] = proof.seam;
        if (edgeSources && edgeFeatures) {
          edgeSources[at] = proof.source;
          edgeFeatures[at] = proof.feature;
        }
      }
      let sphereRim: ExactSphereRim | undefined;
      if (family === "sphere") {
        check();
        const rim = binding("exact_preview_sphere_rim")();
        if (!(rim instanceof Float64Array) || rim.length !== 8) throw new Error("geometry.exact-preview-sphere-rim");
        sphereRim = { edgeId: rim[0]!, center: [rim[1]!, rim[2]!, rim[3]!], normal: [rim[4]!, rim[5]!, rim[6]!], radius: rim[7]! };
      }
      const result: ExactPreviewMesh = {
        positions, normals, indices, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, vertexIds,
        certificate: { family, solidLabel, cutterCount }, labels: { faces, edges },
        ...(edgeSources && edgeFeatures ? { edgeSources, edgeFeatures } : {}),
        ...(sphereRim ? { sphereRim } : {}),
      };
      if (family === "multi-bore" || sphereRim) validateExactPreviewIdentity(result);
      return result;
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

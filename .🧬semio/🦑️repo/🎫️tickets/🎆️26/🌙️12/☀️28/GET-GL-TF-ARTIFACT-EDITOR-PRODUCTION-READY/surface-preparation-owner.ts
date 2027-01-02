import type { Mesh } from "three";
import { estimateSampledSurfaceBytes, prepareSampledSurfaceBvh } from "./surface-bvh-sampling.ts";
import type { PreparedSurfaceIndex } from "./surface-bvh-proof.ts";

type Lease = Readonly<{ id: string; revision: number }>;
type Options = Readonly<{ poseRevision: () => number; consumerRevision: () => number; chunk: number; maximumBytes: number; timeoutMs: number; yieldStep?: () => Promise<void>; progress?: (phase: "sampling" | "building", completed: number, total: number) => void }>;
type Ready = PreparedSurfaceIndex & { readonly retainedBytes: number };
type Reservation = { readonly amount: number; resize(bytes: number): void; release(): void };

/** 🧮️ Retained typed-buffer reservations shared by all preparation owners. */
export class SurfaceByteBudget {
  readonly limit: number;
  #used = 0;
  constructor(limit: number) { if (!Number.isSafeInteger(limit) || limit < 0) throw new Error("invalid byte budget"); this.limit = limit; }
  get used(): number { return this.#used; }
  reserveAvailable(minimum: number): Reservation {
    const available = this.limit - this.#used;
    if (!Number.isSafeInteger(minimum) || minimum < 0 || available < minimum) throw new Error("byte budget exhausted");
    let amount = available; this.#used += amount;
    return { get amount() { return amount; }, resize: bytes => { if (!Number.isSafeInteger(bytes) || bytes < 0 || bytes > amount) throw new Error("invalid reservation resize"); this.#used -= amount - bytes; amount = bytes; }, release: () => { this.#used -= amount; amount = 0; } };
  }
}
const sharedBudget = new SurfaceByteBudget(192 * 1024 * 1024);
type Active = { lease: Lease; abort: AbortController };
let admitted: Active | null = null;
const same = (left: Lease, right: Lease) => left.id === right.id && left.revision === right.revision;
const MAXIMUM_BYTES = 64 * 1024 * 1024;
const MAXIMUM_CHUNK = 4096;
const MAXIMUM_TIMEOUT_MS = 120_000;
const nextTurn = () => new Promise<void>(resolve => setTimeout(resolve, 0));

/** 🛂️ One bounded preparation per owner, fenced to its exact consumer lease. */
export class SurfacePreparationOwner {
  #active: Active | null = null;
  #ready: { lease: Lease; index: Ready } | null = null;
  #disposed = false;
  readonly #budget: SurfaceByteBudget;

  constructor(budget = sharedBudget) { this.#budget = budget; }

  async prepare(lease: Lease, source: object, options: Options): Promise<Ready> {
    if (this.#disposed) throw new Error("owner disposed");
    if (this.#active || admitted) throw new Error("owner busy");
    if (!lease.id || !Number.isSafeInteger(lease.revision) || lease.revision < 0 || !Number.isSafeInteger(options.timeoutMs) || options.timeoutMs < 1 || options.timeoutMs > MAXIMUM_TIMEOUT_MS || !Number.isSafeInteger(options.chunk) || options.chunk < 1 || options.chunk > MAXIMUM_CHUNK || !Number.isSafeInteger(options.maximumBytes) || options.maximumBytes < 0 || options.maximumBytes > MAXIMUM_BYTES) throw new Error("invalid lease or budget");
    const estimate = estimateSampledSurfaceBytes(source);
    const groupAllowance = (source as Mesh).geometry.groups.length * 24;
    if (!Number.isSafeInteger(groupAllowance) || estimate + groupAllowance > options.maximumBytes) throw new Error("byte budget");
    const reservation = this.#budget.reserveAvailable(estimate + groupAllowance + 1);
    const maximumResultBytes = Math.min(MAXIMUM_BYTES, reservation.amount - estimate - groupAllowance);
    this.#ready?.index.dispose();
    this.#ready = null;
    let transferred = false;
    const active: Active = { lease: { ...lease }, abort: new AbortController() };
    this.#active = active;
    admitted = active;
    const signal = active.abort.signal;
    const geometry = (source as Mesh).geometry;
    const sourceDisposed = () => {
      active.abort.abort(new DOMException("Source disposed", "AbortError"));
      if (this.#ready && same(this.#ready.lease, active.lease)) this.#ready.index.dispose();
    };
    geometry.addEventListener("dispose", sourceDisposed);
    const timer = setTimeout(() => active.abort.abort(new DOMException("Preparation timed out", "TimeoutError")), options.timeoutMs);
    const yieldStep = () => new Promise<void>((resolve, reject) => {
      if (signal.aborted) { reject(signal.reason); return; }
      const aborted = () => { signal.removeEventListener("abort", aborted); reject(signal.reason); };
      signal.addEventListener("abort", aborted, { once: true });
      Promise.resolve().then(options.yieldStep ?? nextTurn).then(() => { signal.removeEventListener("abort", aborted); resolve(); }, error => { signal.removeEventListener("abort", aborted); reject(error); });
    });
    try {
      const index = await prepareSampledSurfaceBvh(source as Mesh, { ...options, signal, yieldStep, maximumResultBytes });
      if (signal.aborted || this.#disposed || this.#active !== active) { index.dispose(); throw signal.reason ?? new Error("stale owner"); }
      reservation.resize(index.retainedBytes);
      let live = true;
      const ready: Ready = { workerBytes: index.workerBytes, retainedBytes: index.retainedBytes, cast: query => index.cast(query), dispose: () => { if (!live) return; live = false; geometry.removeEventListener("dispose", sourceDisposed); index.dispose(); reservation.release(); if (this.#ready?.index === ready) this.#ready = null; } };
      this.#ready = { lease: active.lease, index: ready };
      transferred = true;
      return ready;
    } finally {
      clearTimeout(timer);
      if (!transferred) { geometry.removeEventListener("dispose", sourceDisposed); reservation.release(); }
      if (this.#active === active) this.#active = null;
      if (admitted === active) admitted = null;
    }
  }

  cancel(lease: Lease): boolean {
    if (this.#active && same(this.#active.lease, lease)) { this.#active.abort.abort(new DOMException("Cancelled", "AbortError")); return true; }
    if (this.#ready && same(this.#ready.lease, lease)) { this.#ready.index.dispose(); this.#ready = null; return true; }
    return false;
  }

  dispose(): void {
    if (this.#disposed) return;
    this.#disposed = true;
    this.#active?.abort.abort(new DOMException("Disposed", "AbortError"));
    this.#ready?.index.dispose();
    this.#ready = null;
  }
}

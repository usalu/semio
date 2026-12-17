import { HostEffectLedger, hostEffectKey, type HostEffectToken } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";

const canonicalU64 = (value: string): boolean => value.length <= 20 && /^(0|[1-9][0-9]*)$/.test(value) && BigInt(value) <= 0xffffffffffffffffn;

/** 🪪️ Matches one exact attributed document operation without narrowing its integer identity. */
export function wgpuDocumentEffectOriginMatches(origin: unknown, instance: number, operation: string, generation: string): boolean {
  if (!origin || typeof origin !== "object" || !("receiver" in origin) || origin.receiver !== instance || !("operation" in origin) || !("generation" in origin)) return false;
  if (!["bigint", "string"].includes(typeof origin.operation) || !["bigint", "string"].includes(typeof origin.generation)) return false;
  return canonicalU64(operation) && canonicalU64(generation) && String(origin.operation) === operation && String(origin.generation) === generation;
}

/** 🧳️ Holds only already-observed document effects while an asynchronous response owns them. */
export class WgpuDocumentEffectHandoffs {
  readonly #active = new Set<{ instance: number; effects: readonly unknown[]; cancelled: Set<number>; retired: boolean }>();
  readonly capacity: number;
  constructor(capacity = 64) {this.capacity=capacity; if (!Number.isSafeInteger(capacity) || capacity < 1) throw new Error("wgpu-document-handoff.capacity"); }
  hold<T>(instance: number, effects: readonly T[]): { take(): T[]; retired(): boolean } {
    const owner = { instance, effects, cancelled: new Set<number>(), retired: false };
    const attributed = effects.some(effect => this.#origin(effect, instance) !== undefined);
    if (attributed) { if (this.#active.size >= this.capacity) throw new Error("wgpu-document-handoff.capacity"); this.#active.add(owner); }
    let live = true;
    return { take: () => { if (!live) throw new Error("wgpu-document-handoff.retired"); live = false; this.#active.delete(owner); return effects.filter((_, index) => !owner.cancelled.has(index)); }, retired: () => owner.retired };
  }
  #origin(effect: unknown, instance: number): { operation: string; generation: string } | undefined {
    if (!effect || typeof effect !== "object" || !("loadDocument" in effect) || !("operationOrigin" in effect)) return;
    const origin = effect.operationOrigin;
    if (!origin || typeof origin !== "object" || !("receiver" in origin) || origin.receiver !== instance || !("operation" in origin) || !("generation" in origin)) return;
    if (!["bigint", "string"].includes(typeof origin.operation) || !["bigint", "string"].includes(typeof origin.generation)) return;
    const operation = String(origin.operation), generation = String(origin.generation);
    if (!canonicalU64(operation) || !canonicalU64(generation)) return;
    return { operation, generation };
  }
  cancel(instance: number, operation: string, generation: string): boolean {
    let found = false;
    for (const owner of this.#active) if (owner.instance === instance) owner.effects.forEach((effect, index) => {
      const origin = this.#origin(effect, instance);
      if (origin?.operation === operation && origin.generation === generation) { owner.cancelled.add(index); found = true; }
    });
    return found;
  }
  retire(instance: number): void {
    for (const owner of this.#active) if (owner.instance === instance) { owner.retired = true; owner.effects.forEach((_, index) => owner.cancelled.add(index)); this.#active.delete(owner); }
  }
}

/** 🪢️ Per-process handoffs are keyed by globally unique Wgpu instance identities. */
export const wgpuDocumentEffectHandoffs = new WgpuDocumentEffectHandoffs();

/** 🛑️ Per-instance owners that admit a host-cancel page's exact effect token; the page is acknowledged only once its owner returns `true`. */
export const wgpuCancellationAdmissions = new Map<number, (payload: Uint8Array) => boolean>();

/** 🛑️ Owns bounded, exact-effect cancellation for Wgpu archive loads: a cancellation is admitted before, during or after its load, and a finished load stays admissible without reserving a new slot. */
export class WgpuOperationDocumentLoads {
  readonly #ledgers = new Map<number, HostEffectLedger>();
  readonly #running = new Map<string, { readonly instance: number; readonly operation: string; readonly generation: string }>();
  readonly capacity: number;
  constructor(capacity: number = 64) {
    this.capacity = capacity;
    if (!Number.isSafeInteger(capacity) || capacity < 1) throw new Error("wgpu-document-load.capacity");
  }

  #token(instance: number, operation: string, generation: string, sequence: number, attempt: number): HostEffectToken {
    const valid = (value: number, maximum: number) => Number.isInteger(value) && value >= 0 && value <= maximum;
    if (!valid(instance, 0xffffffff) || !valid(sequence, 0xffffffff) || !valid(attempt, 255) || !canonicalU64(operation) || !canonicalU64(generation)) throw new Error("wgpu-document-load.identity");
    return { receiver: instance, operation: BigInt(operation), generation: BigInt(generation), sequence, attempt };
  }

  #ledger(instance: number): HostEffectLedger {
    let ledger = this.#ledgers.get(instance);
    if (ledger === undefined) { ledger = new HostEffectLedger(this.capacity); this.#ledgers.set(instance, ledger); }
    return ledger;
  }

  #capacity<T>(work: () => T): T {
    try { return work(); } catch (error) { throw error instanceof Error && error.message === "host-effect-ledger.capacity" ? new Error("wgpu-document-load.capacity") : error; }
  }

  async start(instance: number, operation: string, generation: string, load: (signal: AbortSignal) => Promise<void>, sequence: number, attempt: number): Promise<void> {
    const key = hostEffectKey(this.#token(instance, operation, generation, sequence, attempt)), ledger = this.#ledger(instance);
    if (!this.#capacity(() => ledger.claim(key))) throw new Error("wgpu-document-load.duplicate");
    this.#running.set(key, { instance, operation, generation });
    try { await load(ledger.signal(key)); } finally { this.#running.delete(key); ledger.finish(key); }
  }

  /** 🛑️ Admits one exact cancellation, retained when its load has not started and kept harmlessly after it ended; `false` only when custody is full of live loads. */
  admitCancellation(instance: number, operation: string, generation: string, sequence: number, attempt: number): boolean {
    return this.#ledger(instance).admit(hostEffectKey(this.#token(instance, operation, generation, sequence, attempt)));
  }

  /** 🏁️ Records a load that ended elsewhere, so a late cancellation of it is admitted without a pending slot. */
  markTerminal(instance: number, operation: string, generation: string, sequence: number, attempt: number): void {
    const key = hostEffectKey(this.#token(instance, operation, generation, sequence, attempt)), ledger = this.#ledger(instance);
    this.#capacity(() => ledger.claim(key));
    ledger.finish(key);
  }

  cancel(instance: number, operation: string, generation: string): boolean {
    if (!Number.isInteger(instance) || instance < 0 || instance > 0xffffffff || !canonicalU64(operation) || !canonicalU64(generation)) throw new Error("wgpu-document-load.identity");
    let found = false;
    for (const [key, owner] of this.#running) if (owner.instance === instance && owner.operation === operation && owner.generation === generation) found = this.#ledger(instance).admit(key) || found;
    return found;
  }

  retire(instance: number): void {
    for (const [key, owner] of this.#running) if (owner.instance === instance) this.#running.delete(key);
    this.#ledgers.get(instance)?.retire();
    this.#ledgers.delete(instance);
  }
}

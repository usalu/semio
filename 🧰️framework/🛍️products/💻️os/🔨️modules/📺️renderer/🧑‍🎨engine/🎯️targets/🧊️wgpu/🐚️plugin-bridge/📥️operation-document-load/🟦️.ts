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

/** 🛑️ Owns bounded, exact-operation cancellation for Wgpu archive loads. */
export class WgpuOperationDocumentLoads {
  readonly #active = new Map<string, { readonly instance: number; readonly controller: AbortController }>();

  readonly capacity: number;
  constructor(capacity: number = 64) {
    this.capacity = capacity;
    if (!Number.isSafeInteger(capacity) || capacity < 1) throw new Error("wgpu-document-load.capacity");
  }

  #key(instance: number, operation: string, generation: string): string {
    if (!Number.isInteger(instance) || instance < 0 || instance > 0xffffffff || !canonicalU64(operation) || !canonicalU64(generation)) throw new Error("wgpu-document-load.identity");
    return `${instance}:${operation}:${generation}`;
  }

  async start(instance: number, operation: string, generation: string, load: (signal: AbortSignal) => Promise<void>): Promise<void> {
    const key = this.#key(instance, operation, generation);
    if (this.#active.has(key)) throw new Error("wgpu-document-load.duplicate");
    if (this.#active.size >= this.capacity) throw new Error("wgpu-document-load.capacity");
    const controller = new AbortController();
    this.#active.set(key, { instance, controller });
    try { await load(controller.signal); } finally { this.#active.delete(key); }
  }

  cancel(instance: number, operation: string, generation: string): boolean {
    const owner = this.#active.get(this.#key(instance, operation, generation));
    if (!owner) return false;
    owner.controller.abort();
    return true;
  }

  retire(instance: number): void {
    for (const owner of this.#active.values()) if (owner.instance === instance) owner.controller.abort();
  }
}

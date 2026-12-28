/** 🎟️ Exact picker admission, completion and attached-folder ownership for document replacement. */
import { makeEffectDispatchOne, type EffectDispatchOne } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { startedTypedOperationV1, type DocumentLoadOperationV1 } from "../../🏁️operation-settle/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";

type Operation = Readonly<{ operation: bigint; generation: bigint }>;
type Slot<Entry> = { owner: Entry; current: () => boolean; ready: Promise<void>; resolve: () => void; closed: Promise<void>; release: () => void; admitted: boolean; operation?: Operation; finished: boolean; terminal: Set<bigint>; loads: Set<bigint>; ended: Set<bigint>; claimed: boolean; overflow: boolean; dispose?: () => void };
const EARLY_TERMINAL_LIMIT = 64;
const ADMISSION_BUSY = "selected-file.admission-busy";

/** 🗣️ Which notice a refused import shows: one still running has its own words. */
export const selectedFileRefusalNoticeV1 = (error: unknown): "import-busy" | "import-failed" => (error instanceof Error && error.message === ADMISSION_BUSY ? "import-busy" : "import-failed");

/** 🪦️ An operation that ended, cancelled ones too, and announced no load leaves its slot to the next picker. */
const endedWithoutLoad = (slot: Slot<unknown>): boolean => slot.finished && slot.operation !== undefined && slot.ended.has(slot.operation.operation) && !slot.loads.has(slot.operation.operation);

/** 🪪️ One bounded pre-admission picker per exact plugin receiver; unrelated loads wait without claiming. */
export class SelectedFileRegistryV1<Plugin extends object, Entry> {
  readonly #plugins = new WeakMap<Plugin, Map<number, Slot<Entry>>>();
  /** ⏳️ Resolves once no picked file of this receiver is still being carried out, so the next one of a selection waits instead of being refused. */
  async idle(plugin: Plugin, receiver: number): Promise<void> {
    for (let slot = this.#plugins.get(plugin)?.get(receiver); slot; slot = this.#plugins.get(plugin)?.get(receiver)) { if (endedWithoutLoad(slot)) return; await slot.closed; }
  }
  begin(plugin: Plugin, receiver: number, owner: Entry, current: () => boolean) {
    let slots = this.#plugins.get(plugin);
    if (!slots) { slots = new Map(); this.#plugins.set(plugin, slots); }
    const held = slots.get(receiver);
    if (held) { if (!endedWithoutLoad(held)) return undefined; slots.delete(receiver); held.dispose?.(); held.resolve(); held.release(); }
    let resolve!: () => void;
    const ready = new Promise<void>(done => { resolve = done; });
    let release!: () => void;
    const closed = new Promise<void>(done => { release = done; });
    const slot: Slot<Entry> = { owner, current, ready, resolve, closed, release, admitted: false, finished: false, terminal: new Set(), loads: new Set(), ended: new Set(), claimed: false, overflow: false };
    slots.set(receiver, slot);
    const close = () => { if (slots!.get(receiver) !== slot) return; slots!.delete(receiver); slot.dispose?.(); slot.resolve(); slot.release(); };
    const retire = () => { if (slot.finished && (!slot.operation || slot.terminal.has(slot.operation.operation) && !slot.loads.has(slot.operation.operation))) close(); };
    return {
      subscribe(dispose: () => void) { if (slots!.get(receiver) === slot) slot.dispose = dispose; else dispose(); },
      admit(operation: Operation | undefined) { if (slot.overflow) throw new Error("selected-file.early-completion-capacity"); if (slot.admitted) return; slot.admitted = true; slot.operation = operation; slot.resolve(); },
      terminal(operation: bigint, hasLoad = false) { if (slot.admitted && slot.operation?.operation !== operation) return; if (slot.terminal.size >= EARLY_TERMINAL_LIMIT && !slot.terminal.has(operation)) { slot.overflow = true; close(); return; } slot.terminal.add(operation); if (hasLoad) slot.loads.add(operation); queueMicrotask(retire); },
      ended(operation: bigint) { if (slot.admitted ? slot.operation?.operation === operation : slot.ended.size < EARLY_TERMINAL_LIMIT) slot.ended.add(operation); if (endedWithoutLoad(slot)) slot.release(); },
      finish() { slot.finished = true; if (!slot.admitted) { slot.admitted = true; slot.resolve(); } if (!slot.operation) close(); else { queueMicrotask(retire); if (endedWithoutLoad(slot)) slot.release(); } },
    };
  }
  async claim(plugin: Plugin, receiver: number, operation: DocumentLoadOperationV1 | undefined, signal?: AbortSignal): Promise<Entry | undefined> {
    const slot = this.#plugins.get(plugin)?.get(receiver);
    if (!slot || !operation || operation.instanceId !== receiver) return undefined;
    if (signal?.aborted) throw signal.reason;
    if (signal) {
      let abort!: () => void;
      const stopped = new Promise<never>((_, reject) => { abort = () => reject(signal.reason); signal.addEventListener("abort", abort, { once: true }); });
      try { await Promise.race([slot.ready, stopped]); } finally { signal.removeEventListener("abort", abort); }
    } else await slot.ready;
    if (slot.overflow) throw new Error("selected-file.early-completion-capacity");
    if (slot.claimed || slot.operation?.operation !== operation.operation) return undefined;
    if (slot.operation.generation !== operation.generation) throw new Error("selected-file.generation-mismatch");
    if (!slot.current()) { const slots = this.#plugins.get(plugin)!; if (slots.get(receiver) === slot) { slots.delete(receiver); slot.dispose?.(); slot.release(); } throw new Error("selected-file.owner-retired"); }
    slot.claimed = true;
    const slots = this.#plugins.get(plugin)!;
    if (slots.get(receiver) !== slot) return undefined;
    slots.delete(receiver); slot.dispose?.(); slot.release();
    return slot.owner;
  }
}

type FolderOwner = Readonly<{ key: string; entry: OpenDocumentSession }>;

/** 📂️ Wraps the picked-file invocation so its exact operation is admitted before its response effects. */
export function selectedFileDispatchV1(registry: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>, sessions: Map<string, OpenDocumentSession>, plugin: OpenDocumentSession["plugin"], receiver: number, current: () => boolean, args: Parameters<typeof makeEffectDispatchOne>): EffectDispatchOne {
  return async (action, values) => {
    const matches = [...sessions].filter(([, entry]) => entry.plugin === plugin && entry.session.instanceId === receiver && entry.persistenceBindings.some(binding => binding.kind === "folder"));
    if (matches.length > 1) throw new Error("selected-file.ambiguous-owner");
    if (matches.length === 0) return makeEffectDispatchOne(...args)(action, values);
    await registry.idle(plugin, receiver);
    const [key, owner] = matches[0]!;
    const exact = () => current() && sessions.get(key) === owner && owner.plugin === plugin && owner.session.instanceId === receiver;
    const lease = registry.begin(plugin, receiver, owner, exact);
    if (!lease) throw new Error(ADMISSION_BUSY);
    try {
      const disposeEnded = plugin.subscribeOperationTerminals(receiver, token => { if (token.receiver === receiver) lease.ended(token.operation); });
      const disposeCompleted = plugin.subscribeOperationCompletions(receiver, completion => lease.terminal(completion.operation, completion.requestedEffects.some(effect => typeof effect === "object" && "loadDocument" in effect && effect.operationOrigin?.receiver === receiver && effect.operationOrigin.operation === completion.operation)));
      lease.subscribe(() => { disposeEnded(); disposeCompleted(); });
      const [entry, session, apply, live, resolve, provenance] = args;
      const dispatch = makeEffectDispatchOne(entry, session, async (response, target) => {
        const started = startedTypedOperationV1(response.output);
        lease.admit(started && { operation: started.operation, generation: started.generationValue });
        await apply(response, target);
      }, live, resolve, provenance);
      await dispatch(action, values);
    } finally { lease.finish(); }
  };
}

/** 💾️ Binds a claimed picker load to the exact still-attached folder owner. */
export async function selectedFileReplacementV1(registry: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>, sessions: Map<string, OpenDocumentSession>, plugin: OpenDocumentSession["plugin"], receiver: number, operation: DocumentLoadOperationV1 | undefined, current: () => boolean, signal?: AbortSignal): Promise<FolderOwner | undefined> {
  const entry = await registry.claim(plugin, receiver, operation, signal);
  if (!entry || !current()) return undefined;
  const matches = [...sessions].filter(([, candidate]) => candidate === entry && candidate.plugin === plugin && candidate.session.instanceId === receiver && candidate.persistenceBindings.some(binding => binding.kind === "folder"));
  return matches.length === 1 ? { key: matches[0]![0], entry } : undefined;
}

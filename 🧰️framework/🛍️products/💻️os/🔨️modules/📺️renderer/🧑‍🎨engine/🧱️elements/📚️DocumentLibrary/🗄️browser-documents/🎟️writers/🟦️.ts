import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import type { BrowserTabV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";

type BrowserBinding = Extract<PersistenceBinding, { kind: "browser" }>;
type ProgramOwner = Readonly<{ handle: object; instanceId: number }>;
type WriterTab = Pick<BrowserTabV1, "claim" | "release" | "epoch">;

/** 🎟️ Fences each browser document attachment with its tab's current writer epoch. */
export function createBrowserDocumentWritersV1(tabForDocument: () => Promise<WriterTab>, refused: () => void = () => {}) {
  const bindings = new Map<string, Readonly<{ binding: BrowserBinding; owner: ProgramOwner }>>();
  const reservations = new Map<string, Set<Readonly<{ epoch: number }>>>();
  const queued = new Map<string, Promise<void>>();
  const attaching = new WeakMap<object, Set<number>>();

  const serialize = async <T>(key: string, operation: () => Promise<T>): Promise<T> => {
    const result = (queued.get(key) ?? Promise.resolve()).then(operation);
    const tail = result.then(() => undefined, () => undefined);
    queued.set(key, tail);
    try {
      return await result;
    } finally {
      if (queued.get(key) === tail) queued.delete(key);
    }
  };

  const sameOwner = (left: ProgramOwner, right: ProgramOwner): boolean => left.handle === right.handle && left.instanceId === right.instanceId;

  const releaseUnowned = (tab: WriterTab, key: string, epoch: number): void => {
    if (tab.epoch(key) !== epoch || bindings.get(key)?.binding.epoch === epoch) return;
    for (const reservation of reservations.get(key) ?? []) if (reservation.epoch === epoch) return;
    tab.release(key);
  };

  /** 🚧️ A program writes into the one entry it was opened for until that binding is released. */
  const boundElsewhere = (key: string, owner: ProgramOwner): boolean => [...bindings].some(([other, held]) => other !== key && sameOwner(held.owner, owner));

  return {
    reserve(key: string, signal: AbortSignal) {
      return serialize(key, async () => {
        signal.throwIfAborted();
        const tab = await tabForDocument();
        signal.throwIfAborted();
        const claim = await tab.claim(key);
        if (claim.role !== "editor") {
          signal.throwIfAborted();
          return { claim, release: async () => {} };
        }
        const { epoch } = claim;
        if (signal.aborted) {
          releaseUnowned(tab, key, epoch);
          signal.throwIfAborted();
        }
        const held = reservations.get(key) ?? new Set();
        const reservation = { epoch };
        held.add(reservation);
        reservations.set(key, held);
        return {
          claim,
          release: () => serialize(key, async () => {
            if (!held.delete(reservation)) return;
            if (held.size === 0) reservations.delete(key);
            releaseUnowned(tab, key, epoch);
          }),
        };
      });
    },

    binding(key: string, owner: ProgramOwner): BrowserBinding {
      const held = bindings.get(key);
      if (held !== undefined && sameOwner(held.owner, owner)) return held.binding;
      return { kind: "browser", dataClass: "persistedLocalOnly", key };
    },
    open<T>(key: string, owner: ProgramOwner, signal: AbortSignal, attach: (binding: BrowserBinding) => Promise<T | null>): Promise<T | null> {
      return serialize(key, async () => {
        signal.throwIfAborted();
        const tab = await tabForDocument();
        signal.throwIfAborted();
        const heldInstances = attaching.get(owner.handle) ?? new Set<number>();
        if (heldInstances.has(owner.instanceId) || boundElsewhere(key, owner)) {
          refused();
          throw new Error("browser-document.other-entry");
        }
        const previousEpoch = tab.epoch(key);
        heldInstances.add(owner.instanceId);
        attaching.set(owner.handle, heldInstances);
        let epoch: number | undefined;
        let attached = false;
        try {
          const claim = await tab.claim(key);
          epoch = claim.role === "editor" ? claim.epoch : undefined;
          const binding: BrowserBinding = Object.freeze({ kind: "browser", dataClass: "persistedLocalOnly", key, ...(epoch === undefined ? {} : { epoch }) });
          signal.throwIfAborted();
          const held = bindings.get(key);
          if (epoch !== undefined && held?.binding.epoch === epoch && !sameOwner(held.owner, owner)) return null;
          const receipt = await attach(binding);
          attached = receipt !== null;
          if (attached && epoch !== undefined && tab.epoch(key) === epoch) bindings.set(key, { binding, owner });
          return receipt;
        } finally {
          heldInstances.delete(owner.instanceId);
          if (heldInstances.size === 0) attaching.delete(owner.handle);
          if (!attached && epoch !== undefined && previousEpoch !== epoch) releaseUnowned(tab, key, epoch);
        }
      });
    },

    rebind<T>(binding: BrowserBinding, previous: ProgramOwner, successor: ProgramOwner, attach: (replacement: BrowserBinding) => Promise<T | null>): Promise<{ receipt: T; adopted: boolean } | null> {
      const { key, epoch } = binding;
      if (key === undefined || epoch === undefined) return Promise.resolve(null);
      return serialize(key, async () => {
        const tab = await tabForDocument();
        const held = bindings.get(key);
        if (held?.binding !== binding || !sameOwner(held.owner, previous)) return null;
        if (tab.epoch(key) !== epoch) {
          bindings.delete(key);
          return null;
        }
        const heldInstances = attaching.get(successor.handle) ?? new Set<number>();
        if (heldInstances.has(successor.instanceId) || boundElsewhere(key, successor)) {
          refused();
          throw new Error("browser-document.other-entry");
        }
        heldInstances.add(successor.instanceId);
        attaching.set(successor.handle, heldInstances);
        try {
          const replacement: BrowserBinding = Object.freeze({ ...binding });
          const receipt = await attach(replacement);
          const adopted = tab.epoch(key) === epoch;
          if (receipt === null) return null;
          if (adopted) bindings.set(key, { binding: replacement, owner: successor });
          return { receipt, adopted };
        } finally {
          if (tab.epoch(key) !== epoch && bindings.get(key)?.binding === binding) bindings.delete(key);
          heldInstances.delete(successor.instanceId);
          if (heldInstances.size === 0) attaching.delete(successor.handle);
        }
      });
    },

    async releaseIfUnused(tab: WriterTab | null, key: string, epoch = tab?.epoch(key)): Promise<void> {
      if (tab === null || epoch === undefined) return;
      await serialize(key, async () => {
        releaseUnowned(tab, key, epoch);
      });
    },

    async release(binding: PersistenceBinding): Promise<void> {
      if (binding.kind !== "browser" || binding.key === undefined || binding.epoch === undefined) return;
      const { key, epoch } = binding;
      await serialize(key, async () => {
        if (bindings.get(key)?.binding !== binding) return;
        bindings.delete(key);
        const tab = await tabForDocument();
        releaseUnowned(tab, key, epoch);
      });
    },
  };
}

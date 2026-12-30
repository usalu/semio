import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import type { BrowserTabV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";

type BrowserBinding = Extract<PersistenceBinding, { kind: "browser" }>;
type ProgramOwner = Readonly<{ handle: object; instanceId: number }>;
type WriterTab = Pick<BrowserTabV1, "claim" | "release" | "epoch">;

/** 🎟️ Fences each browser document attachment with its tab's current writer epoch. */
export function createBrowserDocumentWritersV1(tabForDocument: () => Promise<WriterTab>, refused: () => void = () => {}) {
  const bindings = new Map<string, Readonly<{ binding: BrowserBinding; owner: ProgramOwner }>>();
  const queued = new Map<string, Promise<void>>();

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

  /** 🚧️ A program writes into the one entry it was opened for until that binding is released. */
  const boundElsewhere = (key: string, owner: ProgramOwner): boolean => [...bindings].some(([other, held]) => other !== key && sameOwner(held.owner, owner));

  return {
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
        if (boundElsewhere(key, owner)) {
          refused();
          throw new Error("browser-document.other-entry");
        }
        const previousEpoch = tab.epoch(key);
        const claim = await tab.claim(key);
        const epoch = claim.role === "editor" ? claim.epoch : undefined;
        const binding: BrowserBinding = Object.freeze({ kind: "browser", dataClass: "persistedLocalOnly", key, ...(epoch === undefined ? {} : { epoch }) });
        let attached = false;
        try {
          signal.throwIfAborted();
          const held = bindings.get(key);
          if (epoch !== undefined && held?.binding.epoch === epoch && !sameOwner(held.owner, owner)) return null;
          const receipt = await attach(binding);
          attached = receipt !== null;
          if (attached && epoch !== undefined && tab.epoch(key) === epoch) bindings.set(key, { binding, owner });
          return receipt;
        } finally {
          if (!attached && epoch !== undefined && previousEpoch !== epoch && tab.epoch(key) === epoch) tab.release(key);
        }
      });
    },

    async releaseIfUnused(tab: WriterTab | null, key: string, epoch = tab?.epoch(key)): Promise<void> {
      if (tab === null || epoch === undefined) return;
      await serialize(key, async () => {
        if (tab.epoch(key) === epoch && bindings.get(key)?.binding.epoch !== epoch) tab.release(key);
      });
    },

    async release(binding: PersistenceBinding): Promise<void> {
      if (binding.kind !== "browser" || binding.key === undefined || binding.epoch === undefined) return;
      const { key, epoch } = binding;
      await serialize(key, async () => {
        if (bindings.get(key)?.binding !== binding) return;
        bindings.delete(key);
        const tab = await tabForDocument();
        if (tab.epoch(key) === epoch) tab.release(key);
      });
    },
  };
}

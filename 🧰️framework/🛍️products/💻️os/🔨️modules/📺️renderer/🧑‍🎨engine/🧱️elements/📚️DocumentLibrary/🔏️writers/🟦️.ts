import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import type { BrowserArchiveIdentityV1, BrowserArchiveLaneV1 } from "../../../../../🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";

type Writer = NonNullable<Awaited<ReturnType<BrowserArchiveLaneV1["claim"]>>>;
type Owner = Readonly<{ handle: object; instanceId: number }>;
type Binding = Extract<PersistenceBinding, { kind: "browser" }>;
type OwnedWriter = Readonly<{ owner: Owner; writer: Writer }>;
type Keep<Receipt> = Readonly<{
  owner: Owner;
  key: string;
  schema: string;
  archive: Uint8Array;
  identity: BrowserArchiveIdentityV1;
  references?: readonly string[];
  signal: AbortSignal;
  attach: () => Promise<Receipt | null>;
  close: (receipt: Receipt) => Promise<void>;
}>;

/** 🔏️ Holds the writer for the program that actually owns the browser document. */
export function createBrowserDocumentWritersV1(lane: Pick<BrowserArchiveLaneV1, "claim" | "request" | "identify">) {
  const active = new Map<string, OwnedWriter>();
  const releasing = new Map<string, Readonly<{ epoch: number; done: Promise<void> }>>();

  function binding(key: string, owner: Owner): Binding {
    const current = active.get(key);
    const epoch = current?.owner.handle === owner.handle && current.owner.instanceId === owner.instanceId ? current.writer.epoch : undefined;
    return { kind: "browser", dataClass: "persistedLocalOnly", key, ...(epoch === undefined ? {} : { epoch }) };
  }

  function writeGone(binding: PersistenceBinding): boolean {
    return binding.kind === "browser" && (binding.epoch === undefined || binding.key === undefined || active.get(binding.key)?.writer.epoch !== binding.epoch);
  }

  async function release(binding: PersistenceBinding): Promise<void> {
    if (binding.kind !== "browser" || binding.key === undefined || binding.epoch === undefined) return;
    const current = active.get(binding.key);
    if (!current || current.writer.epoch !== binding.epoch) {
      const pending = releasing.get(binding.key);
      if (pending?.epoch === binding.epoch) await pending.done;
      return;
    }
    const key = binding.key;
    active.delete(key);
    const pending = current.writer.release().finally(() => { releasing.delete(key); });
    releasing.set(key, { epoch: binding.epoch, done: pending });
    await pending;
  }

  async function stage<Receipt>({ owner, key, schema, archive, identity, references = [], signal, attach, close }: Keep<Receipt>) {
    signal.throwIfAborted();
    await releasing.get(key)?.done;
    signal.throwIfAborted();
    const writer = await lane.claim(key);
    if (writer === undefined) throw new Error("browser-document.writer-unavailable");
    const claimed = { owner, writer };
    active.set(key, claimed);
    const owned = binding(key, owner);
    let receipt: Receipt | null = null;
    let discarded: Promise<void> | undefined;
    const discard = () => discarded ??= (async () => {
      try { if (receipt !== null) await close(receipt); }
      finally { await release(owned); }
    })();
    try {
      signal.throwIfAborted();
      const saved = await lane.request(key, { method: "PUT", schema, body: archive, epoch: writer.epoch, references });
      if (!saved.ok) throw new Error(`browser-document.save-refused (${saved.status})`);
      signal.throwIfAborted();
      receipt = await attach();
      if (receipt === null) throw new Error("browser-document.attachment-unavailable");
      signal.throwIfAborted();
      return {
        receipt,
        discard,
        async publish(current: () => boolean = () => true) {
          signal.throwIfAborted();
          if (!current() || active.get(key) !== claimed) throw new Error("browser-document.writer-retired");
          const published = await lane.identify(key, writer.epoch, identity);
          if (!published.ok) throw new Error(`browser-document.publish-refused (${published.status})`);
        },
      };
    } catch (error) {
      await discard();
      throw error;
    }
  }

  async function keep<Receipt>(options: Keep<Receipt>): Promise<Receipt> {
    const staged = await stage(options);
    try {
      await staged.publish();
      return staged.receipt;
    } catch (error) {
      await staged.discard();
      throw error;
    }
  }

  async function open<Receipt>(key: string, owner: Owner, signal: AbortSignal, attach: (binding: Binding) => Promise<Receipt | null>): Promise<Receipt | null> {
    signal.throwIfAborted();
    await releasing.get(key)?.done;
    signal.throwIfAborted();
    const writer = await lane.claim(key);
    if (writer !== undefined) active.set(key, { owner, writer });
    const owned = binding(key, owner);
    let receipt: Receipt | null = null;
    try {
      signal.throwIfAborted();
      receipt = await attach(owned);
      return receipt;
    } finally {
      if (receipt === null) await release(owned);
    }
  }

  return { binding, writeGone, release, stage, keep, open };
}

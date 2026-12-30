import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { guestEditReplaysV1 } from "../🟦️.ts";

type Owner = Pick<OpenDocumentSession, "documentId" | "heldArchive" | "unwritten"> & {
  readonly session: { readonly app: { readonly id: string }; readonly instanceId: number };
  readonly plugin: Pick<OpenDocumentSession["plugin"], "createApp" | "destroyApp" | "inspectAppDocumentArchive" | "readAppDocumentReplayCoverage" | "readAppDocumentIdentity">;
};
type Task = { signal: AbortSignal; cancel(): void; progress(completed: number, total: number | null): void; finish(): void };
const active = new WeakMap<object, Task>();

/** 🛑️ Revokes an inspection before a document closes or accepts a different archive. */
export function cancelGuestArchiveProofV1(entry: object): void {
  const task = active.get(entry);
  active.delete(entry);
  task?.cancel();
}

/** 📦️ Only a disposable reader of the exact held archive can confirm edits for this document. */
export async function inspectGuestRecoveryArchiveV1(entry: Owner, key: string, bytes: Uint8Array, proveLocal: boolean, current: () => boolean, track: () => Task): Promise<readonly string[]> {
  const { plugin, documentId, unwritten } = entry;
  const { inspectAppDocumentArchive: inspect, readAppDocumentReplayCoverage: coverage } = plugin;
  const owns = () => current() && entry.documentId === documentId && entry.heldArchive === bytes;
  if (!owns() || !inspect || !coverage || (!guestEditReplaysV1.edits(key).length && !(proveLocal && unwritten?.messages().length))) return [];
  cancelGuestArchiveProofV1(entry);
  const task = track();
  active.set(entry, task);
  const valid = () => active.get(entry) === task && !task.signal.aborted && owns();
  try {
    const archive = decodeDocumentArchiveBytes(bytes);
    const instance = await plugin.createApp(entry.session.app.id);
    if (instance === entry.session.instanceId) return [];
    const local = () => valid() && unwritten === entry.unwritten;
    let ids: readonly string[] = [];
    try {
      if (!valid()) return [];
      const operation = await inspect.call(plugin, instance, archive, task.signal, status => {
        if (valid()) task.progress(status.completed, status.total || null);
      });
      if (!valid() || !Number.isSafeInteger(operation) || operation < 0) return [];
      const identity = await plugin.readAppDocumentIdentity(instance);
      if (!valid() || identity.app_instance_id !== instance || identity.parent_document_id !== documentId) return [];
      const check = async (frames: readonly Uint8Array[]) => valid() ? coverage.call(plugin, instance, documentId, operation, frames, task.signal, (completed, total) => {
        if (valid()) task.progress(completed, total);
      }) : [];
      await guestEditReplaysV1.confirm(key, check, valid);
      if (proveLocal && unwritten && local()) ids = await unwritten.covered(check, local);
    } finally {
      await plugin.destroyApp(instance);
    }
    return local() ? ids : [];
  } catch {
    return [];
  } finally {
    if (active.get(entry) === task) active.delete(entry);
    task.finish();
  }
}

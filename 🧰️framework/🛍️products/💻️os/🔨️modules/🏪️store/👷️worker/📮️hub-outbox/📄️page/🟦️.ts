/** 📄️ What the page does for the durable outbox: asks for persistent storage once the first edit awaits acknowledgement, when
 * there is something worth keeping, and counts and discards a user's unacknowledged edits at sign-out. */
import { browserBlobStore, requestPersistentStorage } from "../../🧱️blob-cache/🗄️store/🟦️.ts";
import { durableOutbox } from "../🗄️durable/🟦️.ts";

let requested = false;
const pendingHubEdits = new Map<string, number>();

/** 📌️ Takes one document's save status: `hub` is whether its edits await a hub, which sign-out would give up. */
export function notePendingEdits(documentKey: string, pendingEdits: number, hub: boolean, storage?: Parameters<typeof requestPersistentStorage>[0]): void {
  if (hub) pendingHubEdits.set(documentKey, pendingEdits);
  else pendingHubEdits.delete(documentKey);
  if (requested || pendingEdits === 0) return;
  requested = true;
  void requestPersistentStorage(storage);
}

/** 🧮️ The edits sign-out would give up: the durable outbox of `userId`, or what the open documents report where that is more,
 * which covers edits the disk refused. */
export async function unacknowledgedEditCount(userId: string | undefined, factory: IDBFactory | undefined = globalThis.indexedDB): Promise<number> {
  const open = [...pendingHubEdits.values()].reduce((total, pending) => total + pending, 0);
  if (userId === undefined || factory === undefined) return open;
  return Math.max(open, await durableOutbox({ factory }).count(userId).catch(() => 0));
}

/** 🚮️ Answers how many stored edits were discarded. */
export async function discardUnacknowledgedEdits(userId: string | undefined, factory: IDBFactory | undefined = globalThis.indexedDB): Promise<number> {
  pendingHubEdits.clear();
  return userId === undefined || factory === undefined ? 0 : durableOutbox({ factory, blobs: browserBlobStore({ factory }) }).clear(userId);
}

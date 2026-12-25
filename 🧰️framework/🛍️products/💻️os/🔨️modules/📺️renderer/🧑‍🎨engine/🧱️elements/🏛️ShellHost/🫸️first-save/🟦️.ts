/** 🫸️ Keeps changes whole while a new document is first put into its storage: work that is under way ends first, changes made meanwhile wait and then run in their order. */
import { sessionInstanceKeyV1 } from "../🔀️surface-switch/🟦️.ts";

/** ⏱️ How long running work may keep a document from its storage. */
export const FIRST_SAVE_QUIET_MS_V1 = 60_000;

const HELD_KINDS: ReadonlySet<string | undefined> = new Set(["mutation", "clipboard", "history"]);
const attaching = new Map<string, Promise<void>>();

/** 📌️ Attaches the document once `quiet` says that nothing is running; until then and until it is attached, changes wait. */
export async function attachWhileChangesWaitV1(pluginId: string, instanceId: number, quiet: () => Promise<unknown>, attach: () => Promise<void>): Promise<void> {
  const key = sessionInstanceKeyV1(pluginId, instanceId);
  const { promise, resolve } = Promise.withResolvers<void>();
  attaching.set(key, promise);
  try {
    await quiet();
    await attach();
  } finally {
    if (attaching.get(key) === promise) attaching.delete(key);
    resolve();
  }
}

/** 🚦️ What an input has to wait for: the attachment under way when it changes the document or brings a file, else nothing. */
export function attachmentHoldingV1(pluginId: string, instanceId: number, kind: string | undefined, file: boolean): Promise<void> | undefined {
  return file || HELD_KINDS.has(kind) ? attaching.get(sessionInstanceKeyV1(pluginId, instanceId)) : undefined;
}

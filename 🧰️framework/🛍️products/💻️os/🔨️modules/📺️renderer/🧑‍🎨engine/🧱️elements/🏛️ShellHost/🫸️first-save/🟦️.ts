/** 🫸️ Keeps changes whole while a new document is first put into its storage: work that is under way ends first, changes made meanwhile wait and then run in their order. */
import { sessionInstanceKeyV1 } from "../🔀️surface-switch/🟦️.ts";

/** ⏱️ How long running work may keep a document from its storage. */
export const FIRST_SAVE_QUIET_MS_V1 = 60_000;

const HELD_KINDS: ReadonlySet<string | undefined> = new Set(["mutation", "clipboard", "history"]);
type Attachment = { readonly ended: Promise<void>; moving: boolean };
const attaching = new Map<string, Attachment>();

/** 📌️ Attaches the document once `quiet` says that nothing is running; until then and until it is attached, changes wait. View changes wait only while the document itself moves, which would put the older view back. */
export async function attachWhileChangesWaitV1(pluginId: string, instanceId: number, quiet: () => Promise<unknown>, attach: () => Promise<void>): Promise<void> {
  const key = sessionInstanceKeyV1(pluginId, instanceId);
  const { promise, resolve } = Promise.withResolvers<void>();
  const attachment: Attachment = { ended: promise, moving: false };
  attaching.set(key, attachment);
  try {
    await quiet();
    attachment.moving = true;
    await attach();
  } finally {
    if (attaching.get(key) === attachment) attaching.delete(key);
    resolve();
  }
}

/** 🚦️ What an input has to wait for: the attachment under way when it changes the document or brings a file, or when it changes the view while the document moves, else nothing. */
export function attachmentHoldingV1(pluginId: string, instanceId: number, kind: string | undefined, file: boolean): Promise<void> | undefined {
  const attachment = attaching.get(sessionInstanceKeyV1(pluginId, instanceId));
  return file || HELD_KINDS.has(kind) || (kind === "view" && attachment?.moving === true) ? attachment?.ended : undefined;
}

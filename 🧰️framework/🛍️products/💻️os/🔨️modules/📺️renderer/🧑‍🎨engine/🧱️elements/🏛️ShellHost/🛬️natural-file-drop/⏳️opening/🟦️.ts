/** ⌛️ A file dropped while the document is still on its way in waits for it, so that it lands in that document like any other drop. */
import vocabulary from "./🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";

export const DROP_OPENING_POLL_MS_V1 = 100;

/** 🚥️ What is known of the document on screen: the saved document the page is opening, the browser's own state of it, a
 * whole-document load into the focused program, whether the program itself is still starting, and how often the person cancelled an opening. */
export type DroppedDocumentSignalsV1 = Readonly<{ opening: "loading" | "failed" | null; shown: string | null; loading: boolean; starting: boolean; cancellations: number; choice: number; openingId: string | null }>;

export type DroppedDocumentOutcomeV1 = "now" | "after-wait" | "not-opened";

const UNOPENED: ReadonlySet<string | null> = new Set(["unopened", "unreadable"]);

/** ✋️ Whether a drop made now has to wait or be refused. */
export function droppedFilesHeldV1({ opening, shown, loading, starting }: DroppedDocumentSignalsV1): boolean {
  return starting || opening !== null || shown === "opening" || loading;
}

/** ⏳️ Waits until the document is open; `not-opened` when it failed or the person cancelled it. `waiting` is told once. */
export async function holdDroppedFilesV1(read: () => DroppedDocumentSignalsV1, waiting: () => void, pause: () => Promise<void>): Promise<DroppedDocumentOutcomeV1> {
  let signals = read();
  const { cancellations, choice } = signals;
  let openingId = signals.openingId;
  let waited = false;
  for (;; signals = read()) {
    if (signals.opening === "failed" || signals.cancellations !== cancellations || signals.choice !== choice || (waited && UNOPENED.has(signals.shown))) return "not-opened";
    if (openingId !== null && signals.openingId !== null && openingId !== signals.openingId) return "not-opened";
    openingId ??= signals.openingId;
    if (!droppedFilesHeldV1(signals)) return waited ? "after-wait" : "now";
    if (!waited) waiting();
    waited = true;
    await pause();
  }
}

/** 🪢️ Retires a drop when its owner disappears and reports the loss once. */
export function retainedDropOwnerV1(owned: () => boolean, refuse: () => void): () => boolean {
  let retired = false;
  return () => {
    if (retired) return false;
    if (owned()) return true;
    retired = true;
    refuse();
    return false;
  };
}

/** 🗣️ Notice text with `{file}` filled. */
export function droppedOpeningTextV1(notice: keyof typeof vocabulary.notices, file: string, locale: string): string {
  return localizedLabelTextV1(vocabulary.notices[notice], locale).replaceAll("{file}", file);
}

/** 🩺️ Code carried on the notice. */
export function droppedOpeningCodeV1(notice: keyof typeof vocabulary.notices): string {
  return `${vocabulary.codePrefix}${notice}`;
}

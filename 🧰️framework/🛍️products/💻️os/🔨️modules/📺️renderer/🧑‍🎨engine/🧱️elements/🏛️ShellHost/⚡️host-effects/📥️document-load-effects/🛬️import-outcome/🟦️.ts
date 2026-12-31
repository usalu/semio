import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";
import { equalDocumentArchives, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

/** 📮️ What the shell did with a program's host effects: a whole-document load began, was shown or ended without being
 * shown, or the person was told something. */
export type HostAnswerV1 = "loading" | "loaded" | "not-loaded" | "told" | "identical";

type Ledger = { loading: number; loaded: number; ended: number; told: number; identical: number; readonly waiting: Set<() => void> };

const ledgers = new WeakMap<object, Map<number, Ledger>>();

function ledgerV1(handle: object, instanceId: number): Ledger {
  const held = ledgers.get(handle) ?? new Map<number, Ledger>();
  ledgers.set(handle, held);
  const ledger = held.get(instanceId) ?? { loading: 0, loaded: 0, ended: 0, told: 0, identical: 0, waiting: new Set<() => void>() };
  held.set(instanceId, ledger);
  return ledger;
}

export function noteHostAnswerV1(handle: object, instanceId: number, answer: HostAnswerV1): void {
  const ledger = ledgerV1(handle, instanceId);
  if (answer === "loading") ledger.loading += 1;
  else if (answer === "told") ledger.told += 1;
  else if (answer === "identical") ledger.identical += 1;
  else {
    ledger.ended += 1;
    if (answer === "loaded") ledger.loaded += 1;
    else ledger.told += 1;
  }
  for (const wake of [...ledger.waiting]) wake();
}

export type HostAnswersV1 = Readonly<{ loading(): boolean; loaded(): boolean; told(): boolean; identical(): boolean; next(milliseconds?: number): Promise<boolean> }>;

/** 👂️ The answers one program instance gets from now on. */
export function watchHostAnswersV1(handle: object, instanceId: number): HostAnswersV1 {
  const ledger = ledgerV1(handle, instanceId);
  const { loading, loaded, ended, told, identical } = ledger;
  return {
    loading: () => ledger.loading - loading > ledger.ended - ended,
    loaded: () => ledger.loaded > loaded,
    told: () => ledger.told > told,
    identical: () => ledger.identical > identical,
    next: (milliseconds) => new Promise((resolve) => {
      let timer: ReturnType<typeof setTimeout> | undefined;
      const finish = (answered: boolean) => { clearTimeout(timer); ledger.waiting.delete(wake); resolve(answered); };
      const wake = () => finish(true);
      ledger.waiting.add(wake);
      if (milliseconds !== undefined) timer = setTimeout(() => finish(false), milliseconds);
    }),
  };
}

const UNANSWERED: HostAnswersV1 = { loading: () => false, loaded: () => false, told: () => false, identical: () => false, next: async () => false };

/** 🟰️ The event topic a program publishes when an imported file equals the open document. */
export const IMPORT_IDENTICAL_TOPIC_V1 = "shell.import.identical";

/** 📨️ Records what one host effect of a program answers to an import; `true` when the effect is nothing but that answer. */
export function noteImportEffectV1(handle: object, instanceId: number, effect: Readonly<{ notify?: unknown; publishEvent?: Readonly<{ topic: string }> }>): boolean {
  if (effect.publishEvent?.topic === IMPORT_IDENTICAL_TOPIC_V1) {
    noteHostAnswerV1(handle, instanceId, "identical");
    return true;
  }
  const notice = effect.notify;
  if (typeof notice === "object" && notice !== null && "message" in notice && typeof notice.message === "string" && notice.message.length > 0) noteHostAnswerV1(handle, instanceId, "told");
  return false;
}

export function identicalImportTextV1(file: string, documentName: string, locale: string): string {
  return localizedLabelTextV1({ en: `${file} is identical to ${documentName}. Nothing was changed.`, de: `${file} ist gleich wie ${documentName}. Es wurde nichts geändert.` }, locale);
}

/** ⏱️ How long an import whose document has not changed waits for the program's effects before it is told as failed. */
export const IMPORT_ANSWER_GRACE_MS = 5_000;

/** 🛬️ What an import did to the document, judged only after every operation it started has landed and every effect it
 * answered with has been applied: a settled operation's document load is applied after it, so the bytes read right after
 * settlement can still show the old document. */
export async function importOutcomeV1(landings: readonly Promise<boolean>[], before: DocumentArchivePack | undefined, present: () => Promise<DocumentArchivePack | undefined>, feedbackOwned = () => false, answers: HostAnswersV1 = UNANSWERED): Promise<"changed" | "identical" | "unchanged" | "reported"> {
  const landed = await Promise.all(landings);
  if (before === undefined) return "changed";
  for (;;) {
    const after = await present();
    if (answers.loading()) {
      await answers.next();
      continue;
    }
    if (answers.loaded() || after === undefined || !equalDocumentArchives(before, after)) return "changed";
    if (answers.identical()) return "identical";
    if (!landed.every(Boolean) || answers.told()) return "reported";
    if (!(await answers.next(IMPORT_ANSWER_GRACE_MS))) return feedbackOwned() ? "reported" : "unchanged";
  }
}

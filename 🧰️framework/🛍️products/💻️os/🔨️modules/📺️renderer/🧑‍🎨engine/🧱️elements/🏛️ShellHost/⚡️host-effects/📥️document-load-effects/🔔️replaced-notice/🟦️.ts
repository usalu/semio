/** 🔔️ The notice after an imported file replaced the content of a document that had one, with the Undo that takes back exactly that step. */
import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";

export type ReplacingHistoryV1 = Readonly<{ canUndo: boolean; entries: Readonly<Record<string, Readonly<{ seq: number; editId?: string | undefined; transitionId?: string | undefined; applied?: boolean | undefined; count?: number | undefined; opCount?: number | undefined }>>> }>;

export type ReplacedNoticeActionV1 = Readonly<{ label: string; run(): void; available(): boolean }>;

/** 👣️ The step the next Undo takes back, `null` when there is none. */
export function undoStepV1(history: ReplacingHistoryV1): string | null {
  if (!history.canUndo) return null;
  const applied = Object.values(history.entries).filter((entry) => entry.applied === true && (entry.editId !== undefined || entry.transitionId !== undefined));
  const newest = applied.reduce<(typeof applied)[number] | undefined>((last, entry) => (last === undefined || entry.seq > last.seq ? entry : last), undefined);
  return newest === undefined ? null : JSON.stringify([newest.seq, newest.editId, newest.transitionId, newest.count, newest.opCount]);
}

export function replacedNoticeWordsV1(file: string, documentName: string, locale: string): Readonly<{ message: string; undo: string }> {
  return {
    message: localizedLabelTextV1({ en: `${file} replaced the content of ${documentName}`, de: `${file} hat den Inhalt von ${documentName} ersetzt` }, locale),
    undo: localizedLabelTextV1({ en: "Undo", de: "Rückgängig" }, locale),
  };
}

/** 🫙️ Whether two document states are the same bytes. */
export function sameDocumentStateV1(left: ArrayLike<number>, right: ArrayLike<number>): boolean {
  if (left.length !== right.length) return false;
  for (let index = 0; index < left.length; index += 1) if ((left[index]! & 255) !== (right[index]! & 255)) return false;
  return true;
}

/** 🛎️ Shows the notice while Undo would still take back the replacement, and withdraws it with the first other history change. */
export function offerReplacedUndoV1(port: Readonly<{
  words: Readonly<{ message: string; undo: string }>;
  history(): ReplacingHistoryV1;
  subscribe(listener: () => void): () => void;
  current(): boolean;
  show(message: string, action: ReplacedNoticeActionV1): (() => void) | undefined;
  undo(): void;
}>): void {
  const step = undoStepV1(port.history());
  if (step === null || !port.current()) return;
  let open = true;
  const available = () => open && port.current() && undoStepV1(port.history()) === step;
  let release: (() => void) | undefined;
  let unsubscribe: (() => void) | undefined;
  const withdraw = () => {
    open = false;
    unsubscribe?.();
    release?.();
  };
  release = port.show(port.words.message, {
    label: port.words.undo,
    available,
    run: () => {
      const offered = available();
      withdraw();
      if (offered) port.undo();
    },
  });
  if (release === undefined) return;
  unsubscribe = port.subscribe(() => { if (open && !available()) withdraw(); });
}

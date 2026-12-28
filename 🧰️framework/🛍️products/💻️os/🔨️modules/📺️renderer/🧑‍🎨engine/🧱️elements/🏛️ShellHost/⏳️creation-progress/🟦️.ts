/** ⏳️ Documents being created for a requester: one that takes longer than `revealAfterMs` is listed with its steps until
 * it settles, and the person may cancel it. Cancel takes effect at the next step boundary; the work removes what it made.
 * @see ./🔣️.json */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

export type RunningCreationV1 = Readonly<{ id: number; name: string; done: number; total: number; cancelling: boolean }>;

/** 🛑️ What a creation the person cancelled rejects with. */
export class CreationCancelledErrorV1 extends Error {
  constructor() {
    super("artifact-creation.cancelled");
    this.name = "CreationCancelledErrorV1";
  }
}

export type CreationClockV1 = Readonly<{ setTimer: (run: () => void, delayMs: number) => unknown; clearTimer: (handle: unknown) => void }>;

export type CreationProgressV1 = Readonly<{
  run<T>(name: string, total: number, outer: AbortSignal, work: (signal: AbortSignal, step: (done: number) => void) => Promise<T>): Promise<T>;
  cancel(id: number): void;
  running(): readonly RunningCreationV1[];
  subscribe(listener: () => void): () => void;
}>;

export function createCreationProgressV1(clock: CreationClockV1, revealAfterMs: number = contract.revealAfterMs): CreationProgressV1 {
  let nextId = 0;
  let shown: readonly RunningCreationV1[] = [];
  const cancellers = new Map<number, () => void>();
  const listeners = new Set<() => void>();
  const publish = (next: readonly RunningCreationV1[]): void => {
    shown = next;
    for (const listener of [...listeners]) listener();
  };
  return Object.freeze({
    async run<T>(name: string, total: number, outer: AbortSignal, work: (signal: AbortSignal, step: (done: number) => void) => Promise<T>): Promise<T> {
      const id = ++nextId;
      const own = new AbortController();
      let row: RunningCreationV1 = { id, name, done: 0, total, cancelling: false };
      let revealed = false;
      const update = (patch: Partial<RunningCreationV1>): void => {
        row = { ...row, ...patch };
        if (revealed) publish(shown.map((entry) => (entry.id === id ? row : entry)));
      };
      const timer = clock.setTimer(() => { revealed = true; publish([...shown, row]); }, revealAfterMs);
      cancellers.set(id, () => { own.abort(new CreationCancelledErrorV1()); update({ cancelling: true }); });
      try {
        return await work(AbortSignal.any([outer, own.signal]), (done) => update({ done }));
      } catch (error) {
        throw own.signal.aborted && !outer.aborted ? own.signal.reason : error;
      } finally {
        clock.clearTimer(timer);
        cancellers.delete(id);
        if (revealed) publish(shown.filter((entry) => entry.id !== id));
      }
    },
    cancel: (id) => cancellers.get(id)?.(),
    running: () => shown,
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  });
}

/** ⏳️ The one list the shell shows. */
export const creationProgressV1: CreationProgressV1 = createCreationProgressV1({
  setTimer: (run, delayMs) => setTimeout(run, delayMs),
  clearTimer: (handle) => clearTimeout(handle as ReturnType<typeof setTimeout>),
});

const text = (label: Readonly<{ en: string; de: string }>, locale: string): string => localizedLabelTextV1(label, locale);

/** 🔤️ The line of one creation in the person's language; also the accessible name of its bar. */
export function creationLineV1(creation: Omit<RunningCreationV1, "id">, locale: string): string {
  return text(creation.cancelling ? contract.labels.cancelling : contract.labels.running, locale)
    .replace("{name}", creation.name).replace("{done}", String(creation.done)).replace("{total}", String(creation.total));
}

export function creationCancelTextV1(locale: string): string {
  return text(contract.labels.cancel, locale);
}

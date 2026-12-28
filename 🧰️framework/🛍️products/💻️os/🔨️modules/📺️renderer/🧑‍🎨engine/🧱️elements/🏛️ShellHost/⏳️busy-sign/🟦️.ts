/** ⏳️ When a change a person made takes longer than a moment, the canvas says that it is at work: what they do meanwhile
 * waits for its turn, and without a sign it would look ignored. */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

export const BUSY_SIGN_CONTRACT_V1 = contract;

/** 🗣️ The sign in the person's language. */
export const busySignTextV1 = (locale: string): string => localizedLabelTextV1(contract.text, locale);

/** ⏳️ One register of running changes: shown from the moment one of them has run for longer than the contract says. */
export function createBusySignV1(afterMs: number = contract.afterMs) {
  const listeners = new Set<() => void>();
  let late = 0;
  const change = (by: number): void => {
    late += by;
    for (const listener of [...listeners]) listener();
  };
  return Object.freeze({
    shown: (): boolean => late > 0,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    begin(): () => void {
      let counted = false, ended = false;
      const timer = setTimeout(() => { counted = true; change(1); }, afterMs);
      return () => {
        if (ended) return;
        ended = true;
        clearTimeout(timer);
        if (counted) change(-1);
      };
    },
  });
}

/** ⏳️ The busy sign of this page. */
export const busySignV1 = createBusySignV1();

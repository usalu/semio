// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/dropped-host-effects/component.ts
/** 🔔️ Makes an effect pass that the owner check discards observable. */
// #endregion 🧲️Header

import vocabulary from "./🔣️.json" with { type: "json" };
import type { InputLedgerRecordV1, InputOriginV1 } from "../🎯️input-ledger/🟦️.ts";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";

export const DROPPED_HOST_EFFECTS_CODE_V1: string = vocabulary.code;

/** 🗣️ The notice text in `locale`. */
export function droppedHostEffectsNoticeTextV1(locale: string): string {
  return localizedLabelTextV1(vocabulary.text, locale);
}

const PERSONS_ORIGINS: readonly InputOriginV1[] = ["user", "gesture", "agent"];

/** 🙋️ Whether the pass of input `inputSeq` traces back to something a person or their agent did: a pass no input caused (a
 * refresh, the start document, a program's own first check) is nobody's to miss. An input older than the ledger's history
 * counts as a person's. */
export function droppedPassIsPersonsV1(records: readonly Pick<InputLedgerRecordV1, "inputSeq" | "origin" | "causedBy">[], inputSeq: number | null): boolean {
  if (inputSeq === null) return false;
  let record = records.find((entry) => entry.inputSeq === inputSeq);
  while (record !== undefined && record.causedBy !== null) {
    const cause = record.causedBy;
    const earlier = records.find((entry) => entry.inputSeq === cause && entry.inputSeq < record!.inputSeq);
    if (earlier === undefined) break;
    record = earlier;
  }
  return record === undefined || PERSONS_ORIGINS.includes(record.origin);
}

/** 🔀️ Whether the person replaced the shown document since a pass's owner was captured (`made`), or is doing so now: what
 * the pass still asks for belongs to a view they left on purpose. */
export function leftByChoiceV1(made: number | undefined, mark: Readonly<{ running: boolean; made: number }>): boolean {
  return mark.running || (made !== undefined && made !== mark.made);
}

/** 🧾️ Reports the discarded effects: through the shell notice channel when a person's work is lost, on the console only
 * otherwise; a pass with no effect to lose, or one the person left by choice, reports nothing. */
export function reportDroppedHostEffectsV1(effects: readonly unknown[], persons: boolean, locale: string, notice: (text: string, kind: "warning", code: string) => void, leftByChoice = false): boolean {
  if (leftByChoice || effects.every((effect) => effect === "requestSync")) return false;
  if (!persons) {
    console.debug(`[os-shell] ${DROPPED_HOST_EFFECTS_CODE_V1}: ${effects.length} effect(s) of a pass no person caused`);
    return false;
  }
  notice(droppedHostEffectsNoticeTextV1(locale), "warning", DROPPED_HOST_EFFECTS_CODE_V1);
  return true;
}

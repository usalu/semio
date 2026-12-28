/** 🪤️ A program that holds its lane without any progress is stuck: after a bound the person is offered one reload, which
 * opens the stored drawing again. */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

export const STUCK_PROGRAM_CONTRACT_V1 = contract;

/** 🗣️ One sentence or label in the person's language. */
export const stuckProgramTextV1 = (locale: string, text: keyof typeof contract.texts): string => localizedLabelTextV1(contract.texts[text], locale);

/** 🏷️ What the watch of held lanes reports about one of them. */
export type HeldLaneV1 = Readonly<{ id: number; progress?: () => Readonly<{ done: number }> | undefined; stage?: () => string }>;

/** 🏭️ Follows the held lanes: `stuck` is true once one of them has not moved for the bound. */
export function createStuckWatchV1(boundMs: number = contract.stillBoundMs) {
  const seen = new Map<number, Readonly<{ standing: string; since: number }>>();
  return Object.freeze({
    stuck(held: readonly HeldLaneV1[], nowMs: number): boolean {
      for (const id of [...seen.keys()]) if (!held.some((lane) => lane.id === id)) seen.delete(id);
      return held.map((lane) => {
        const standing = `${lane.stage?.() ?? ""}|${lane.progress?.()?.done ?? ""}`, last = seen.get(lane.id);
        if (last === undefined || last.standing !== standing) {
          seen.set(lane.id, { standing, since: nowMs });
          return false;
        }
        return nowMs - last.since >= boundMs;
      }).includes(true);
    },
  });
}

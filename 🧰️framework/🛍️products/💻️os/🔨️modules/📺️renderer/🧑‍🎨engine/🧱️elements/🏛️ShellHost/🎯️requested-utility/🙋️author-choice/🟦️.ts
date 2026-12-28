/** 🙋️ Keeps the utility the author chose last against answers the program gave before it knew of that choice. Escape is answered with "back to select" only after a round trip; an author who presses Escape and the next tool key without
 * waiting would otherwise lose the new tool to that late answer. One record per shell, keyed by an object only that shell holds. */
import { nextCanvasInputOrderV1, toolChoiceForShellV1 } from "../../🧰️tool-choice/🟦️.ts";
import { gestureTurnRunningV1, runAfterGestureLanesV1 } from "../../🎯️input-ledger/🟦️.ts";

type Choice = { readonly inputSeq: number; readonly order: number };
const choices = new WeakMap<object, Map<string, Choice>>();
/** 🎹️ Carries the physical key order through the queued activation. */
export const UTILITY_CHOICE_MARK_V1 = Symbol("semio.utility.choice");

/** 👆️ Records a key choice before queued gesture input has finished. */
export function noteAuthorUtilityIntentV1(shell: object, windowId: string): number {
  const windows = choices.get(shell) ?? new Map<string, Choice>();
  const order = nextCanvasInputOrderV1();
  windows.set(windowId, { inputSeq: windows.get(windowId)?.inputSeq ?? -1, order });
  choices.set(shell, windows);
  return order;
}

/** 🚶️ A person's button press for a tool, made to wait its turn behind the gestures made before it, so that each of them is drawn with the tool it was begun with, and holding the press that follows. `undefined` for one that already stands in that order (a tool key, a
 * turn behind the lanes) or comes from a program. The register generation the button saw is dropped: the newest choice of a person wins. */
export function toolClickInTurnV1<Action extends Readonly<{ args?: unknown; provenance?: Readonly<{ origin?: string }> | undefined }>, Result>(root: object, shell: object, windowId: string, action: Action, dispatch: (inTurn: Action) => Promise<Result>): Promise<Result> | undefined {
  const args = (action.args ?? {}) as Record<PropertyKey, unknown>;
  if ((action.provenance?.origin ?? "user") !== "user" || args[UTILITY_CHOICE_MARK_V1] !== undefined || gestureTurnRunningV1(root)) return undefined;
  const { expectedGeneration: _seen, ...rest } = args;
  const mark = noteAuthorUtilityIntentV1(shell, windowId);
  return runAfterGestureLanesV1(root, () => dispatch({ ...action, args: { ...rest, [UTILITY_CHOICE_MARK_V1]: mark } }), true);
}

/** ✍️ Records that input `inputSeq` of the author chose the utility of `windowId`. */
export function noteAuthorUtilityV1(shell: object, windowId: string, inputSeq: number, mark = nextCanvasInputOrderV1()): void {
  const windows = choices.get(shell) ?? new Map<string, Choice>();
  if ((windows.get(windowId)?.inputSeq ?? -1) >= inputSeq) return;
  choices.set(shell, windows.set(windowId, { inputSeq, order: Math.max(mark, windows.get(windowId)?.order ?? 0) }));
}

/** ⏱️ Whether a utility switch that answers input `answeredSeq` comes too late: the author has chosen for this window since. An answer without a known input counts as current. */
export function utilityAnswerIsOvertakenV1(shell: object, windowId: string, answeredSeq: number | null): boolean {
  const chosen = choices.get(shell)?.get(windowId);
  return chosen !== undefined && answeredSeq !== null && (toolChoiceForShellV1(shell).releasePrecedes(answeredSeq, chosen.order) ?? answeredSeq < chosen.inputSeq);
}

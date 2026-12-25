/** 🙋️ Keeps the utility the author chose last against answers the program gave before it knew of that choice. Escape is answered with "back to select" only after a round trip; an author who presses Escape and the next tool key without
 * waiting would otherwise lose the new tool to that late answer. One record per shell, keyed by an object only that shell holds. */
const choices = new WeakMap<object, Map<string, number>>();

/** ✍️ Records that input `inputSeq` of the author chose the utility of `windowId`. */
export function noteAuthorUtilityV1(shell: object, windowId: string, inputSeq: number): void {
  const windows = choices.get(shell) ?? new Map<string, number>();
  choices.set(shell, windows.set(windowId, Math.max(inputSeq, windows.get(windowId) ?? inputSeq)));
}

/** ⏱️ Whether a utility switch that answers input `answeredSeq` comes too late: the author has chosen for this window since. An answer without a known input counts as current. */
export function utilityAnswerIsOvertakenV1(shell: object, windowId: string, answeredSeq: number | null): boolean {
  const chosen = choices.get(shell)?.get(windowId);
  return chosen !== undefined && answeredSeq !== null && answeredSeq < chosen;
}

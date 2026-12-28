/** ⏰️ Command wake: how long the command drain waits before it asks the guest again. Not at all while the guest says it
 * has work or the host owes it an acknowledgement or a deferred event, since that very turn brings it on. Only a guest
 * that reported it cannot go on and is owed nothing is left alone for one pause, or until a cancel or a new call wakes
 * the lane: what it waits for arrives from outside this lane, and every turn spends lifetime grant. */
export function commandContinuationPauseMsV1(turn: Readonly<{ status: string | undefined; owed: boolean; quietMs: number; burstMs: number; pauseMs: number; backoffMaxMs: number }>): number {
  if (turn.status === "more-work") return turn.quietMs < turn.burstMs ? 0 : Math.min(turn.backoffMaxMs, turn.pauseMs * 2 ** Math.min(4, Math.floor((turn.quietMs - turn.burstMs) / 5_000)));
  return turn.owed ? 0 : turn.pauseMs;
}

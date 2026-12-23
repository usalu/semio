import type { ArtifactState } from "../🧾️document-state/🟦️.ts";
import { setRemote } from "../🚦️document-status/🟦️.ts";
import { equalFrontiers, flushMutationsToHubIfReady } from "../📮️hub-outbox/🟦️.ts";

/** 🏁️ Goes live once the frontier reaches the required tail: the pending resume token takes effect and the outbox drains. */
export function finishCatchupIfReady(state: ArtifactState): void {
  if (!state.requiredTailFrontier || !state.frontier || !equalFrontiers(state.frontier, state.requiredTailFrontier)) return;
  state.requiredTailFrontier = null;
  if (state.pendingResumeToken !== null) state.resumeToken = state.pendingResumeToken;
  state.pendingResumeToken = null;
  setRemote(state, { kind: "live", peerCount: 0 });
  flushMutationsToHubIfReady(state);
}

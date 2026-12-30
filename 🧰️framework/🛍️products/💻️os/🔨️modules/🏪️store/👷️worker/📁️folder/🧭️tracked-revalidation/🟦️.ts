import { latestWins } from "@semio-tech/framework-async/latest-wins";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { TRACKED_LEGACY_SEND_MAXIMUM_V1, trackLegacySendV1 } from "../../📬️tracked-legacy-send/🟦️.ts";

/** 🥇️ Coalesces folder wakes while retaining each actual read, and whether it was confirmed, in the actor mutation barrier. */
export function createTrackedFolderRevalidatorV1(state: ArtifactState, read: () => Promise<boolean>): () => Promise<void> {
  const trigger = latestWins(read);
  return () => {
    let confirmed = false;
    return trackLegacySendV1(state, state.openClientInstanceId, async () => { confirmed = await trigger(); }, TRACKED_LEGACY_SEND_MAXIMUM_V1, () => confirmed);
  };
}

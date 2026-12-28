import { latestWins } from "@semio-tech/framework-async/latest-wins";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import type { DocumentBrowserActorReservation } from "../../🧷️actor-reservation/🟦️.ts";
import { TrackedWorkerTurnsV1 } from "../../📬️tracked-legacy-send/🟦️.ts";

const revalidations = new TrackedWorkerTurnsV1();
/** 🥇️ Coalesces folder wakes while retaining each actual read in the actor mutation barrier. */
export function createTrackedFolderRevalidatorV1(state: ArtifactState, read: () => Promise<void>): () => Promise<void> {
  const trigger = latestWins(read);
  return () => revalidations.adopt(state, state.openClientInstanceId, trigger());
}
/** 🪪️ Adopts reads that began before the reservation existed. */
export function transferTrackedFolderRevalidationsV1(state: ArtifactState, owner: DocumentBrowserActorReservation): void {
  revalidations.transfer(state, owner);
}

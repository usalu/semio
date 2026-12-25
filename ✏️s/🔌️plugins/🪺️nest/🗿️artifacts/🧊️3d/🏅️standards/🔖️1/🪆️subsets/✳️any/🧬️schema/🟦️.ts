/** 🧬️ nest3d artifact schema: the persisted packing problem and its placements are the artifact; solving is an inference. */

import type { Nest3dSnapshot } from "./📸️snapshot/🟦️";

export * from "./📸️snapshot/🟦️";

export interface Nest3dArtifact {
  /** 📸️ @state artifact */
  snapshot: Nest3dSnapshot;
}

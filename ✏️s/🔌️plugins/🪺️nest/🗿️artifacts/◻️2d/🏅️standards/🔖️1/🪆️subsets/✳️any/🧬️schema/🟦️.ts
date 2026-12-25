/** 🧬️ The artifact facet of `s.nest.nest2d`. */
import type { Nest2dSnapshot } from "./📸️snapshot/🟦️.ts";

/** A nesting document has no ambient state beyond its snapshot. */
export interface Nest2dArtifact {
  snapshot: Nest2dSnapshot;
}

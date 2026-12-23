/** 🔺️ Sparse diff of `edit-working-graph`. */
import type {EditWorkingGraph} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, same, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";
import type { JackDiff } from "../../../🔺️diff/🟦️.ts";

export function diff(payload: EditWorkingGraph, base: RewritingArtifact): MutationOutcome {
  const next = payload.newWorkingGraph as unknown as Record<string, unknown>;
  const current = base.workingGraph as unknown as Record<string, unknown>;
  const changed = (key: string) => !same(next[key], current[key]);
  const keys = ["schema", "name", "manifestId", "camera", "content", "query"];
  if (!keys.some(changed) && !changed("rootNodeId")) return unchanged();
  const workingGraph = Object.fromEntries(keys.map((key) => [key, changed(key) ? next[key] : null]));
  return applied({ workingGraph: { ...workingGraph, ...(changed("rootNodeId") ? { rootNodeId: next.rootNodeId ?? null } : {}) } as unknown as JackDiff });
}

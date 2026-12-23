/** ↩️ Concrete mutations of `edit-working-graph` built from the base, replayed in reverse order. */
import type {EditWorkingGraph} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: EditWorkingGraph, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "editWorkingGraph", newWorkingGraph: base.workingGraph }];
}

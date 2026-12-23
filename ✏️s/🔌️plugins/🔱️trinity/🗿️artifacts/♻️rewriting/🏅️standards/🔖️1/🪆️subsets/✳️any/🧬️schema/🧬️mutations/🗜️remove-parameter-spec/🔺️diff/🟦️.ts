/** 🪫️ Sparse diff of `remove-parameter-spec`. */
import type {RemoveParameterSpec} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { patched, removeEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: RemoveParameterSpec, base: RewritingArtifact): MutationOutcome {
  if (!base.rule.parameters.some((row) => row.name === payload.name)) return unchanged();
  return patched({ parameters: removeEntries([payload.name]) });
}

/** 🔄️ Concrete mutations of `rename-rule-variable` built from the base, replayed in reverse order. */
import type {RenameRuleVariable} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: RenameRuleVariable, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "renameRuleVariable", from: payload.to, to: payload.from }];
}

/** ♜️ Concrete mutations of `change-strategy` built from the base, replayed in reverse order. */
import type {ChangeStrategy} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: ChangeStrategy, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "changeStrategy", newStrategy: base.rule.strategy }];
}

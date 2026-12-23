/** 📌️ Sparse diff of `set-rule-layout-points`. */
import type {SetRuleLayoutPoints} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, refused, removeEntries, samePoint, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";
import { binary64Value } from "@semio-tech/framework/value/ieee754";

export function diff(payload: SetRuleLayoutPoints, base: RewritingArtifact): MutationOutcome {
  const keys = [...payload.points.map((point) => point.key), ...payload.cleared];
  if (new Set(keys).size !== keys.length || keys.includes("") || !payload.points.every((point) => Number.isFinite(binary64Value(point.x)) && Number.isFinite(binary64Value(point.y)))) return refused("mutation.invariant");
  const set = payload.points.filter((point) => !samePoint(base.ruleLayout[point.key], point)).map(({ key, x, y }) => [key, { x, y }] as const);
  const removed = payload.cleared.filter((key) => Object.hasOwn(base.ruleLayout, key));
  if (!set.length && !removed.length) return unchanged();
  return applied({ ruleLayout: { entries: { ...setEntries(set).entries, ...removeEntries<never>(removed).entries } } });
}

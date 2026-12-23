/** 🚚️ Sparse diff of `drag-rule-nodes`. */
import type {DragRuleNodes} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, refused, ruleGraphPosition, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";
import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";

export function diff(payload: DragRuleNodes, base: RewritingArtifact): MutationOutcome {
  const dx = binary64Value(payload.dx);
  const dy = binary64Value(payload.dy);
  if (!payload.targets.length || new Set(payload.targets).size !== payload.targets.length || !Number.isFinite(dx) || !Number.isFinite(dy)) return refused("mutation.invariant");
  const placed = payload.targets.flatMap((id) => {
    const point = ruleGraphPosition(base, id);
    return point ? [[id, point] as const] : [];
  });
  if (!placed.length) return refused("mutation.target-missing");
  if (dx === 0 && dy === 0) return unchanged();
  return applied({ ruleLayout: setEntries(placed.map(([id, point]) => [id, { x: binary64(binary64Value(point.x) + dx), y: binary64(binary64Value(point.y) + dy) }])) });
}

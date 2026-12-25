/** ✏️ Sparse diff of `rename-rule-variable`. */
import type {RenameRuleVariable} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, declares, isVariable, mentions, nodeOf, refused, removeEntries, renameReferences, same, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";
import { assignmentKey } from "../../../🔺️diff/🟦️.ts";
import type { MapDelta } from "@semio-tech/framework/replication/mutation/map/schema";

export function diff(payload: RenameRuleVariable, base: RewritingArtifact): MutationOutcome {
  const { from, to } = payload;
  if (!isVariable(to)) return refused("mutation.invariant");
  if (!declares(base.rule, from)) return refused("mutation.target-missing");
  if (from === to) return unchanged();
  if (declares(base.rule, to)) return refused("mutation.duplicate-id");
  if (mentions(base.rule, to) || Object.hasOwn(base.ruleLayout, to)) return refused("mutation.target-referenced");
  const renamed = (variable: string) => (variable === from ? to : variable);
  const moved = <V>(removed: string[], set: [string, V][]): MapDelta<V> => ({ entries: { ...removeEntries<V>(removed).entries, ...setEntries(set).entries } });
  const node = nodeOf(base.rule, from);
  const edges = base.rule.edges.filter((edge) => [edge.var, edge.source.node, edge.target.node].includes(from)).map((edge) => ({ ...edge, var: renamed(edge.var), source: { ...edge.source, node: renamed(edge.source.node) }, target: { ...edge.target, node: renamed(edge.target.node) } }));
  const assignments = base.rule.assignments.map((old) => ({ old, next: { var: renamed(old.var), property: old.property, expression: renameReferences(old.expression, from, to) } })).filter(({ old, next }) => !same(old, next));
  const condition = base.rule.condition === undefined ? undefined : renameReferences(base.rule.condition, from, to);
  const groups = (base.rule.groups ?? []).flatMap((group) => {
    if (group.condition === undefined) return [];
    const next = renameReferences(group.condition, from, to);
    return next === group.condition ? [] : ([[group.name, { name: group.name, condition: next }]] as [string, typeof group][]);
  });
  const point = base.ruleLayout[from];
  return applied({
    rule: {
      ...(node ? { nodes: moved([from], [[to, { ...node, var: to }]]) } : {}),
      ...(edges.length ? { edges: moved(edges.some((edge) => edge.var === to) ? [from] : [], edges.map((edge) => [edge.var, edge])) } : {}),
      ...(condition !== base.rule.condition ? { condition: condition! } : {}),
      ...(groups.length ? { groups: setEntries(groups) } : {}),
      ...(assignments.length ? { assignments: moved(assignments.filter(({ old, next }) => old.var !== next.var).map(({ old }) => assignmentKey(old.var, old.property)), assignments.map(({ next }) => [assignmentKey(next.var, next.property), next])) } : {}),
    },
    ruleLayout: point ? moved([from], [[to, point]]) : null,
  });
}

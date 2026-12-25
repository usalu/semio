/** 🧺️ The group rules on the shared corpus, checked against d3-hierarchy and graphlib as independent readers of the resulting forest. */
import { expect, test } from "bun:test";
import { stratify } from "d3-hierarchy";
import { Graph, alg } from "graphlib";
import Ajv from "ajv";
import groupFrames from "../../🧬️mutations/🧺group-frames/🧬️schema/🔣️.json";
import ungroupFrames from "../../🧬️mutations/🪓ungroup-frames/🧬️schema/🔣️.json";
import renameGroup from "../../🧬️mutations/🔖rename-group/🧬️schema/🔣️.json";
import addGroupFrames from "../../🧬️mutations/🧷add-group-frames/🧬️schema/🔣️.json";
import setPageGroups from "../../🧬️mutations/🧱set-page-groups/🧬️schema/🔣️.json";
import corpus from "../../../🧪️tests/🧫️fixtures/🧺️groups/🔣️.json";
import { layoutArtifactFromNativeJson } from "../../../🚪️io/📝️text/📸️snapshot/🪪️native-json/🟦️.ts";
import { layoutMutationFromNativeJson } from "../../🧬️mutations/🪪️native-json/🟦️.ts";
import { evaluateLayoutMutation } from "../../🧬️mutations/⚙️evaluate/🟦️.ts";
import { applyLayoutDiff } from "../../🔺️diff/🧮️diff-apply-and-algebra/🟦️.ts";
import type { FrameGroup } from "../../📸️snapshot/🟦️.ts";

const ajv = new Ajv({ strict: false, validateFormats: false });
const payloads = { GroupFrames: ajv.compile(groupFrames), UngroupFrames: ajv.compile(ungroupFrames), RenameGroup: ajv.compile(renameGroup), SetPageGroups: ajv.compile(setPageGroups), AddGroupFrames: ajv.compile(addGroupFrames) };

test("every group payload of the corpus satisfies its JSON schema", () => {
  let checked = 0;
  for (const row of corpus.cases) for (const [name, payload] of Object.entries(row.mutation)) {
    const validate = payloads[name as keyof typeof payloads];
    if (!validate || (payload as { targets?: string[] }).targets?.length === 0) continue;
    expect(validate(payload), JSON.stringify(validate.errors)).toBe(true);
    checked++;
  }
  expect(checked).toBeGreaterThan(20);
});

interface Node { id: string; parent: string | null }

function forest(groups: readonly FrameGroup[]): string[] {
  const nodes: Node[] = [{ id: "page", parent: null }, ...groups.map(held => ({ id: `group:${held.id}`, parent: held.parentId === null ? "page" : `group:${held.parentId}` })), ...groups.flatMap(held => held.frameIds.map(id => ({ id: `frame:${id}`, parent: `group:${held.id}` })))];
  const root = stratify<Node>().id(node => node.id).parentId(node => node.parent)(nodes);
  const graph = new Graph();
  for (const node of nodes) if (node.parent !== null) graph.setEdge(node.parent, node.id);
  expect(alg.isAcyclic(graph)).toBe(true);
  for (const node of root.descendants()) if (node.data.id.startsWith("group:")) expect(node.leaves().every(leaf => leaf.data.id.startsWith("frame:"))).toBe(true);
  return root.descendants().filter(node => node.data.id.startsWith("group:")).map(node => `${node.data.id} ${node.leaves().map(leaf => leaf.data.id).sort().join(",")}`).sort();
}

for (const row of corpus.cases) test(row.name, () => {
  const base = layoutArtifactFromNativeJson(row.before), mutation = layoutMutationFromNativeJson(row.mutation);
  const outcome = evaluateLayoutMutation(base, mutation);
  if (!row.accepted) {
    expect(outcome.messages.map(message => message.code)).toEqual([row.code!]);
    expect(applyLayoutDiff(base, outcome.diff)).toEqual(base);
    return;
  }
  const after = applyLayoutDiff(base, outcome.diff), groups = after.pages[0]!.groups ?? [];
  expect(groups).toEqual(row.groups as FrameGroup[]);
  forest(groups);
  let state = after;
  for (const step of [...outcome.inverse].reverse()) state = applyLayoutDiff(state, evaluateLayoutMutation(state, step).diff);
  expect(state).toEqual(base);
});

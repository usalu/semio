import { expect, test } from "bun:test";
import { nodeGraphHoverActionArgs, nodeGraphSelectionActionArgs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧰️graph-core/🟦️.ts";

test("graph picks carry the granularities the scene declares and drop the ones it omits", () => {
  const domain = { id: "architect", nodeTargetPrefix: "", nodeGranularity: "entity", edgeTargetPrefix: "", handleTargetPrefix: "" };
  const picked = nodeGraphSelectionActionArgs(domain, { nodeIds: ["room"], edgeIds: ["wall"] })!;
  expect(JSON.parse(picked.targets)).toEqual([{ granularity: "entity", id: "room" }]);
  expect(JSON.parse(nodeGraphHoverActionArgs(domain, "room")!.targets)).toEqual([{ granularity: "entity", id: "room" }]);
  expect(JSON.parse(nodeGraphHoverActionArgs(domain, null, null, "wall")!.targets)).toEqual([]);
});

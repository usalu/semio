/** ⌨️ A utility's tooltip names its chord; one without a chord keeps its bare label. */
import { expect, test } from "bun:test";
import { deriveUtilityNodes } from "../../🟦️.ts";

test("the tooltip carries the chord and the label does not", () => {
  const nodes = deriveUtilityNodes("editor", [{ id: "wall", label: "Wall", iconId: "square", shortcut: "W" }, { id: "slab", label: "Slab", iconId: "square" }]);
  expect(nodes.map((node) => node.kind === "toggle" && [node.label, node.title])).toEqual([["Wall", "Wall (W)"], ["Slab", "Slab"]]);
});

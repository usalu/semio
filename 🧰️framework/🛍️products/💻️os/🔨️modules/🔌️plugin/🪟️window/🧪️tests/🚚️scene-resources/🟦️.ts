import { expect, test } from "bun:test";
import Ajv from "ajv";
import { sort } from "d3-array";
import fixture from "./🔣️.json" with { type: "json" };
import budget from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json" with { type: "json" };
import resource from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧬️schema/🔣️.json" with { type: "json" };

test("independent medium-lane budget oracle", () => {
  const schema = { type: "object", required: ["meshByte", "instanceByte", "bytesEach", "maximumInlinePageCredits"], properties: { meshByte: { const: "m" }, instanceByte: { const: "i" }, bytesEach: { type: "integer", minimum: 1 }, maximumInlinePageCredits: { const: 1 } }, additionalProperties: false };
  expect(new Ajv().validate(schema, fixture.mediumLanes)).toBe(true);
  const { textMaxBytes, fixedListItems, documentNodes, treeFixedHeadroom } = budget.const;
  const width = (textMaxBytes - 3) * (1 + fixedListItems);
  const pageNodes = 1 + Math.ceil((resource.const.pageBytes + 3) / width);
  const costs = [fixture.mediumLanes.meshByte, fixture.mediumLanes.instanceByte].map(byte => 1 + Math.ceil(new TextEncoder().encode(byte.repeat(fixture.mediumLanes.bytesEach)).length / width) - 2);
  const allTreeCredit = documentNodes - 1 - treeFixedHeadroom - (1 + 3 + pageNodes) - 3;
  const choose = (credit: number) => sort(costs).filter(cost => { if (cost > credit) return false; credit -= cost; return true; });
  expect(choose(allTreeCredit)).toEqual(costs);
  expect(choose(pageNodes * fixture.mediumLanes.maximumInlinePageCredits)).toEqual([]);
});

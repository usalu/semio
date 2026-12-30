import { expect, test } from "bun:test";
import receipt from "./committed-grid-reveal-fixture.json";
import { tableCellPickV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts";

test("proposed receipt points to the exact current table wire", () => {
  const parsed = tableCellPickV1(receipt.receipt.pick);
  expect(parsed).toEqual({row:200,column:12,window:"grid",table:"xlsx-sheet-rId1-grid",scope:"rId1!M201"});
  expect(parsed?.window).toBe(receipt.receipt.windowId);
});

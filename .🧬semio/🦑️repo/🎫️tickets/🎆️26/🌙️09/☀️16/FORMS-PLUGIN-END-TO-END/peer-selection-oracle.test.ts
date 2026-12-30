import { expect, test } from "bun:test";
import { tableCellPickV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts";

test("scoped table identity selects only the matching table and cell", () => {
  const id = "table-cell:6:1:3:4:wingridrId2!B7";
  const pick = tableCellPickV1(id);
  expect(pick).toEqual({ row: 6, column: 1, window: "win", table: "grid", scope: "rId2!B7" });
  const matches = (table: string | null, key: string) => id === key || (table !== null && pick?.table === table && pick.scope === key);
  expect([matches("grid", "rId2!B7"), matches("other", "rId2!B7"), matches("grid", "rId2!B8"), matches(null, "rId2!B7")]).toEqual([true, false, false, false]);
});

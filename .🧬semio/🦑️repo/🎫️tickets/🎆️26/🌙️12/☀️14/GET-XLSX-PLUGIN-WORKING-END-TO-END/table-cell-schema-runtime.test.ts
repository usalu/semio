import { expect, test } from "bun:test";
import { activeTableCellV1, tableCellPickV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts";

test("current table-cell fixture follows the production renderer", async () => {
  const path = "🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json";
  const fixture = await Bun.file(path).json();
  for (const { id, ...pick } of fixture.cases) expect(tableCellPickV1(id)).toEqual(pick);
  for (const row of fixture.selection) expect(activeTableCellV1(row.ids, row.window)?.id ?? null).toBe(row.active);
  for (const id of fixture.invalid) expect(tableCellPickV1(id)).toBeNull();
});

import { expect, test } from "bun:test";
import { tableCellPickV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json" with { type: "json" };

test("cell addresses retain the full operation and reject malformed wire values", () => {
  for (const { id, ...fields } of fixture.cases) {
    expect(tableCellPickV1(id)).toEqual({ ...fields });
  }
  for (const id of fixture.invalid) expect(tableCellPickV1(id)).toBeNull();
});

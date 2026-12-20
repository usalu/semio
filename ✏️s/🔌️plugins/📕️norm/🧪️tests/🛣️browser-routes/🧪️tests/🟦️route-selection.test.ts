import { expect, test } from "bun:test";
import table from "../🧫️fixtures/🔣️.json";
import { selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";

test("absent or empty route filters select every standard", () => {
  expect(selectNormRoutesV1(table.routes, {})).toEqual(table.routes);
  expect(selectNormRoutesV1(table.routes, { NORM_ROUTE_IDS: "" })).toEqual(table.routes);
});

for (const { input, expected } of table.routeSelections) {
  test(`route selection for ${JSON.stringify(input)}`, () => {
    const select = () => selectNormRoutesV1(table.routes, { NORM_ROUTE_IDS: input }).map(row => row.id);
    if (expected === "empty") expect(select).toThrow("Norm route selection contains no route ids");
    else if (expected === "unknown") expect(select).toThrow("Unknown Norm routes");
    else expect(select()).toEqual(expected);
  });
}

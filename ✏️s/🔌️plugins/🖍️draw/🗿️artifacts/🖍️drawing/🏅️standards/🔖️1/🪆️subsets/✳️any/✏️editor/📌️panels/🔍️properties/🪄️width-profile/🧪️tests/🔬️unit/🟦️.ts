/** 🧪️ The stop rows against the shared cases; `lodash` independently compares them. */
import { expect, test } from "bun:test";
import { isEqual } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { widthProfileRows } from "../../🟦️.ts";

test("rows match the shared cases", () => {
  for (const row of fixture.cases) expect(isEqual(widthProfileRows(row.stops.map(([at, left, right]) => ({ at: at!, left: left!, right: right! }))), row.rows)).toBe(true);
});

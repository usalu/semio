/** 🌡️ The shared quantity display cases: temperatures are held in kelvin, an absolute one is shown in °C and a difference in kelvin. */
import { expect, test } from "bun:test";
import { parseQuantityKind } from "../../../../../⚖️compliance/🧬️schema/🟦️.ts";
import cases from "./quantity-display.json" with { type: "json" };

test("temperature cases name a declared kind and agree with the platform number format", () => {
  const format = new Intl.NumberFormat("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: false });
  const rows = cases.filter(row => "kind" in row) as { kind: string; si: number; display: string }[];
  expect(rows.map(row => row.kind)).toContain("TemperatureDifference");
  for (const row of rows) {
    const kind = parseQuantityKind(row.kind, "kind");
    expect(row.display).toBe(kind === "Temperature" ? `${format.format(row.si - 273.15)} °C` : `${format.format(row.si)} K`);
  }
});

import { expect, test } from "bun:test";
import cases from "./wfc-mobile-switch-cases.json" with { type: "json" };
import { switchedDocumentV1 } from "./wfc-mobile-switch.ts";
test("requires a newer commit, retired cover and changed stable document frame", () => {
  for (const row of cases.cases) expect(switchedDocumentV1(row)).toBe(row.expected);
});

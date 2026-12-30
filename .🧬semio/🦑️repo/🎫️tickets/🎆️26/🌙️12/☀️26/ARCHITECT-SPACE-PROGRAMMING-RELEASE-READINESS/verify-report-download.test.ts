import { expect, test } from "bun:test";
import cases from "./report-download-gate-cases.json" with { type: "json" };
import { requireSelectedReportTextV1 } from "./verify-report-download.ts";

test("the selected Architect report carries its localized heading and exact visible bullet", () => {
  for (const row of cases) {
    const verify = () => requireSelectedReportTextV1(Buffer.from(row.bytes, "utf8"), row.heading, row.bullet);
    if (row.valid) expect(verify).not.toThrow();
    else expect(verify).toThrow();
  }
  expect(() => requireSelectedReportTextV1(Uint8Array.of(0xff), "Übersicht", "6 Räume")).toThrow();
});

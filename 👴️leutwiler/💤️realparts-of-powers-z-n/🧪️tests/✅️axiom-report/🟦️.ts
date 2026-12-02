import { expect, test } from "bun:test";
import vectors from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { verifyAxiomReports } from "../../🧘️lean/✅️axiom-report/🟦️.ts";

for (const row of vectors) test(row.id, () => {
  const verify = () => verifyAxiomReports(row.reports.join("\r\n"), row.theorems);
  if ("error" in row) expect(verify).toThrow(row.error);
  else expect(verify()).toEqual(row.reports);
});

/** ⏱️ Checks the declared finite identity budget without initializing the build gate. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { admittedMcpIdentityV1, mcpIdentityBudgetV1 } from "../mcp-identity-timeout.ts";
import cases from "./mcp-identity-admission.json" with { type: "json" };

test("declared admission and compute budgets bind independently", async () => {
  expect(mcpIdentityBudgetV1).toEqual({ admissionMilliseconds: 30000, computeMilliseconds: 30000 });
  using db = new Database(":memory:");
  const oracle = db.query("SELECT CASE WHEN ?1 THEN 'cancelled' WHEN ?4 >= ?5 OR ?2 >= ?3 THEN 'timeout' ELSE 'identity' END AS result, CASE WHEN ?1 OR ?4 >= ?5 THEN 0 ELSE 1 END AS starts");
  for (const row of cases) {
    const controller = new AbortController(); let starts = 0;
    const delay = (ms: number, signal: AbortSignal) => new Promise<void>((resolve, reject) => {
      const timer = setTimeout(resolve, ms);
      signal.addEventListener("abort", () => { clearTimeout(timer); reject(signal.reason); }, { once: true });
    });
    const work = admittedMcpIdentityV1(controller.signal, { admissionMilliseconds: row.admission, computeMilliseconds: row.budget }, async (signal, body) => { await delay(row.wait, signal); return body(); }, async signal => { starts++; await delay(row.compute, signal); return "identity"; });
    if (row.cancel) setTimeout(() => controller.abort(Error("cancelled")), 5);
    const observed = { result: await work.then(value => value ?? "timeout", () => "cancelled"), starts };
    expect(observed, row.name).toEqual(oracle.get(Number(row.cancel), row.compute, row.budget, row.wait, row.admission));
  }
});

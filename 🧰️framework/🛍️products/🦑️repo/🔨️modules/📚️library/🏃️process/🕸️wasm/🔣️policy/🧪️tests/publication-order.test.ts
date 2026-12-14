import { expect, test } from "bun:test";
import { validateAndPublishWasmV1 } from "../📤️publication/🟦️.ts";

import fixture from "./publication-order.json" with { type: "json" };

for (const row of fixture.cases) test("WASM publication applies the configured commit check: " + row.id, async () => {
  const trace: string[] = [];
  let published = false;
  let checks = 0;
  const execute = validateAndPublishWasmV1(
    async () => { trace.push("consumer"); if (row.refuses === "consumer") throw Error("consumer"); return 42; },
    async () => {
      trace.push("recheck");
      if (++checks === 1 && row.refuses === "check") throw Error("check");
      if (checks === 2 && row.refuses === "commit") throw Error("commit");
    },
    async beforeCommit => {
      trace.push("stage");
      await beforeCommit();
      published = true;
      trace.push("publish");
    },
  );
  if (row.refuses) await expect(execute).rejects.toThrow(row.refuses);
  else expect(await execute).toBe(42);
  expect(trace).toEqual(row.trace);
  expect(published).toBe(row.published);
});

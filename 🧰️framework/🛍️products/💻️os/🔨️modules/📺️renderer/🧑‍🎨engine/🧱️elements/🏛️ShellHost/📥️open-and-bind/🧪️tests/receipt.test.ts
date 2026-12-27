import { expect, test } from "bun:test";
import rows from "./receipt.json" with { type: "json" };
import type { InputOutcomeV1 } from "../../🎯️input-ledger/🟦️.ts";
import { dispatchNaturalBindV1 } from "../receipt.ts";

for (const row of rows) test(`natural bind ${row.name}`, async () => {
  const owner = { session: "original" };
  const args = { value: "doc!dialect" };
  const calls: unknown[] = [];
  const operation = dispatchNaturalBindV1(owner, "select", args, async (...call) => {
    calls.push(call);
    return row.outcome as InputOutcomeV1;
  });
  if (row.accepted) await expect(operation).resolves.toBeUndefined();
  else await expect(operation).rejects.toThrow();
  expect(calls).toEqual([[owner, "select", args]]);
  expect((calls[0] as unknown[])[0]).toBe(owner);
});

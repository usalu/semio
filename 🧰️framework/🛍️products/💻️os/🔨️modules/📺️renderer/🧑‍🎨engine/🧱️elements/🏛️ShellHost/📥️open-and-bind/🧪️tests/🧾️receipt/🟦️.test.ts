import { expect, test } from "bun:test";
import type { InputOutcomeV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { dispatchNaturalBindV1 } from "../../receipt.ts";
import fixture from "./🔣️.json" with { type: "json" };

test.each(fixture.cases)("settles a natural-file bind with a $outcome.kind receipt", async ({ outcome, error }) => {
  const original = { instanceId: 7 };
  const replacement = { instanceId: 8 };
  const owner = "reason" in outcome && outcome.reason === "owner-mismatch" ? replacement : original;
  const args = { value: "artifact-ref" };
  const result = dispatchNaturalBindV1(owner, "bind", args, (target, action, values) => {
    expect(target).toBe(owner);
    expect(action).toBe("bind");
    expect(values).toBe(args);
    return Promise.resolve(outcome as InputOutcomeV1);
  });
  if (error === null) await expect(result).resolves.toBeUndefined();
  else await expect(result).rejects.toThrow(error);
});

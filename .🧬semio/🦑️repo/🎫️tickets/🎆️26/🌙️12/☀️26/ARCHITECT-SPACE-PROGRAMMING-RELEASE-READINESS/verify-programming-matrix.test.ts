import { expect, test } from "bun:test";
import fixture from "./production-browser-matrix.json" with { type: "json" };
import { verifyProgrammingMatrixV1 } from "./verify-programming-matrix.ts";

test.each(fixture.cases)("staged browser order and refusal: $refusal", async ({ root, refusal, runs }) => {
  const started: string[][] = [];
  const failure = new Error("Engine refused");
  const verification = verifyProgrammingMatrixV1(root, async (check, acceptedRoot) => {
    expect(acceptedRoot).toBe(root);
    started.push([check.engine, check.script]);
    if (check.engine === refusal) throw failure;
  });
  if (refusal) await expect(verification).rejects.toBe(failure);
  else await verification;
  expect(started).toEqual(runs);
});

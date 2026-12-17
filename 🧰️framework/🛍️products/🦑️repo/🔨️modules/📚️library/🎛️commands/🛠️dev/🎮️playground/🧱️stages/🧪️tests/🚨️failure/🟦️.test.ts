import { expect, test } from "bun:test";
import { playgroundStageFailureV1 } from "../../🟦️.ts";

test("playground stage diagnostics preserve the body and cleanup causes", () => {
  const failure = new AggregateError([new Error("descriptor source refused"), new Error("lease close refused")], "descriptor stage failed");
  const result = playgroundStageFailureV1(failure, {});
  expect(result.code).toBe(1);
  expect(result.text).toContain("descriptor source refused");
  expect(result.text).toContain("lease close refused");
});

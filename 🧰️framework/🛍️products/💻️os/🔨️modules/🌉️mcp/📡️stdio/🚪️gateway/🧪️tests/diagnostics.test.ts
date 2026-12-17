import { expect, test } from "bun:test";
import fixture from "./diagnostics.json";
import { describeMcpFailureV1 } from "../🟦️.ts";

test("formats bounded authored causes", () => {
  expect(describeMcpFailureV1(new Error("outer", { cause: new Error("refusal", { cause: fixture.diagnostic }) }))).toBe(fixture.expected);
  const cycle = new Error("same");
  cycle.cause = cycle;
  expect(describeMcpFailureV1(cycle)).toBe("same");
  expect(describeMcpFailureV1({ secret: "SECRET" })).toBe("[object Object]");
  expect(describeMcpFailureV1(new Error("[script] {progress}\n  failure\n details"))).toBe("failure | details");
});

import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { argumentsV1, producerRunsV1 } from "./bim-producer-recursion-smoke.ts";

test("the process probe requires an absolute launcher and an exact digest", () => {
  expect(argumentsV1(["--binary", resolve("repo"), "--sha256", "a".repeat(64)]).digest).toBe("a".repeat(64));
  for (const args of [[], ["--binary", "repo", "--sha256", "a".repeat(64)], ["--binary", resolve("repo"), "--sha256", "bad"]]) expect(() => argumentsV1(args)).toThrow();
});

test("the process probe detects repeated exact producer starts", () => {
  const row = "[repo cargo] Generated source producer ui-contract runs: no record of an earlier run\n";
  expect(producerRunsV1(row)).toBe(1);
  expect(producerRunsV1(row + row)).toBe(2);
  expect(producerRunsV1("Generated source producer ui-contract-other runs: no record\n")).toBe(0);
});

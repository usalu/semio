import { expect, test } from "bun:test";
import fixture from "./raster-stage-contract.json" with { type: "json" };
import { completeRasterStage, parseRasterStageArgs } from "./raster-stage-flow.ts";

for (const scenario of fixture.cases) test("staging " + scenario.args.join(" "), async () => {
  const options = parseRasterStageArgs(scenario.args);
  expect(options).toEqual({ distribution: "dist", checkout: "checkout", proofOnly: scenario.proofOnly, ...(scenario.baseline ? { baseline: scenario.baseline } : {}) });
  const events: string[] = [];
  await completeRasterStage(options.proofOnly, {
    release: async () => { events.push("release"); },
    publish: async () => { events.push("publish"); },
  });
  expect(events).toEqual(scenario.events);
});

test("a failed release cannot publish", async () => {
  const events: string[] = [];
  await expect(completeRasterStage(false, {
    release: async () => { events.push("release"); throw new Error("failed release"); },
    publish: async () => { events.push("publish"); },
  })).rejects.toThrow("failed release");
  expect(events).toEqual(["release"]);
});

test("invalid arguments are rejected", () => {
  for (const args of [[], ["dist"], ["dist", "checkout", "--unknown"], ["dist", "checkout", "--baseline="], ["dist", "checkout", "--proof-only", "--baseline=previous.json"]]) {
    expect(() => parseRasterStageArgs(args)).toThrow();
  }
});

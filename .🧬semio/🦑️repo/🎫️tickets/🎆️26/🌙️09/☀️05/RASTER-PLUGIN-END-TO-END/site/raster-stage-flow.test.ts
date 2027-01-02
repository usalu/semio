import { expect, test } from "bun:test";
import fixture from "./raster-stage-contract.json" with { type: "json" };
import { resolve } from "node:path";
import { completeRasterStage, parseRasterStageArgs, rasterChainPagesArgs } from "./raster-stage-flow.ts";

for (const scenario of fixture.cases) test("staging " + scenario.args.join(" "), async () => {
  const options = parseRasterStageArgs(scenario.args);
  expect(options).toEqual({ distribution: "dist", checkout: "checkout", proofOnly: scenario.proofOnly, ...(scenario.baseline ? { baseline: scenario.baseline } : {}), ...("prepareOnly" in scenario ? {prepareOnly: true} : {}) });
  const events: string[] = [];
  await completeRasterStage(options.proofOnly || options.prepareOnly === true, {
    clipboard: async () => { events.push("clipboard"); },
    release: async () => { events.push("release"); },
    browser: async (engine) => { events.push(engine); },
    evidence: async () => { events.push("evidence"); },
    publish: async () => { events.push("publish"); },
  });
  expect(events).toEqual(scenario.events);
});

for (const fixtureCase of fixture.failures) test(`a failed ${fixtureCase.gate} gate cannot publish`, async () => {
  const events: string[] = [];
  const gate = async (name: string) => {
    events.push(name);
    if (name === fixtureCase.gate) throw new Error(`failed ${name}`);
  };
  await expect(completeRasterStage(false, {
    clipboard: () => gate("clipboard"),
    release: () => gate("release"),
    browser: gate,
    evidence: () => gate("evidence"),
    publish: () => gate("publish"),
  })).rejects.toThrow(`failed ${fixtureCase.gate}`);
  expect(events).toEqual(fixtureCase.events);
});

test("invalid arguments are rejected", () => {
  for (const args of [[], ["dist"], ["dist", "checkout", "--unknown"], ["dist", "checkout", "--baseline="], ["dist", "checkout", "--proof-only", "--baseline=previous.json"]]) {
    expect(() => parseRasterStageArgs(args)).toThrow();
  }
});

for (const row of fixture.chain) test(`chain ${row.stage} ${row.pages ?? "without Pages"} ${row.baseline ?? ""}`, () => {
  const local = (value: string | undefined) => value && !value.startsWith("--") ? resolve(value) : value;
  const args = [row.stage as "proof" | "release", row.distribution, local(row.pages), local(row.baseline)] as const;
  if (!row.expected) {
    expect(() => rasterChainPagesArgs(...args)).toThrow();
    return;
  }
  expect(rasterChainPagesArgs(...args)).toEqual(row.expected.map((value, index) =>
    index === 1 ? resolve(value) : value.startsWith("--baseline=") ? "--baseline=" + resolve(value.slice(11)) : value));
});

import { expect, test } from "bun:test";
import Ajv from "ajv";
import { playgroundReleaseSourceScopeV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🎯️release-source.mjs";
import schema from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json" with { type: "json" };
import { parseDevContribution } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import flowFixture from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/flow.json" with { type: "json" };
import fixture from "./release-source-cases.json" with { type: "json" };

test("the release observes declared entries for a factory-free contribution", () => {
  const semioSchema = { $defs: schema.$defs, ...schema.$defs.Task.properties.metadata.properties.semio };
  const validate = new Ajv({ strict: false }).compile(semioSchema);
  const contribution = parseDevContribution({ ...fixture.contribution, browserSessionFactories: [] });
  const owned = playgroundReleaseSourceScopeV1(contribution);
  expect(owned.inputs).toEqual(fixture.base);
  expect(owned.metadata.semio).toEqual({ sourceInputObservation: "freshness", runtimeSourceEntries: fixture.entries });
  expect(validate(owned.metadata.semio)).toBe(true);
});

test("Flow uses its declared factory-free release scope and publishes its owned site declaration", async () => {
  const declaration = await Bun.file(new URL("../../../../../../../../" + flowFixture.contribution, import.meta.url)).json();
  const contribution = parseDevContribution(declaration);
  const defaults = { inputs: fixture.base, metadata: { semio: { orchestrator: true } } };
  expect(playgroundReleaseSourceScopeV1(undefined)).toEqual(defaults);
  expect(playgroundReleaseSourceScopeV1(contribution)).toEqual({ inputs: fixture.base, metadata: { semio: { sourceInputObservation: "freshness", runtimeSourceEntries: [contribution.releaseViteConfig ?? contribution.viteConfig, contribution.browserEntry].map(path => "{workspaceRoot}/" + path) } } });
  expect(contribution.site).toBe(flowFixture.site);
});

test("the contribution parser rejects invalid paths and entries outside its owner", () => {
  for (const browserEntry of fixture.invalid) {
    expect(() => parseDevContribution({ ...fixture.contribution, browserEntry })).toThrow("Invalid development owner path");
  }
  expect(() => parseDevContribution({ ...fixture.contribution, browserEntry: fixture.outsideOwner })).toThrow("Development entry escapes its owner");
});

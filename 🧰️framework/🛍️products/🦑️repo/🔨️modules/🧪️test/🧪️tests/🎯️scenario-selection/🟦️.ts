/** 🎯️ Exact expanded scenarios preserve cumulative levels and refuse invalid selections. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { parseFeature } from "../../../../../../📦️packages/🟦️typescript/🧪️test/🥒️gherkin/🟦️.ts";
import { selectScenarios, readScenarioSelector, scenarioCacheIdentity } from "../../🎬️execution-plan/🟦️.ts";
import fixture from "../🧫️fixtures/🎯️scenario-selection/🔣️.json";

const reference = new Ajv().compile(fixture.schema);
for (const row of fixture.cases) test(row.scenario + " " + row.level, () => {
  expect(reference({scenario: row.scenario, level: row.level})).toBe(row.accepted);
  if (row.accepted) expect(selectScenarios(fixture.scenarios, row.level, row.scenario).map(item => item.id)).toEqual(row.expected as string[]);
  else expect(() => selectScenarios(fixture.scenarios, row.level, row.scenario)).toThrow(row.error);
});
test("no selector preserves cumulative levels and cache identity", () => {
  expect(selectScenarios(fixture.scenarios, "long").map(item => item.id)).toEqual(["quick", "annual-energy-600", "annual-energy-610"]);
  expect(scenarioCacheIdentity("base")).toBe("base");
  expect(scenarioCacheIdentity("base", "annual-energy-600")).not.toBe(scenarioCacheIdentity("base", "annual-energy-610"));
});
test("scenario flag requires one value", () => {
  expect(readScenarioSelector([])).toBeUndefined();
  expect(readScenarioSelector(["--scenario", "annual-energy-600"])).toBe("annual-energy-600");
  for (const args of [["--scenario"], ["--scenario", "--case"], ["--scenario", "a", "--scenario", "b"]]) expect(() => readScenarioSelector(args)).toThrow();
});

test("selects one expanded Gherkin example", () => {
  const feature = parseFeature(readFileSync(new URL("../🧫️fixtures/🎯️scenario-selection/🥒️.feature", import.meta.url), "utf8"));
  expect(selectScenarios(feature.scenarios, "long", "annual-energy-600").map(item => item.id)).toEqual(["annual-energy-600"]);
});


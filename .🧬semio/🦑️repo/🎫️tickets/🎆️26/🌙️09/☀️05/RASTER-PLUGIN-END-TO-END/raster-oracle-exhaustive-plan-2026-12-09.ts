import assert from "node:assert/strict";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { parseFeature } from "../../../../../../../🧰️framework/🔨️modules/🧪️test/🥒️gherkin/🟦️.ts";

const checkout = process.cwd();
const original = JSON.parse(await readFile(resolve(process.argv[2]!), "utf8"));
const feature = parseFeature(await readFile(join(checkout, original.featurePath), "utf8"));
assert.deepEqual(feature.errors, []);
const work = join(import.meta.dir, "🗑️generated", "oracle-exhaustive");
const resultsPath = join(work, "results.jsonl");
const planPath = join(work, "plan.json");
const knownUris = new Set(original.inputs.map((input: { uri: string }) => input.uri));
const scenarios = feature.scenarios.filter(scenario => scenario.platforms.length === 0 || scenario.platforms.includes(original.platform));
const base = new Set(original.scenarios.map((scenario: { id: string }) => scenario.id));
assert([...base].every(id => scenarios.some(scenario => scenario.id === id)));
assert(scenarios.some(scenario => scenario.level === "exhaustive"));
for (const step of [...feature.background, ...scenarios.flatMap(scenario => scenario.steps)]) {
  for (const [uri] of step.text.matchAll(/(?:shared|asset):\/\/[^\s]+/g)) assert(knownUris.has(uri), uri);
}
await mkdir(dirname(planPath), { recursive: true });
await writeFile(planPath, JSON.stringify({
  ...original, level: "exhaustive", background: feature.background, scenarios,
  workDir: work, outputDir: work, artifactDir: work, resultsPath,
}));
console.log(JSON.stringify({ planPath, ids: scenarios.filter(scenario => scenario.level === "exhaustive").map(scenario => scenario.id), total: scenarios.length }));

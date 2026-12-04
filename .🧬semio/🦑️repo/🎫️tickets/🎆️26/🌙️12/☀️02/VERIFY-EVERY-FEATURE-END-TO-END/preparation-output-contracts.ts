import assert from "node:assert/strict";
import { dirname } from "node:path/posix";
import { Database } from "bun:sqlite";
import contract from "./preparation-output-contracts.json";
import { braceExpandV1, graphLawSegmentsV1, graphLawsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

const root = new URL("../../../../../../../", import.meta.url);
const source = "✏️s/🔌️plugins/";
const energy = source + "🔋️energy/🗿️artifacts/🔋️model";
const remodel = source + "📸️remodel/🗿️artifacts/📸️remodeling";
const platform = "🏅️standards/🔖️1/🪆️subsets/✳️any";
const relativeManifest = "📦️packages/🦀️rust/📋️project.json";
const energyManifest = energy + "/" + relativeManifest;
const remodelManifest = remodel + "/" + relativeManifest;
const projects = await Promise.all([energyManifest, remodelManifest].map(async manifest => ({
  ...await Bun.file(new URL(manifest, root)).json(), manifest, root: dirname(manifest),
})));
const named = (project: typeof projects[number], name: string) => project.targets[name].outputs ?? [];
const paths = (project: typeof projects[number], name: string) => named(project, name)
  .flatMap(braceExpandV1).map((output: string) => graphLawSegmentsV1(output, project.root).join("/")).sort();

using oracle = new Database(":memory:");
const expectedPaths = oracle.query<{ path: string }, [string, string, string, string]>(`
  SELECT ?1 || value || '/🔋️model.json' AS path FROM json_each(?3)
  UNION ALL
  SELECT ?2 || value || '/🗣️.dsl.semio' FROM json_each(?3)
  UNION ALL SELECT ?4 ORDER BY path
`).all(contract.bestestFixture, contract.bestestAsset, JSON.stringify(contract.bestestCases), contract.bestestDemo)
  .map(row => energy + "/" + platform + "/" + row.path);
const remodelPath = remodel + "/" + contract.remodelOutput;
for (const leaf of [...expectedPaths, remodelPath]) {
  assert.ok(await Bun.file(new URL(leaf, root)).exists(), "Missing publication target " + leaf);
}
const actualEnergy = paths(projects[0], "test-bestest-regenerate");
const actualRemodel = paths(projects[1], "composition-prepare");
const recipeRoot = dirname(remodelManifest);
const recipeScript = recipeRoot + "/📜️script.ts";
const report = await graphLawsV1({
  projects: projects.map(project => ({
    ...project,
    targets: Object.fromEntries(Object.entries(project.targets).map(([name, value]) => {
      const target = value as { options?: { command?: string } };
      return [name, { ...target, command: target.options?.command }];
    })),
  })),
  namedInputs: {}, dependencies: [], ignored: [],
  files: [...expectedPaths, remodelPath, recipeScript, energy + "/" + platform + "/🖼️assets/🌦️denver-tmy/data.csv"],
  recipes: [{ manifest: recipeRoot + "/Cargo.toml", directory: recipeRoot, script: "📜️script.ts", command: ["composition", "prepare"] }],
  scripts: { [recipeScript]: ["composition"] },
}, { executor: async () => [remodelPath] });
console.log(JSON.stringify({ bestest: actualEnergy.length, expectedBestest: expectedPaths.length, remodel: actualRemodel, findings: report.findings.map(row => row.code) }));
assert.deepEqual(actualEnergy, expectedPaths.sort());
assert.deepEqual(actualRemodel, [remodelPath]);
assert.deepEqual(report.findings.filter(row => row.severity === "error"), []);

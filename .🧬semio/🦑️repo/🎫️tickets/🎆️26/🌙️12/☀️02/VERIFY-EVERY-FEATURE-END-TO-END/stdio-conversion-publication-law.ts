import assert from "node:assert/strict";
import { dirname } from "node:path/posix";
import { Database } from "bun:sqlite";
import { braceExpandV1, graphLawSegmentsV1, graphLawsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

const root = new URL("../../../../../../../", import.meta.url);
const owner = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio";
const conversions = owner + "/🧩️composition/🔗️conversions";
const cargo = owner + "/📦️packages/🦀️rust/Cargo.toml";
const hub = "🌎️hub/🧩️compositions/🗄️stdio";
const file = (path: string) => Bun.file(new URL(path, root));
const recipeDeclaration = Bun.TOML.parse(await file(cargo).text()) as {package:{metadata:{semio:{preparation:{script:string;command:string[]}}}}};
const recipe = recipeDeclaration.package.metadata.semio.preparation;
const script = graphLawSegmentsV1(dirname(cargo) + "/" + recipe.script, "").join("/");
const scriptSource = await file(script).text();
const manifests = [conversions + "/📋️project.json", dirname(cargo) + "/📋️project.json", hub + "/📦️packages/🦀️rust/📋️project.json"];
const projects = [];
for (const manifest of manifests) {
  if (!(await file(manifest).exists())) continue;
  const project = await file(manifest).json();
  for (const target of Object.values(project.targets) as Array<{command?:string;options?:{command?:string}}>) target.command = target.options?.command;
  projects.push({ ...project, root: dirname(manifest), manifest });
}
const authority = await file(conversions + "/🔣️.json").json();
const factoryPath = hub + "/🔌️plugin/📇️catalog/📜️native-codec-factories.json";
const catalogPath = hub + "/📇️publication/📜️native-catalog.json";
const factories = await file(factoryPath).json();
using oracle = new Database(":memory:");
const expectedPreparation = oracle.query<{path:string}, [string]>(`
  SELECT json_extract(value, '$.manifest') AS path FROM json_each(?1, '$.conversions')
  UNION SELECT json_extract(?1, '$.catalog.manifest')
  UNION SELECT json_extract(?1, '$.catalog.source')
  UNION SELECT '📜️artifact-definition.json'
`).all(JSON.stringify(authority)).map(({path}) => owner + "/" + path).sort();
const expectedArtifactDefinitions = oracle.query<{path:string}, [string]>(`
  SELECT DISTINCT json_extract(value, '$.definition_path') AS path FROM json_each(?1, '$.receipts')
`).all(JSON.stringify(factories)).map(({path}) => path);
const expectedCodecOutputs = expectedArtifactDefinitions.sort();
const paths = (project: typeof projects[number] | undefined, target: string) =>
  (project?.targets[target]?.outputs ?? []).flatMap(braceExpandV1)
    .map((path: string) => graphLawSegmentsV1(path, project!.root).join("/")).sort();
const conversionPaths = paths(projects.find(project => project.root === conversions), "prepare");
const codecPaths = paths(projects.find(project => project.root === hub + "/📦️packages/🦀️rust"), "native-codec-projection");
for (const path of new Set([...expectedPreparation, ...expectedCodecOutputs])) {
  assert.ok(await file(path).exists(), "Missing publication target " + path);
}
const report = await graphLawsV1({
  projects, namedInputs: {}, dependencies: [], ignored: [],
  files: [script, ...expectedPreparation, ...expectedCodecOutputs],
  recipes: [{manifest:cargo,directory:dirname(cargo),...recipe}],
  scripts: {[script]: [...scriptSource.matchAll(/\.register\(\s*"([^"]+)"/gu)].map(match => match[1])},
}, {executor: async () => expectedPreparation});
const errors = report.findings.filter(row => row.severity === "error");
console.log(JSON.stringify({ conversions: conversionPaths.length, codecOutputs: codecPaths.length, errors: errors.map(row => row.code) }));
assert.deepEqual(conversionPaths, expectedPreparation);
assert.deepEqual(codecPaths, expectedCodecOutputs);
assert.deepEqual(errors, []);

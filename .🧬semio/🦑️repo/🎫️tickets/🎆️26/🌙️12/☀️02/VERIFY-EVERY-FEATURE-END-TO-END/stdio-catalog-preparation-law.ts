import assert from "node:assert/strict";
import { dirname } from "node:path/posix";
import { Database } from "bun:sqlite";
import { graphLawSegmentsV1, graphLawsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

const root = new URL("../../../../../../../", import.meta.url);
const hub = "🌎️hub/🧩️compositions/🗄️stdio";
const cargo = hub + "/🔌️plugin/📇️catalog/📜️definition/📦️packages/🦀️rust/Cargo.toml";
const file = (path: string) => Bun.file(new URL(path, root));
const cargoDocument = Bun.TOML.parse(await file(cargo).text()) as {package:{metadata:{semio:{preparation:{script:string;command:string[]}}}}};
const recipe = cargoDocument.package.metadata.semio.preparation;
const script = graphLawSegmentsV1(dirname(cargo) + "/" + recipe.script, "").join("/");
const scriptSource = await file(script).text();
const ownerDir = dirname(script);
const ownerProject = ownerDir + "/📋️project.json";
const projects = [];
for (const manifest of [ownerProject, hub + "/📦️packages/🦀️rust/📋️project.json"]) {
  if (!(await file(manifest).exists())) continue;
  const project = await file(manifest).json();
  for (const target of Object.values(project.targets) as Array<{command?:string;options?:{command?:string}}>) target.command = target.options?.command;
  projects.push({ ...project, root: dirname(manifest), manifest });
}
using reference = new Database(":memory:");
const projection = hub + "/🤖️generated/📜️catalog/🗜️.bin";
const rows = JSON.stringify(projects.flatMap(project => Object.entries(project.targets).map(([name,value]) => ({
  target: project.name + ":" + name,
  outputs: (value as {outputs?:string[]}).outputs?.map(output => graphLawSegmentsV1(output,project.root).join("/")) ?? [],
}))));
const writers = reference.query<{target:string}, [string,string]>(`
  SELECT item.value ->> 'target' AS target FROM json_each(?1) item, json_each(item.value -> '$.outputs') output
  WHERE output.value = ?2 ORDER BY target
`).all(rows,projection).map(row => row.target);
const report = await graphLawsV1({
  projects, namedInputs: {}, dependencies: [], ignored: [],
  files: [script,projection], recipes: [{manifest:cargo,directory:dirname(cargo),...recipe}],
  scripts: {[script]: [...scriptSource.matchAll(/\.register\(\s*"([^"]+)"/gu)].map(match=>match[1])},
}, {executor: async () => [projection]});
const errors = report.findings.filter(row=>row.severity==="error");
console.log(JSON.stringify({writers,errors:errors.map(row=>row.code)}));
assert.deepEqual(writers,["@semio-tech/stdio-preparation:prepare-catalog-definition"]);
assert.deepEqual(errors,[]);

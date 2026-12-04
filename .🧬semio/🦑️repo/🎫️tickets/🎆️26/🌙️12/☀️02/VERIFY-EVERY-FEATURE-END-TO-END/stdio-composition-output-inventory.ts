import assert from "node:assert/strict";
import { dirname, join } from "node:path/posix";
import { Database } from "bun:sqlite";
import { graphLawsV1, graphLawSegmentsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

type Partition = {root:string; appLibraries?:Partition[]};
type Owner = {id:string; root:string; main:boolean; appLibraries?:Partition[]; shards:Partition[]};
const root = new URL("../../../../../../../", import.meta.url);
const hub = "🌎️hub/🧩️compositions/🗄️stdio";
const file = (path:string) => Bun.file(new URL(path, root));
const authority = await file(hub + "/🧩️composition/🔣️.json").json() as {owners:Owner[]};
const outputs = new Set<string>();
for (const owner of authority.owners) {
  const directory = owner.main ? "" : dirname(owner.root);
  outputs.add(owner.root);
  outputs.add(join(directory,"📦️packages/🦀️rust/Cargo.toml"));
  outputs.add(join(directory,"🧩️component/📦️packages/🦀️rust/Cargo.toml"));
  outputs.add(join(directory,"🧩️component/🦀️.rs"));
  for (const partition of owner.appLibraries ?? owner.shards) {
    const root = dirname(partition.root);
    outputs.add(partition.root);
    outputs.add(join(root,"📦️packages/🦀️rust/Cargo.toml"));
    if (owner.appLibraries) {
      outputs.add(join(root,"🪪️registration/🦀️.rs"));
      outputs.add(join(root,"🪪️registration/📦️packages/🦀️rust/Cargo.toml"));
    } else {
      outputs.add(join(root,"🧩️component/🦀️.rs"));
    }
    for (const library of partition.appLibraries ?? []) {
      outputs.add(library.root);
      outputs.add(join(dirname(library.root),"📦️packages/🦀️rust/Cargo.toml"));
    }
  }
}
const shared = [
  "🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml",
  "🏭️bridge/📦️packages/🦀️rust/Cargo.toml",
  "🤖️generated/🧩️composition/🦀️.rs",
  "🤖️generated/🧩️mutations/🦀️.rs",
  "🤖️generated/🧪️editor-laws/🦀️.rs",
  "🔌️plugin/📇️catalog/📜️native-codec-factories.json",
  "📇️publication/📜️native-catalog.json",
  "📇️publication/🔣️.json",
];
for (const path of shared) outputs.add(path);
const files = [...outputs].sort();
const missing = [];
for (const path of files) {
  if (!(await file(hub + "/" + path).exists())) missing.push(path);
}
const project = await file(hub + "/📦️packages/🦀️rust/📋️project.json").json();
const overlap = project.targets["native-codec-projection"].outputs
  .map((path:string) => path.replace("{workspaceRoot}/" + hub + "/",""))
  .filter((path:string) => outputs.has(path));
const report = {owners:authority.owners.length,outputCount:files.length,overlap,missing,files};
await Bun.write(new URL("./🗑️generated/stdio-composition-output-inventory.json",import.meta.url),JSON.stringify(report,null,2));
console.log(JSON.stringify({owners:report.owners,outputCount:report.outputCount,overlap,missing}));

if (process.argv[2] === "--check") {
  const projectRoot = hub + "/📦️packages/🦀️rust";
  const prepareRoot = projectRoot + "/🛠️prepare";
  const prepareManifest = prepareRoot + "/📋️project.json";
  const prepare = await file(prepareManifest).json();
  const projects = [
    { ...project, root: projectRoot, manifest: projectRoot + "/📋️project.json" },
    { ...prepare, root: prepareRoot, manifest: prepareManifest },
  ];
  using oracle = new Database(":memory:");
  oracle.exec("CREATE TABLE writers (path TEXT, target TEXT, PRIMARY KEY(path, target))");
  for (const project of projects) {
    for (const [name, value] of Object.entries(project.targets)) {
      const target = value as { command?:string; options?:{command?:string}; outputs?:string[] };
      target.command = target.options?.command;
      for (const output of target.outputs ?? []) {
        oracle.run("INSERT INTO writers VALUES (?, ?)", [graphLawSegmentsV1(output,project.root).join("/"), project.name + ":" + name]);
      }
    }
  }
  const select = oracle.query<{path:string}, [string]>("SELECT path FROM writers WHERE target = ? ORDER BY path");
  const published = files.map(path => hub + "/" + path).sort();
  const check = await graphLawsV1({
    projects, namedInputs: {}, dependencies: [], ignored: [],
    recipes: [{manifest:projectRoot + "/Cargo.toml",directory:projectRoot,script:"🛠️prepare/📜️script.ts",command:["composition","prepare"]}],
    scripts: {[prepareRoot + "/📜️script.ts"]:["composition"]},
    files:[prepareRoot + "/📜️script.ts",...published],
  }, {executor: async () => published});
  const errors = check.findings.filter(row => row.severity === "error");
  console.log(JSON.stringify({errors:errors.map(row => row.code)}));
  assert.deepEqual(errors,[]);
  assert.deepEqual(select.all("@semio-tech/stdio-preparation:prepare").map(row => row.path),published);
  const owners = oracle.query<{target:string}, [string]>("SELECT target FROM writers WHERE path = ?");
  for (const path of shared.slice(5,7)) assert.deepEqual(owners.all(hub + "/" + path).map(row => row.target),["@semio-tech/stdio-preparation:prepare"]);
}

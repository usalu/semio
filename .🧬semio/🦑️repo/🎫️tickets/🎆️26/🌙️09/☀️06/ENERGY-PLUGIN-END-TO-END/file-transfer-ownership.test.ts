import {strict as assert} from "node:assert";
import {dirname,relative,resolve} from "node:path";
import {parse} from "smol-toml";

type Pin = string | {path?:string;package?:string;workspace?:boolean};
type Manifest = {
  package?: {name:string;workspace:string};
  lib?: {path:string};
  dependencies?: Record<string,Pin>;
  "dev-dependencies"?: Record<string,Pin>;
  workspace?: {members:string[];dependencies:Record<string,Pin>};
};
type Lock = {package: Array<{name:string;dependencies?:string[]}>};
const workspace=resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model");
const editor=resolve(workspace,"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const transfer=resolve(editor,"🔀️file-transfer/📦️packages/🦀️rust");
const modelManifest=parse(await Bun.file(resolve(workspace,"Cargo.toml")).text()) as Manifest;
const transferManifest=parse(await Bun.file(resolve(transfer,"Cargo.toml")).text()) as Manifest;
const editorManifest=parse(await Bun.file(resolve(editor,"📦️packages/🦀️rust/Cargo.toml")).text()) as Manifest;
const name=transferManifest.package!.name;
assert.equal(resolve(transfer,transferManifest.package!.workspace),workspace);
assert.ok(modelManifest.workspace!.members.includes(relative(workspace,transfer).replaceAll("\\","/")));
assert.ok(name in editorManifest.dependencies!);
const entry=resolve(transfer,transferManifest.lib!.path);
assert.equal(entry,resolve(editor,"🔀️file-transfer/🦀️.rs"));
assert.ok(await Bun.file(entry).exists());

for(const [key,pin] of Object.entries(transferManifest.dependencies!)){
  if(typeof pin==="string") continue;
  const resolved=pin.workspace?modelManifest.workspace!.dependencies[key]:pin;
  assert.ok(resolved);
  if(typeof resolved==="string"||!resolved.path)continue;
  const directory=pin.workspace?workspace:transfer;
  const path=resolve(directory,resolved.path,"Cargo.toml");
  assert.ok(await Bun.file(path).exists(),relative(resolve("."),path));
  assert.equal((parse(await Bun.file(path).text()) as Manifest).package?.name,resolved.package??key);
}
for(const [file,withDevelopment] of [[resolve(workspace,"Cargo.lock"),true],[resolve("🌎️hub/Cargo.lock"),false]] as const) {
  const packages=(parse(await Bun.file(file).text()) as Lock).package;
  const editorRow=packages.find(row=>row.name===editorManifest.package!.name)!;
  assert.ok(editorRow.dependencies?.includes(name));
  assert.ok(!editorRow.dependencies?.includes("semio-framework-io-base64"));
  const transferRow=packages.find(row=>row.name===name)!;
  assert.ok(transferRow);
  const runtime = transferManifest.dependencies!;
  const development = withDevelopment ? transferManifest["dev-dependencies"]! : {};
  for (const [dependency, pin] of Object.entries(development)) {
    if (!(dependency in runtime)) continue;
    const runtimePin = runtime[dependency];
    assert.ok(typeof pin === "object" && pin.workspace && typeof runtimePin === "object" && runtimePin.workspace,
      `${dependency} must resolve to one workspace package when used for runtime and tests`);
  }
  const expected = [...new Set([...Object.keys(runtime), ...Object.keys(development)])].sort();
  assert.deepEqual(transferRow.dependencies!.map(edge=>edge.split(" ")[0]!).sort(), expected, relative(resolve("."), file));
  assert.ok(!transferRow.dependencies!.includes(editorRow.name));
}
const editorSource=await Bun.file(resolve(editor,"🦀️.rs")).text();
assert.ok(editorSource.includes(`pub use ${name.replaceAll("-","_")} as file_transfer;`));
assert.ok(!editorSource.includes("original_initial_source"));
const naturalFile=await Bun.file(resolve(dirname(entry),"../📄️natural-file/🦀️.rs")).text();
assert.ok(naturalFile.includes("PAGED_MAXIMUM_BYTES"));
console.log("Energy file transfer ownership, test dependencies and both selected locks verified");

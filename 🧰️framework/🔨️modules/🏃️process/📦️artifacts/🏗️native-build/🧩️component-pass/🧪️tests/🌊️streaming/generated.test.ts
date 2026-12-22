import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { cargoGeneratedInputWitnessesV1 } from "../../../📥️source/🏭️generated-owner/🦀️compiler/🟦️.ts";
import { declareBuildTestEnvelopeV1, registerIsolatedBuildTestV1 } from "../../../../../🧪️testing/📥️invocation/🟦️.ts";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import fixture from "./generated-fixture.json" with { type: "json" };
import schema from "./generated-fixture.schema.json" with { type: "json" };
import { artifacts, runStub, stubCargo, stubWorkspace } from "../🎭️stub/🟦️.ts";

declareBuildTestEnvelopeV1({ owner: "component-generated-source-test", maximumElapsedMilliseconds: 120000, capabilities: { artifacts: true } });

registerIsolatedBuildTestV1(import.meta.path,"a generated component is withheld without its compiler and build-script witness",{bodyMilliseconds:120000,scope:{kind:"body"}},async checkpoint => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const root = mkdtempSync(join(artifacts, "generated-")), cargo = stubCargo(root), pass = stubWorkspace(root, "workspace", ["generated_component"], "release"), manifest = pass.packages[0]!.manifest, directory = join(root, "workspace", "generated_component"), stages: string[] = [];
  writeFileSync(manifest, readFileSync(manifest, "utf8").replace("edition = \"2021\"", "edition = \"2021\"\nbuild = \"build.rs\""));
  writeFileSync(join(directory, "build.rs"), fixture.build);
  writeFileSync(join(directory, "lib.rs"), fixture.source);
  const error = await runStub(root, { version: 1, passes: [pass] }, cargo, { stages: () => [{ name: "released", capacity: "io", after: [], run: async () => { stages.push("released"); } }] }).then(() => undefined, error => error);
  expect(String(error)).toContain("source.selected-compiler-and-cargo-build-script-must");
  expect(stages).toEqual([]);
  checkpoint();
}, /source.selected-compiler-and-cargo-build-script-must/u);

test("both exact generated files need matching compiler and build-script evidence", () => {
  const root = mkdtempSync(join(artifacts, "two-generated-")), out = join(root, "out"), manifest = join(root, "Cargo.toml"), entry = join(root, "lib.rs"), hash = "3".repeat(64), db = new Database(":memory:");
  mkdirSync(out);
  const unit = { name: "selected", packageId: "selected", manifest, entry, features: [] } as any, files = new Map(fixture.generatedNames.map(name => [name, true] as const));
  try {
    for (const omitted of [null, ...fixture.generatedNames]) {
      const names = fixture.generatedNames.filter(name => name !== omitted), inputs = names.map(name => ({ path: join(out, name), kind: "file", sha256: hash })), checksums = names.map(name => ({ path: "out/" + name, blake3: hash, length: 4 }));
      const compiler = { message: { package_id: "selected", manifest_path: manifest, target: { name: "selected", src_path: entry }, features: [] }, observedAtMs: 0, depInfo: [{ path: join(root, "proof.d"), sha256: hash, baseDirectory: root, sources: names.map(name => "out/" + name), checksums }], artifacts: [], inputs } as any;
      const count = (db.query("select count(*) as n from json_each(?) f join json_each(?) p on f.value=p.value").get(JSON.stringify(fixture.generatedNames), JSON.stringify(names)) as {n:number}).n;
      const witness = () => cargoGeneratedInputWitnessesV1(unit, files, [compiler], [{ reason: "build-script-executed", package_id: "selected", out_dir: out }], root);
      if (count === fixture.generatedNames.length) expect(witness().map(row => row.path).sort()).toEqual(fixture.generatedNames.map(name => join(out,name)).sort());
      else expect(witness).toThrow("selected-compiler-and-cargo-build-script-must");
    }
  } finally { db.close(); }
});

function witnessedCargo(root: string, missing: string | null) {
  const cargo = stubCargo(root), path = cargo.args[0]!, script = readFileSync(path, "utf8");
  const start = `if(consumed) {`, emit = `if(consumed) {
    const out=join(process.env.CARGO_BUILD_BUILD_DIR,"generated-fixture-out");mkdirSync(out,{recursive:true});
    for(const name of ${JSON.stringify(fixture.generatedNames)})writeFileSync(join(out,name),"pub const VALUE:u8=1;\\n");
    process.stdout.write(JSON.stringify({reason:"build-script-executed",package_id:"path+"+pathToFileURL(join(root,name)).href+"#"+name+"@0.1.0",out_dir:out,linked_libs:[],linked_paths:[],cfgs:[],env:[]})+"\\n");
  `;
  const invocation = `source], {encoding:"utf8"});`, owned = `source], {encoding:"utf8",env:{...process.env,OUT_DIR:out}});`;
  const end = `if(result.status!==0)throw Error("actual rustc dep-info failed: "+result.stderr+" "+result.error);`, filter = end + `
    if(${JSON.stringify(missing)}!==null){const path=wasm.slice(0,-5)+".d",name=join(out,${JSON.stringify(missing)});writeFileSync(path,readFileSync(path,"utf8").split("\\n").filter(line=>!line.startsWith("# checksum:")||!line.includes(name)).map(line=>line.startsWith("#")?line:line.replaceAll(name,"")).join("\\n"));}`;
  if(!script.includes(start)||!script.includes(invocation)||!script.includes(end))throw Error("Exact stub compiler owner required");
  writeFileSync(path,script.replace(start,emit).replace(invocation,owned).replace(end,filter).replace(/\+\s*"#"\s*\+\s*name\s*\+\s*"@0\.1\.0"/gu,'+"#0.1.0"'));
  return cargo;
}

test("a generated component is released after both real compiler input witnesses", async () => {
  const root = mkdtempSync(join(artifacts, "generated-ok-")), cargo = witnessedCargo(root, null), pass = stubWorkspace(root, "workspace", ["generated_component"], "release"), manifest = pass.packages[0]!.manifest, directory = join(root, "workspace", "generated_component"), stages: string[] = [];
  writeFileSync(manifest, readFileSync(manifest, "utf8").replace("edition = \"2021\"", "edition = \"2021\"\nbuild = \"build.rs\""));
  writeFileSync(join(directory, "build.rs"), fixture.build);writeFileSync(join(directory, "lib.rs"), fixture.source);
  await runStub(root, { version: 1, passes: [pass] }, cargo, { stages: () => [{ name: "released", capacity: "io", after: [], run: async () => { stages.push("released"); } }] }, "observe-consumed");
  expect(stages).toEqual(["released"]);
}, 120_000);

registerIsolatedBuildTestV1(import.meta.path,"a generated component is withheld when one of two compiler witnesses is missing",{bodyMilliseconds:120000,scope:{kind:"body"}},async checkpoint => {
  const root = mkdtempSync(join(artifacts, "generated-missing-")), cargo = witnessedCargo(root, fixture.generatedNames[1]!), pass = stubWorkspace(root, "workspace", ["generated_component"], "release"), manifest = pass.packages[0]!.manifest, directory = join(root, "workspace", "generated_component"), stages: string[] = [];
  writeFileSync(manifest, readFileSync(manifest, "utf8").replace("edition = \"2021\"", "edition = \"2021\"\nbuild = \"build.rs\""));
  writeFileSync(join(directory, "build.rs"), fixture.build);writeFileSync(join(directory, "lib.rs"), fixture.source);
  const error = await runStub(root, { version: 1, passes: [pass] }, cargo, { stages: () => [{ name: "released", capacity: "io", after: [], run: async () => { stages.push("released"); } }] }, "observe-consumed").then(() => undefined, error => error);
  expect(String(error)).toContain(fixture.generatedNames[1]);
  expect(String(error)).toContain("source.selected-compiler-and-cargo-build-script-must");
  expect(stages).toEqual([]);checkpoint();
}, /source.selected-compiler-and-cargo-build-script-must/u);

test("components without generated inputs retain the streaming path", async () => {
  const root=mkdtempSync(join(artifacts,"no-generated-")),cargo=stubCargo(root),pass=stubWorkspace(root,"workspace",["first_component","second_component"],"release"),at:number[]=[];
  await runStub(root,{version:1,passes:[pass]},cargo,{stages:()=>[{name:"released",capacity:"io",after:[],run:async()=>{at.push(Date.now());}}]});
  const calls=readFileSync(cargo.calls,"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(at).toHaveLength(2);expect(Math.min(...at)).toBeLessThan(calls.find(row=>row.end).end);
},120000);

registerIsolatedBuildTestV1(import.meta.path,"a failed generated pass publishes no partially linked component",{bodyMilliseconds:120000,scope:{kind:"body"}},async checkpoint => {
  const root=mkdtempSync(join(artifacts,"generated-partial-")),cargo=stubCargo(root),pass=stubWorkspace(root,"workspace",["generated_component","second_component"],"release"),manifest=pass.packages[0]!.manifest,directory=join(root,"workspace","generated_component"),stages:string[]=[];
  writeFileSync(manifest,readFileSync(manifest,"utf8").replace("edition = \"2021\"","edition = \"2021\"\nbuild = \"build.rs\""));
  writeFileSync(join(directory,"build.rs"),fixture.build);writeFileSync(join(directory,"lib.rs"),fixture.source);
  const error=await runStub(root,{version:1,passes:[pass]},cargo,{stages:()=>[{name:"released",capacity:"io",after:[],run:async()=>{stages.push("released");}}]},"error-last").then(()=>undefined,error=>error);
  expect(String(error)).toContain("Native build failed");expect(stages).toEqual([]);checkpoint();
},/Native build failed/u);

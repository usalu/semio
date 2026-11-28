/** 🧪️ Tests that the entity-kind `generate` preparation publishes custody: its recipe runs as a Cargo preparation child, and the observation it writes binds the catalog source it read and the two generated files it wrote to their exact bytes, so a changed byte of any of them no longer matches. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {fileURLToPath} from "node:url";
import {admitCargoPreparationObservationV1,cargoPreparationInputV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),moduleRoot=join(here,"..","..",".."),repoRoot=join(moduleRoot,"..","..",".."),execution=join(moduleRoot,"🏷️entity-kinds","🏃️execution","🟦️.ts"),catalog=join(moduleRoot,"🏷️entity-kinds","🔣️.json"),generated=["🟦️.ts","🦀️.rs"].map(name=>join(moduleRoot,"🤖️generated","🏷️entity-kinds",name)),sha=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");

function publish(directory:string):unknown{
 const script=join(here,"recipe-"+process.pid+".ts"),observation=join(directory,"observation.json");
 writeFileSync(script,`import {GenerateScript} from ${JSON.stringify(execution)};\nObject.assign(Object.create(GenerateScript.prototype),{repoRoot:${JSON.stringify(repoRoot)}}).run([]);\n`);
 const run=spawnSync(process.execPath,[script,"generate"],{encoding:"utf8",cwd:repoRoot,env:{...process.env,SEMIO_WORKSPACE_ROOT:repoRoot,SEMIO_CARGO_PREPARATION_ACTIVE:script,SEMIO_CARGO_PREPARATION_OBSERVATION:observation}});
 rmSync(script,{force:true});expect(run.status,run.stderr).toBe(0);expect(existsSync(observation)).toBe(true);
 return JSON.parse(readFileSync(observation,"utf8"));
}

test("the generate recipe publishes custody: the catalog it read and both generated files it wrote are bound to their exact bytes",()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"entity-custody-"));
 try{
  const row=admitCargoPreparationObservationV1(publish(directory));
  expect(row.inputs.map(input=>input.path)).toEqual([catalog]);expect(row.inputs[0]!.sha256).toBe(sha(readFileSync(catalog)));
  expect(row.outputs.map(output=>output.path).sort()).toEqual([...generated].sort());
  for(const output of row.outputs)expect(output.sha256).toBe(sha(readFileSync(output.path)));
  expect(row.command).toEqual(["generate"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a changed input or output no longer matches its custody: the recorded digests are the current bytes now and differ for any other byte",()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"entity-custody-"));
 try{
  const row=admitCargoPreparationObservationV1(publish(directory));
  for(const item of [...row.inputs,...row.outputs])expect(cargoPreparationInputV1(repoRoot,item.path,item.kind).sha256,relative(repoRoot,item.path)).toBe(item.sha256);
  const copy=join(directory,"catalog.json");writeFileSync(copy,Buffer.concat([readFileSync(catalog),Buffer.from(" ")]));
  expect(cargoPreparationInputV1(directory,copy,"file").sha256).not.toBe(row.inputs[0]!.sha256);
  writeFileSync(copy,readFileSync(catalog));expect(cargoPreparationInputV1(directory,copy,"file").sha256).toBe(row.inputs[0]!.sha256);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

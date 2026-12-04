/** 🏭️ Contract: the producer of a generated input a compile misses is found from the generator contracts of the taxonomy and the wasm package declarations of the projects. The inputs are a fixture of the declarations that matter (copied from the real taxonomy and projects), so the rule runs in milliseconds under any host load instead of walking the live tree; an independent Python reading gives the same owners.
 * @see ../../🏭️generated-inputs/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {readGeneratorContractsV1,readWasmProducersV1,typecheckProducersV1} from "../../🏭️generated-inputs/🟦️.ts";
import fixture from "./🔣️.json";

const python=testPythonV1(),here=import.meta.dir;
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};

test("the generator contracts and wasm declarations own the imports the dev layer, the shell and the wasm bindings miss, as the independent Python reading says",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-owners-"));
 try{
  write(directory,"taxonomy.json",JSON.stringify(fixture.taxonomy));
  for(const row of fixture.projects)write(directory,row.directory+"/📋️project.json",JSON.stringify(row.project));
  const index={contracts:readGeneratorContractsV1(join(directory,"taxonomy.json")),wasm:readWasmProducersV1(directory,{...policy,producerRoots:fixture.roots} as typeof policy)};
  const owned=(file:string,specifier:string)=>typecheckProducersV1(directory,[{file,specifier}],index).map(row=>row.target);
  const actual=fixture.cases.map(row=>owned(row.file,row.specifier));
  expect(actual).toEqual(fixture.cases.map(row=>row.owners));
  expect(python,"python3 is required for the independent model").toBeTruthy();
  const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(actual);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

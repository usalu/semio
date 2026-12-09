/** 🧪️ Contract: a graph read bound to a held snapshot takes the owner registry, the membership, the source authority and the lock state from the cut and never from the working tree, and never lets the sealed generation of the working tree answer (independent oracle `./🐍️.py`, which also reads the loader source and lists the root of every registry read).
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {buildGraphAuthorityRootV1,buildGraphGenerationReadV1} from "../🟦️.ts";
import {readBuildOwnerRegistrySourceV1} from "../../../📥️inference/📍️coordinates/📖️physical/🟨️.mjs";

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as {authority:Record<string,string>;generation:Record<string,boolean>;registryArguments:string[]};

test("the authority root and the generation permission equal the independent table",()=>{
 for(const row of fixture.authorityRoot){
  expect(buildGraphAuthorityRootV1(row.root,row.sourceRoot??undefined),row.id).toBe(row.expect);
  expect(oracle.authority[row.id],row.id).toBe(row.expect);
 }
 for(const row of fixture.generation){
  expect(buildGraphGenerationReadV1({baseline:row.baseline,sourceRoot:row.sourceRoot??undefined}),row.id).toBe(row.expect);
  expect(oracle.generation[row.id],row.id).toBe(row.expect);
 }
});

test("a peer's half-landed registry in the working tree never reaches a read that is bound to the cut",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-authority-"))),live=join(base,"live"),cut=join(base,"cut");
 try{
  for(const folder of [live,cut])mkdirSync(folder,{recursive:true});
  writeFileSync(join(cut,"📋️build-owners.json"),"{\"owners\":[\"a\",\"b\"]}\n");
  writeFileSync(join(live,"📋️build-owners.json"),"{\"owners\":[\"a\"]}\n");
  const bound=buildGraphAuthorityRootV1(live,cut),unbound=buildGraphAuthorityRootV1(live);
  expect(readBuildOwnerRegistrySourceV1(bound,"current")).toBe("{\"owners\":[\"a\",\"b\"]}\n");
  expect(readBuildOwnerRegistrySourceV1(unbound,"current")).toBe("{\"owners\":[\"a\"]}\n");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("every registry read of the loader names the project root or the authority root, never the bare workspace",()=>{
 expect(oracle.registryArguments.length).toBeGreaterThan(5);
 for(const argument of oracle.registryArguments)expect(fixture.registryCalls.allowedArguments,argument).toContain(argument);
});

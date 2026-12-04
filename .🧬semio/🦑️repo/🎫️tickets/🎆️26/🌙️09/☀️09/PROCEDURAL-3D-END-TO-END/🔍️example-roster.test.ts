import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {dirname,join,resolve} from "node:path";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {loadFrameworkOsPlaygroundCatalog} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎮️playground/📚️catalog/🟦️.ts";
import {exactExampleRoster,requireLiveExampleRoster} from "./🔍️example-roster.mjs";
import {ORACLES} from "./🐍️example-oracle.mjs";
import fixture from "./🔍️example-roster-cases.json" with {type:"json"};
import {requireReactCutRoster} from "./🔍️react-cut-roster.ts";
import {EXAMPLE_FIXTURE_PATH,EXAMPLES_DIR,EXAMPLES_RELATIVE} from "./🐍️example-fixtures.mjs";
import {captureCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

test("example roster agrees with SQLite and refuses missing fixtures",()=>{
 const db=new Database(":memory:");try{
  for(const row of fixture.cases){
   const actual=db.query(`with a as (select value id from json_each(?1)), f as (select value id from json_each(?2)) select (select count(*) from a)>0 and (select count(*) from a)=(select count(distinct id) from a) and (select count(*) from f)=(select count(distinct id) from f) and not exists(select id from a except select id from f) and not exists(select id from f except select id from a) ok`).get(JSON.stringify(row.authored),JSON.stringify(row.fixtures)) as {ok:number};
   expect(Boolean(actual.ok)).toBe(row.expected);expect(exactExampleRoster(row.authored,row.fixtures)).toBe(row.expected);
  }
 }finally{db.close();}
});

test("live WGPU catalog and published fixture oracle have the same roster",()=>{
 const examples=loadFrameworkOsPlaygroundCatalog<{variant:string;ports:{react:number;wgpu:number};examples:string[]}>(resolve("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated")).find(row=>row.variant==="generation3d")?.examples;
 expect(()=>requireLiveExampleRoster(examples)).not.toThrow();expect(exactExampleRoster(examples,Object.keys(ORACLES))).toBe(true);
});

test("held React cut binds captured catalog and fixtures",async()=>{
 const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});const scratch=mkdtempSync(join(generated,"roster-")),workspace=join(scratch,"w"),state=join(scratch,"s");mkdirSync(workspace);
 try{
  const catalog=join(workspace,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json");mkdirSync(dirname(catalog),{recursive:true});writeFileSync(catalog,JSON.stringify([{variant:"generation3d",examples:Object.keys(ORACLES)}]));
  const copied:string[]=[];for(const entry of readdirSync(EXAMPLES_DIR)){const input=join(EXAMPLES_DIR,entry,EXAMPLE_FIXTURE_PATH);if(!existsSync(input))continue;const target=join(workspace,EXAMPLES_RELATIVE,entry,EXAMPLE_FIXTURE_PATH);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,readFileSync(input));copied.push(target);}
  expect(copied.length).toBe(9);const snapshot=await captureCheckoutSnapshotV1({workspace,state,entries:["✏️s"],readOnly:false,retention:{minimumFreeBytes:0}});
  await expect(requireReactCutRoster(workspace,snapshot.digest,state)).resolves.toBeUndefined();
  const wrong=snapshot.digest.slice(0,-1)+(snapshot.digest.endsWith("0")?"1":"0");await expect(requireReactCutRoster(workspace,wrong,state)).rejects.toThrow();
  writeFileSync(copied[0]!,"{}");await expect(requireReactCutRoster(workspace,snapshot.digest,state)).rejects.toThrow("differs from held cut");
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

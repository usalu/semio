import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {dirname,join,resolve} from "node:path";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {loadFrameworkOsPlaygroundCatalog} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎮️playground/📚️catalog/🟦️.ts";
import {exactExampleRoster,requireLiveExampleRoster,requireSameLiveEvidence} from "./🔍️example-roster.mjs";
import {ORACLES} from "./🐍️example-oracle.mjs";
import fixture from "./🔍️example-roster-cases.json" with {type:"json"};
import {requireHeldExampleRoster} from "./🔍️held-example-roster.ts";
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

test("WGPU binds fixture and catalog evidence across its wire, journey and transfer",()=>{
 const watch=readFileSync(join(import.meta.dirname,"🔍️canonical-wgpu-watch.ts"),"utf8");
 expect(watch).toContain('requireHeldExampleRoster(process.cwd(), cut, undefined, "🎠️playgrounds.json")');
 expect(watch).toContain('🚀️playgrounds.json');
 expect(watch).toContain('JSON.stringify(loadExampleOracles()) !== JSON.stringify(ORACLES)');
 const start=watch.indexOf("const roster = await checkRoster()"),wire=watch.indexOf('"wgpu-component-wire-proof.mjs"'),journey=watch.indexOf('"🐍️wgpu-journey-probe.mjs"'),transfer=watch.indexOf('"🐍️wgpu-transfer-probe.mjs"');
 const checks=[...watch.matchAll(/await checkRoster\(roster\)/g)].map(row=>row.index);
 expect(checks).toHaveLength(3);
 expect(start).toBeLessThan(wire);expect(wire).toBeLessThan(checks[0]!);expect(checks[0]!).toBeLessThan(journey);expect(journey).toBeLessThan(checks[1]!);expect(checks[1]!).toBeLessThan(transfer);expect(transfer).toBeLessThan(checks[2]!);
});

test("held React cut binds captured catalog and fixtures",async()=>{
 const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});const scratch=mkdtempSync(join(generated,"roster-")),workspace=join(scratch,"w"),state=join(scratch,"s");mkdirSync(workspace);
 try{
  const catalog=join(workspace,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json");mkdirSync(dirname(catalog),{recursive:true});writeFileSync(catalog,JSON.stringify([{variant:"generation3d",examples:Object.keys(ORACLES)}]));
  writeFileSync(join(dirname(catalog),"🎠️playgrounds.json"),JSON.stringify([{variant:"generation3d",examples:Object.keys(ORACLES)}]));
  const copied:string[]=[];for(const entry of readdirSync(EXAMPLES_DIR)){const input=join(EXAMPLES_DIR,entry,EXAMPLE_FIXTURE_PATH);if(!existsSync(input))continue;const target=join(workspace,EXAMPLES_RELATIVE,entry,EXAMPLE_FIXTURE_PATH);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,readFileSync(input));copied.push(target);}
  expect(copied.length).toBe(9);const snapshot=await captureCheckoutSnapshotV1({workspace,state,entries:["✏️s"],readOnly:false,retention:{minimumFreeBytes:0}});
  await expect(requireHeldExampleRoster(workspace,snapshot.digest,state)).resolves.toBeUndefined();
  await expect(requireHeldExampleRoster(workspace,snapshot.digest,state,"🎠️playgrounds.json")).resolves.toBeUndefined();
  const wrong=snapshot.digest.slice(0,-1)+(snapshot.digest.endsWith("0")?"1":"0");await expect(requireHeldExampleRoster(workspace,wrong,state)).rejects.toThrow();
  const directory=join(workspace,EXAMPLES_RELATIVE),before=requireLiveExampleRoster(Object.keys(ORACLES),directory);writeFileSync(copied[0]!,readFileSync(copied[0]!,"utf8")+"\n");const after=requireLiveExampleRoster(Object.keys(ORACLES),directory);expect(()=>requireSameLiveEvidence(before,after)).toThrow("changed during journey");
  const db=new Database(":memory:");try{expect((db.query("select ?1 = ?2 as same").get(JSON.stringify(before),JSON.stringify(after)) as {same:number}).same).toBe(0);}finally{db.close();}
  await expect(requireHeldExampleRoster(workspace,snapshot.digest,state,"🎠️playgrounds.json")).rejects.toThrow("differs from held cut");
  writeFileSync(copied[0]!,"{}");await expect(requireHeldExampleRoster(workspace,snapshot.digest,state)).rejects.toThrow("differs from held cut");
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

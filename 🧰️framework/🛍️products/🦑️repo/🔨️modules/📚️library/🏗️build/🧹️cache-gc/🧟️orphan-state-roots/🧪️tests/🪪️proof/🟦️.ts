/** 🪪️ Contract: a retired lane store is removed only when its records prove every checkout gone; otherwise it is kept and named with size and age. Equals an independent Python model; the home of this test is a temporary folder.
 * @see ./🔣️.json, ./🐍️.py, ../../🟦️.ts */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {expect,test} from "bun:test";
import {checkoutMayBeUnmountedV1,orphanStateRootLineV1,orphanStateRootProofV1,realOrphanStateRootPortsV1,sweepOrphanStateRootsV1} from "../../🟦️.ts";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3";
const lay=(home:string,row:typeof fixture.cases[number]):string=>{
 const store=join(home,".l-old"),there=join(home,"checkout");mkdirSync(store,{recursive:true});mkdirSync(there,{recursive:true});
 for(const folder of row.folders)mkdirSync(join(store,folder),{recursive:true});
 for(const record of row.records){
  const path=join(store,record.at),stats=statSync(there),blocker=join(home,"blocker");writeFileSync(blocker,"x");
  const root=record.checkout==="present"||record.checkout==="replaced"?there:record.checkout==="unmounted"?"/Volumes/semio-test-absent/checkout":record.checkout==="behind-a-file"?join(blocker,"checkout"):join(home,"vanished");
  mkdirSync(dirname(path),{recursive:true});
  writeFileSync(path,record.checkout==="broken"?"{":JSON.stringify(record.at.endsWith(".receipt.json")?{liveRoot:root}:{version:1,root,dev:record.checkout==="other-volume"?stats.dev+1:stats.dev,ino:record.checkout==="replaced"?stats.ino+1:stats.ino}));
 }
 for(const name of row.extra)writeFileSync(join(store,name),"x");
 return store;
};

test("the proof equals the independent Python model and only a proven store is removed",async()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",timeout:20000});expect(run.status,run.stderr).toBe(0);
 const {proofs:model,places}=JSON.parse(run.stdout) as {proofs:string[];places:boolean[]};
 for(const [at,row] of fixture.places.entries()){expect(checkoutMayBeUnmountedV1(row.root,row.home),row.root).toBe(row.unconnected);expect(places[at],row.root).toBe(row.unconnected);}
 for(const [at,row] of fixture.cases.entries()){
  const home=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"proof-"));
  try{
   const store=lay(home,row);
   expect(orphanStateRootProofV1(store),row.name).toBe(row.proof as never);
   expect(model[at],row.name).toBe(row.proof);
   const real=realOrphanStateRootPortsV1({home}),removed:string[]=[],ports={...real,commands:async()=>[],consumers:()=>({links:0,pointers:0,leases:0}),newestWrite:()=>0,now:()=>400*86_400_000,remove:async(root:string)=>{removed.push(root);}};
   const rows=await sweepOrphanStateRootsV1(ports,{dryRun:false}),line=rows.filter(one=>one.root===store);
   expect(removed,row.name).toEqual(row.proof==="gone"?[store]:[]);
   expect(existsSync(store)).toBe(true);
   if(row.proof!=="gone")for(const language of ["en","de"] as const)expect(orphanStateRootLineV1(line[0]!,language),row.name).toMatch(language==="en"?/kept, never removed without a proof \((unproven|checkout-present); \d+(\.\d+)? (B|KiB|MiB), last written 400 days ago\)/u:/ohne Nachweis nie entfernt \((unproven|checkout-present); \d+(\.\d+)? (B|KiB|MiB), zuletzt vor 400 Tagen beschrieben\)/u);
  }finally{rmSync(home,{recursive:true,force:true});}
 }
},60_000);

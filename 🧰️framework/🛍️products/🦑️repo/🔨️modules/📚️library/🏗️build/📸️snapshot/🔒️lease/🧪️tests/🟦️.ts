import {ownProcessIdentityV1,processIdentityForPidV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
/** 🔒️ Contract: a lease is held by exactly one live process at a time: racing processes produce one winner, a lease of a dead process is reclaimed by exactly one of its racers, a release never removes a lease another process holds, and whatever rewrites a lane in place refuses while a live process holds it. An independent Python evaluator answers the same scenario table.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json" with {type:"json"};
import {snapshotLeaseGuardV1,snapshotLeaseOwnerV1,snapshotLeaseSweepV1,snapshotLeaseTakeV1,snapshotRequireLeaseV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),module=join(here,"../🟦️.ts"),suffix=".lock";
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-lease-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const plant=(base:string,name:string,owner:string|undefined)=>{mkdirSync(join(base,name+suffix),{recursive:true});if(owner!==undefined)writeFileSync(join(base,name+suffix,"owner"),owner);};
const racer=(directory:string,base:string,hold:number)=>{
 const script=join(directory,"racer.ts");
 writeFileSync(script,`import {snapshotLeaseTakeV1} from ${JSON.stringify(module)};const release=await snapshotLeaseTakeV1(${JSON.stringify(base)},"lane",${JSON.stringify(suffix)},process.pid,false);process.stdout.write(release===undefined?"lost":"won");if(release!==undefined)await new Promise(done=>setTimeout(done,${hold}));release?.();`);
 return script;
};
const race=(script:string,count:number):Promise<string[]>=>Promise.all(Array.from({length:count},()=>new Promise<string>(done=>{let out="";const child=spawn(process.execPath,[script],{stdio:["ignore","pipe","inherit"]});child.stdout.on("data",chunk=>{out+=chunk;});child.on("close",()=>done(out));})));

test("racing processes produce exactly one winner of a free lease",scratch(async directory=>{
 const base=join(directory,"base"),results=await race(racer(directory,base,1500),8);
 expect(results.filter(row=>row==="won")).toHaveLength(1);expect(results.filter(row=>row==="lost")).toHaveLength(7);
}));

test("racing processes produce exactly one reclaimer of the lease of a dead process",scratch(async directory=>{
 const base=join(directory,"base");plant(base,"lane","999999");
 const results=await race(racer(directory,base,1500),8);
 expect(results.filter(row=>row==="won")).toHaveLength(1);
}));

test("the scenario table is answered the same by the lease and by an independent Python evaluator",scratch(async directory=>{
 const live=process.ppid,base=join(directory,"base"),own:Record<string,string>={};
 for(const row of fixture.scenarios){
  const name=row.name.replace(/[^a-z]+/gu,"-");rmSync(join(base,name+suffix),{recursive:true,force:true});
  if(row.owner!=="none")plant(base,name,row.owner==="dead"?"999999":row.owner==="live"?String(live):row.owner==="self"?String(process.pid):undefined);
  const release=await snapshotLeaseTakeV1(base,name,suffix,process.pid,row.reentrant);own[row.name]=release===undefined?"busy":"taken";release?.();
  expect(own[row.name],row.name).toBe(row.expect);
 }
 const oracle=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),String(live),String(process.pid)],{encoding:"utf8"});
 expect(JSON.parse(oracle.stdout)).toEqual(own);
}));

test("a release never removes a lease another process has taken over, and the owner is visible while held",scratch(async directory=>{
 const base=join(directory,"base"),release=(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid))!;
 expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBe(process.pid);
 const successor=processIdentityForPidV1(process.ppid);
 writeFileSync(join(base,"lane"+suffix,"owner"),String(successor.pid));
 writeFileSync(join(base,"lane"+suffix,"started-at"),String(successor.startMs));
 release();expect(existsSync(join(base,"lane"+suffix))).toBe(true);expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBe(process.ppid);
}));

test("a release is idempotent and cannot remove a newer lease of the same process",scratch(async directory=>{
 const base=join(directory,"base"),old=(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false))!;
 old();
 const current=(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false))!;
 old();
 expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBe(process.pid);
 current();expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBeUndefined();
}));

test("lease generations agree with the independent ownership model",scratch(async directory=>{
 const actual:Record<string,boolean[]>={};
 for(const scenario of fixture.generations){
  const base=join(directory,scenario.name),releases=new Map<string,()=>void>();
  actual[scenario.name]=[];
  for(const step of scenario.steps){
   if(step.take!==undefined)releases.set(step.take,(await snapshotLeaseTakeV1(base,"lane",suffix))!);
   else releases.get(step.release)!();
   const held=snapshotLeaseOwnerV1(base,"lane",suffix)!==undefined;
   expect(held,scenario.name).toBe(step.held);
   actual[scenario.name]!.push(held);
  }
 }
 const oracle=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),String(process.ppid),String(process.pid),"generations"],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(actual);
}));

test("a reused PID cannot pin a snapshot lane to the prior process",scratch(async directory=>{
 const base=join(directory,"base"),lock=join(base,"lane"+suffix);
 plant(base,"lane",String(process.pid));
 writeFileSync(join(lock,"started-at"),String(ownProcessIdentityV1().startMs-60_000));
 expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBeUndefined();
 const release=(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false))!;
 try{
  expect(readFileSync(join(lock,"started-at"),"utf8")).toBe(String(ownProcessIdentityV1().startMs));
  expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBe(process.pid);
 }finally{release();}
}));

test("the owning generation stays live until its last reentrant release",scratch(async directory=>{
 const base=join(directory,"base"),outer=(await snapshotLeaseTakeV1(base,"lane",suffix))!;
 let finish!:()=>void;
 const wait=new Promise<void>(resolve=>{finish=resolve;});
 const inner=snapshotLeaseGuardV1(base,"lane",suffix,()=>wait);
 try{
  outer();
  expect(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false)).toBeUndefined();
 }finally{finish();await inner;}
 expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBeUndefined();
}));

test("a lease never appears without its owner: the staging folder is renamed whole",scratch(async directory=>{
 const base=join(directory,"base"),release=(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid))!;
 expect(readFileSync(join(base,"lane"+suffix,"owner"),"utf8")).toBe(String(process.pid));release();
 expect(existsSync(join(base,"lane"+suffix))).toBe(false);
}));

test("the guard runs the work under a lease and refuses while a live process holds it",scratch(async directory=>{
 const base=join(directory,"base");let inside:number|undefined;
 await snapshotLeaseGuardV1(base,"lane",suffix,async()=>{inside=snapshotLeaseOwnerV1(base,"lane",suffix);});
 expect(inside).toBe(process.pid);expect(existsSync(join(base,"lane"+suffix))).toBe(false);
 plant(base,"held",String(process.ppid));
 await expect(snapshotLeaseGuardV1(base,"held",suffix,async()=>"x")).rejects.toThrow("snapshot-lane-busy: held");
 expect(snapshotLeaseOwnerV1(base,"held",suffix)).toBe(process.ppid);
}));

test("the sweep removes the leftovers of a crashed taker and nothing else",scratch(async directory=>{
 const base=join(directory,"base");mkdirSync(join(base,".lane.1.ab.new"),{recursive:true});mkdirSync(join(base,".lane.1.ab.dead"),{recursive:true});plant(base,"lane",String(process.pid));
 snapshotLeaseSweepV1(base,Date.now()+2*3600_000);
 expect([existsSync(join(base,".lane.1.ab.new")),existsSync(join(base,".lane.1.ab.dead")),existsSync(join(base,"lane"+suffix))]).toEqual([false,false,true]);
}));


test("a killed base mutation holder releases kernel custody before reclamation",scratch(async directory=>{
 const base=join(directory,"base"),script=join(directory,"holder.ts");mkdirSync(base,{recursive:true});plant(base,"lane","999999");
 writeFileSync(script,`import {withSnapshotLeaseMutationV1} from ${JSON.stringify(module)};await withSnapshotLeaseMutationV1(${JSON.stringify(base)},async()=>{process.stdout.write("held");await new Promise(()=>{});});`);
 const child=spawn(process.execPath,[script],{stdio:["ignore","pipe","inherit"]});await new Promise<void>((done,reject)=>{child.stdout.once("data",()=>done());child.once("error",reject);child.once("close",code=>reject(Error("holder exited "+code)));});
 const pending=Promise.resolve(snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false));let resolved=false;void pending.then(()=>{resolved=true;});await new Promise(done=>setTimeout(done,150));expect(resolved).toBe(false);child.kill();await new Promise(done=>child.once("close",done));const release=await pending;expect(release).toBeDefined();await release?.();
}));


test("lane custody survives different temporary directories and recovers after owner death",scratch(async directory=>{
 const base=join(directory,"base"),script=racer(directory,base,20_000),otherTmp=join(directory,"other-temp");mkdirSync(otherTmp,{recursive:true});
 const child=spawn(process.execPath,[script],{stdio:["ignore","pipe","inherit"],env:{...process.env,TMPDIR:otherTmp,TMP:otherTmp,TEMP:otherTmp}});
 const result=await new Promise<string>((done,reject)=>{child.stdout.once("data",data=>done(String(data)));child.once("error",reject);child.once("close",code=>reject(Error("holder exited "+code)));});
 expect(result).toBe("won");expect(await snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false)).toBeUndefined();child.kill();await new Promise(done=>child.once("close",done));const release=await snapshotLeaseTakeV1(base,"lane",suffix,process.pid,false);expect(release).toBeDefined();release?.();
}));

test("private lane lease proof rejects forged, replaced and released owners",scratch(async directory=>{
 const base=join(directory,"base"),release=(await snapshotLeaseTakeV1(base,"lane",suffix))!,lock=join(base,"lane"+suffix);
 expect(()=>snapshotRequireLeaseV1(release,base,"lane",suffix)).not.toThrow();expect(()=>snapshotRequireLeaseV1(()=>{},base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");
 const generation=readFileSync(join(lock,"generation"),"utf8");writeFileSync(join(lock,"generation"),"replaced");expect(()=>snapshotRequireLeaseV1(release,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");
 writeFileSync(join(lock,"generation"),generation);expect(()=>snapshotRequireLeaseV1(release,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");release();expect(()=>snapshotRequireLeaseV1(release,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");
}));

test("lane proof binds PID start and rejects a different lease",scratch(async directory=>{
 const base=join(directory,"base"),first=(await snapshotLeaseTakeV1(base,"first",suffix))!,second=(await snapshotLeaseTakeV1(base,"second",suffix))!,lock=join(base,"first"+suffix),start=readFileSync(join(lock,"started-at"),"utf8");
 try{expect(()=>snapshotRequireLeaseV1(first,base,"second",suffix)).toThrow("actual-held-snapshot-lease-required");writeFileSync(join(lock,"started-at"),String(Number(start)-60000));expect(()=>snapshotRequireLeaseV1(first,base,"first",suffix)).toThrow("actual-held-snapshot-lease-required");expect(()=>snapshotRequireLeaseV1(second,base,"second",suffix)).not.toThrow();writeFileSync(join(lock,"started-at"),start);expect(()=>snapshotRequireLeaseV1(first,base,"first",suffix)).toThrow("actual-held-snapshot-lease-required");}finally{first();second();}
}));

test("same-PID fallback retains reentrancy without granting private proof",scratch(async directory=>{
 const base=join(directory,"base"),lock=join(base,"lane"+suffix);plant(base,"lane",String(process.pid));writeFileSync(join(lock,"started-at"),String(ownProcessIdentityV1().startMs));writeFileSync(join(lock,"generation"),"unowned");
 const fallback=await snapshotLeaseTakeV1(base,"lane",suffix);expect(fallback).toBeDefined();expect(()=>snapshotRequireLeaseV1(fallback!,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");fallback!();expect(existsSync(lock)).toBe(true);
}));

import {Database} from "bun:sqlite";
import Ajv from "ajv";
import proofCases from "./proofs.json";
import proofSchema from "./proofs.schema.json";
test("lane proof vectors agree with independent SQLite and schema",scratch(async directory=>{
 const validate=new Ajv({strict:true}).compile(proofSchema),db=new Database(":memory:");expect(validate(proofCases)).toBe(true);
 try{for(const row of proofCases.cases){const base=join(directory,row.mutation),release=(await snapshotLeaseTakeV1(base,"lane",suffix))!,lock=join(base,"lane"+suffix);let handle=release,name="lane";
  if(row.mutation==="released")release();else if(row.mutation==="generation")writeFileSync(join(lock,"generation"),"other");else if(row.mutation==="start")writeFileSync(join(lock,"started-at"),"1");else if(row.mutation==="owner")writeFileSync(join(lock,"owner"),"999999");else if(row.mutation==="other-lane")name="other";else if(row.mutation==="forged")handle=()=>{};
  let accepted=true;try{snapshotRequireLeaseV1(handle,base,name,suffix);}catch{accepted=false;}const oracle=(db.query("SELECT ? = 'none' AS accepted").get(row.mutation) as {accepted:number}).accepted===1;expect(accepted,row.mutation).toBe(row.accepted);expect(accepted,row.mutation).toBe(oracle);release();}}finally{db.close();}
}));

test("reentrant lease proofs share one process birth and a rewritten owner file stays refused after restoring its bytes",scratch(async directory=>{
 const base=join(directory,"base"),first=(await snapshotLeaseTakeV1(base,"lane",suffix))!,lock=join(base,"lane"+suffix),start=readFileSync(join(lock,"started-at"),"utf8");
 const second=(await snapshotLeaseTakeV1(base,"lane",suffix))!;writeFileSync(join(lock,"started-at"),String(Number(start)-60000));
 try{expect(()=>snapshotRequireLeaseV1(first,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");expect(()=>snapshotRequireLeaseV1(second,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");writeFileSync(join(lock,"started-at"),start);expect(()=>snapshotRequireLeaseV1(first,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");expect(()=>snapshotRequireLeaseV1(second,base,"lane",suffix)).toThrow("actual-held-snapshot-lease-required");}finally{first();second();}
}));

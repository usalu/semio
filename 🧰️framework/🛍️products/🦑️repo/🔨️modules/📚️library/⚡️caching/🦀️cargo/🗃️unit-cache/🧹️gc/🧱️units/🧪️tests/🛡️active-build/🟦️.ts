import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join,relative,resolve,sep} from "node:path";
import {acquireResourceLease} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {tryLockSessionV1} from "../../../🌱️incremental/🟦️.ts";
import {UNIT_POLICY_V1 as policy,collectUnitsV1,holdProfileCompilersV1,profileLeasePortV1,profileLeaseResourceV1,profileLivePortV1,unitProfilesV1,type ProfileLeasePortV1,type ProfileLivePortV1} from "../../🟦️.ts";
import {pruneLaneUnitsV1} from "../../../🪦️lane-units/🟦️.ts";
import {enterLaneV1,holdLaneV1,lanePathsV1} from "../../../../🧵️lane/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "./🧬️schema/🔣️.json";

const hour=3600000,checkout=resolve(import.meta.dir).split(sep+"🧰️framework")[0]!,posix=["darwin","linux"].includes(process.platform);
type Scenario=(typeof fixture.scenarios)[number];
type Phase=Scenario["phases"][number];
const workspace=(prefix:string):Readonly<{root:string;store:string;leases:string}>=>{
 for(const base of [tmpdir(),"/tmp"]){
  if(!existsSync(base)||!relative(checkout,realpathSync(base)).startsWith(".."))continue;
  const root=mkdtempSync(join(realpathSync(base),prefix)),store=join(root,".cache/b/r/m"),leases=join(root,".cache/b/l/m/data");
  mkdirSync(leases,{recursive:true});mkdirSync(store,{recursive:true});return Object.freeze({root,store,leases});
 }
 throw Error(`No temporary directory outside the checkout ${checkout} exists for a private test workspace`);
};
const make=(store:string,profile:string,crate:string,hash:string,ageHours:number):string=>{
 const path=join(store,profile,"build",crate,hash);mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
 writeFileSync(join(path,"fingerprint","invoked.timestamp"),"x");writeFileSync(join(path,".lock"),"");writeFileSync(join(path,"out","lib.rlib"),Buffer.alloc(4096,1));
 const when=(Date.now()-ageHours*hour)/1000;for(const target of[join(path,"out","lib.rlib"),join(path,"fingerprint","invoked.timestamp"),join(path,"fingerprint"),join(path,"out"),join(path,".lock"),path])utimesSync(target,when,when);
 return path;
};
const idOf=(path:string):string=>basename(dirname(path))+"/"+basename(path);
const oracle=():string[][][]=>{const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures/🔣️.json"),join(import.meta.dir,"../../🧬️schema/🔣️.json")]);expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);return JSON.parse(new TextDecoder().decode(run.stdout));};

/** 🧭️ A holder that is really there: the compiler's own shared build-directory lock of a native Cargo (a child process, the way Cargo's fine-grained locking holds it), the shared build lease of a launcher, or the live marker of an entered lane. */
async function start(kind:Phase["holder"],ws:Readonly<{store:string;leases:string}>,profile:string):Promise<()=>Promise<void>>{
 if(kind==="none")return async()=>undefined;
 if(kind==="restart-hold"){
  const root=join(ws.store,"u"),id=profile.split("/")[2]!;
  enterLaneV1(root,id).release();
  const path=lanePathsV1(root,id).metadata,original=readFileSync(path);
  expect(holdLaneV1(root,id,Date.now())).toBe(true);
  return async()=>{writeFileSync(path,original);};
 }
 const found=unitProfilesV1(ws.store).find(row=>relative(ws.store,row.profileDirectory).split(sep).join("/")===profile)!;
 if(kind==="native-compiler"){
  const lock=join(found.profileDirectory,policy.compilerLocks[0]!),child=Bun.spawn(["python3","-I","-c","import fcntl,sys,time;f=open(sys.argv[1],'a');fcntl.flock(f,fcntl.LOCK_SH);print('locked',flush=True);time.sleep(120)",lock],{stdout:"pipe"});
  await child.stdout.getReader().read();return async()=>{child.kill();await child.exited;};
 }
 if(kind==="build-lease"){const lease=await acquireResourceLease({directory:ws.leases,resource:profileLeaseResourceV1(found),mode:"shared",signal:new AbortController().signal,timeoutMs:0});return async()=>lease.release();}
 const live=join(ws.store,profile.split("/").slice(0,3).join("/"),"v");mkdirSync(live,{recursive:true});const marker=join(live,process.pid+"-abc123");writeFileSync(marker,JSON.stringify({...ownProcessIdentityV1()}));return async()=>{rmSync(marker,{force:true});};
}

/** 🏁️ The window of a check-then-delete race: the holder appears on the second look the collector takes at the profile, after it measured and planned and before it removes. */
function raced(kind:Phase["holder"],ws:Readonly<{store:string;leases:string}>,profile:string){
 const directory=join(ws.store,profile);let looks=0;
 let release=async()=>{};
 const lock=(path:string)=>kind==="native-compiler"&&path===join(directory,policy.compilerLocks[0]!)&&++looks>1?"held" as const:tryLockSessionV1(path);
 const real=profileLeasePortV1(ws.store),leases:ProfileLeasePortV1=async row=>{
  if(row.profileDirectory===directory){
   if(kind==="build-lease"&&++looks>1)return "busy";
   if(kind==="restart-hold"&&++looks===2)release=await start(kind,ws,profile);
  }
  return real(row);
 };
 const liveReal=profileLivePortV1(ws.store),live:ProfileLivePortV1=row=>kind==="lane-marker"&&row.profileDirectory===directory&&++looks>1?true:liveReal(row);
 return {lock,leases,live,release:()=>release()};
}

test("the scenario fixture is closed",()=>{
 const ajv=new Ajv({strict:true,allErrors:true});ajv.addSchema(schema,"active.json");
 const validate=ajv.compile({$ref:"active.json#/definitions/Fixture"});expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 expect(new Set(fixture.scenarios.map(row=>row.name)).size).toBe(fixture.scenarios.length);
 for(const scenario of fixture.scenarios){expect(new Set(scenario.units.map(unit=>unit.crate+"/"+unit.hash)).size,scenario.name).toBe(scenario.units.length);expect(scenario.phases.at(-1)!.holder,scenario.name+": every scenario ends released").toBe("none");}
});

test("the independent Python oracle agrees with the fixture on every phase of every scenario",()=>{
 expect(oracle()).toEqual(fixture.scenarios.map(scenario=>scenario.phases.map(phase=>[...phase.removed].sort())));
});

test.skipIf(!posix)("a collection during an active build deletes nothing that build uses and a collection after the release reclaims it: every scenario of the fixture, with the real locks of each holder",async()=>{
 for(const scenario of fixture.scenarios){
  const ws=workspace("units-active-");
  try{
   const paths=new Map(scenario.units.map(unit=>[unit.crate+"/"+unit.hash,make(ws.store,unit.profile,unit.crate,unit.hash,unit.ageHours)]));
   for(const profile of new Set(scenario.units.map(unit=>unit.profile)))writeFileSync(join(ws.store,profile,policy.compilerLocks[0]!),"");
   for(const phase of scenario.phases){
    const race=phase.appearsAfterPlan===true?raced(phase.holder as Phase["holder"],ws,scenario.holderProfile):undefined;
    const stop=race?.release??await start(phase.holder as Phase["holder"],ws,scenario.holderProfile);
    try{
     const ports=race??{lock:tryLockSessionV1,leases:profileLeasePortV1(ws.store),live:profileLivePortV1(ws.store)};
     const result=await collectUnitsV1(ws.store,{dryRun:false,needBytes:()=>10**12,budgetBytes:0,...ports});
     expect(result.removed.map(row=>idOf(row.path)).sort(),scenario.name+": "+phase.name).toEqual([...phase.removed].sort());
     for(const[id,path]of paths)if((phase.removed as string[]).includes(id))expect(existsSync(path),scenario.name+": "+id+" is gone").toBe(false);
    }finally{await stop();}
    for(const id of phase.removed)paths.delete(id);
    for(const[id,path]of paths)expect(existsSync(path),scenario.name+": "+phase.name+": "+id+" stays").toBe(true);
   }
  }finally{rmSync(ws.root,{recursive:true,force:true});}
 }
},120000);

test.skipIf(!posix)("the check is the exclusion: while units are removed the collector holds the build-directory lock of the profile, so a compiler that starts then waits, and it lets go when it is done",async()=>{
 const ws=workspace("units-exclusion-");
 try{
  const profile="u/l/d/b/debug",directory=join(ws.store,profile),victim=make(ws.store,profile,"serde","a1a1",90),lock=join(directory,policy.compilerLocks[0]!);writeFileSync(lock,"");
  const seen:string[]=[],probe=(path:string)=>{if(path===join(victim,".lock")){const other=tryLockSessionV1(lock);seen.push(other==="held"?"excluded":"open");if(typeof other==="object")other.release();}return tryLockSessionV1(path);};
  const result=await collectUnitsV1(ws.store,{dryRun:false,needBytes:()=>10**12,budgetBytes:0,lock:probe,leases:profileLeasePortV1(ws.store),live:profileLivePortV1(ws.store)});
  expect(result.removed.map(row=>row.path)).toEqual([victim]);expect(seen,"measuring takes no exclusion, removing does").toEqual(["open","excluded"]);
  const after=holdProfileCompilersV1({profileDirectory:directory},tryLockSessionV1);expect(after,"released after the removal").not.toBe("held");if(after!=="held")after.release();
 }finally{rmSync(ws.root,{recursive:true,force:true});}
});

test.skipIf(!posix)("pruning the superseded units of a lane before a build enters it leaves a lane a native compiler holds, and and goes on once it is released",async()=>{
 const ws=workspace("units-prune-"),root=join(ws.store,"u");
 try{
  mkdirSync(join(root,"locks"),{recursive:true});
  const profile="u/l/p123456/prototype",directory=join(ws.store,profile),paths=["a1a1","b2b2","c3c3","d4d4","e5e5"].map((hash,index)=>make(ws.store,profile,"serde",hash,100-index*10));writeFileSync(join(directory,policy.compilerLocks[0]!),"");
  const volume=()=>({capacityBytes:100,usedBytes:99}),stop=await start("native-compiler",ws,profile);
  try{
   const held=await pruneLaneUnitsV1(root,"p123456",{volume,dryRun:false});expect(held.kind).toBe("held");expect(paths.every(existsSync)).toBe(true);
  }finally{await stop();}
  const released=await pruneLaneUnitsV1(root,"p123456",{volume,dryRun:false});expect(released.kind,"without a holder the pruning goes on to its own evidence rule").toBe("no-evidence");
 }finally{rmSync(ws.root,{recursive:true,force:true});}
});

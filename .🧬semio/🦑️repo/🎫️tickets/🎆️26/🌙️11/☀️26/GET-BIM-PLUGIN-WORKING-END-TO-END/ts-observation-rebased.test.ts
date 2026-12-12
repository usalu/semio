import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {plugin} from "bun";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {resolve,join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
const root=process.cwd(),ticket=import.meta.dir, staged=process.env.FENCE_STAGED==="1";
const witness=JSON.parse(readFileSync(join(ticket,"ts-observation-rebased-witness.json"),"utf8"));
const patch=readFileSync(join(ticket,"ts-observation-rebased.patch"),"utf8");
const digest=(s:string)=>createHash("sha256").update(s).digest("hex");
if(staged){
 expect(digest(patch)).toBe(witness.patchSha256);
 const lines=patch.split(/(?<=\n)/u),result=new Map<string,string>();let i=0;
 while(i<lines.length&&lines[i]){
  const name=lines[i]!.slice(6).trimEnd(),path=resolve(root,name),before=readFileSync(path,"utf8");expect(digest(before)).toBe(witness[name].before);const old=before.split(/(?<=\n)/u);let pos=0,out:string[]=[];i+=2;
  while(i<lines.length&&lines[i]!.startsWith("@@ ")){
   const match=lines[i]!.match(/^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/u)!;const at=Number(match[1])-1;out.push(...old.slice(pos,at));pos=at;i++;
   while(i<lines.length&&!lines[i]!.startsWith("--- ")&&[" ","+","-"].includes(lines[i]![0]!)){
    const kind=lines[i]![0],value=lines[i]!.slice(1);if(kind!=="+"){expect(old[pos]).toBe(value);pos++;}if(kind!=="-")out.push(value);i++;
   }
  }
  out.push(...old.slice(pos));const after=out.join("");expect(digest(after)).toBe(witness[name].after);result.set(path,after);
 }
 plugin({name:"isolated-observation-patch",setup(build){build.onLoad({filter:/host-capacity\/.*\.(?:ts|json)$/u},args=>{const contents=result.get(args.path)??readFileSync(args.path,"utf8");return args.path.endsWith(".json")?{contents:`export default ${contents}`,loader:"js"}:{contents,loader:"ts"};});}});
}
const base=resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const gate=await import(join(base,"🎫️gate/🟦️.ts"));
const status=await import(join(base,"🎫️gate/📖️status/🟦️.ts"));
const decision=await import(join(base,"📏️decision/🟦️.ts"));
const handover=await import(join(base,"🎫️gate/🤝️handover/🟦️.ts"));
const schema=await import(join(base,"🧬️schema/🔣️.json"));
const warden=staged?await import(join(base,"🛡️warden/🔁️loop/🟦️.ts")):undefined;
const fixture=await import(join(base,"🧪️tests/🧫️fixtures/🔣️.json"));
const policy=decision.readHostCapacityPolicyV1({...fixture.default.policy,wait:{...fixture.default.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const host={version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
test.skipIf(!staged)("observation schemas match independent Ajv vectors",()=>{
 const validator=new Ajv({strict:false});validator.addSchema(schema.default,"capacity");
 const vectors=JSON.parse(readFileSync(join(ticket,"observation-schema-vectors.json"),"utf8"));
 const grant={id:"vector0001",operation:"command",jobs:1,cpu:1,reservedMegabytes:4000,admittedAtMs:1,observedMegabytes:128,pid:42,startMs:10,bootAtMs:2};
 const stats={peakMegabytes:128,observations:1,deviationMegabytes:0};
 for(const vector of vectors){const validate=validator.getSchema(`capacity#/definitions/${vector.kind}`)!;expect(validate({...vector.kind==="Grant"?grant:stats,...vector.fields}),vector.name).toBe(vector.valid);}
});
const until=async(check:()=>boolean)=>{for(let i=0;i<200&&!check();i++)await sleep(5);expect(check()).toBe(true);};
test("failed sample invalidates a same-owner old tree and retains its booking",async()=>{
 const directory=mkdtempSync(join(ticket,"🗑️generated/","observation-fence-")),pending:((value:number|null)=>void)[]=[],db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ?1=0 then ?2 else ?3 end as charged").get(0,4000,128) as {charged:number};
  await gate.withHostCapacityV1({directory,policy,request:{id:gate.newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:()=>new Promise(resolve=>pending.push(resolve))},async(handle:any)=>{
   const row=join(directory,"grants",`${handle.id}.json`),stats=join(directory,"grants",`${handle.id}.stats`);
   await until(()=>pending.length>=2);pending[0]!(128);await until(()=>existsSync(stats));
   const first=JSON.parse(readFileSync(row,"utf8")),sidecar=JSON.parse(readFileSync(stats,"utf8"));
   sidecar.observedTree={pid:first.pid,startMs:first.startMs,bootAtMs:first.bootAtMs,megabytes:128,scope:"a".repeat(64)};writeFileSync(stats,JSON.stringify(sidecar));
   if(staged){
    const valid=status.readGrants(directory,Date.now(),policy,undefined,undefined,false).find((x:any)=>x.id===handle.id);expect(valid.observedMegabytes).toBe(128);expect(valid.observedTree.megabytes).toBe(128);
    writeFileSync(stats,JSON.stringify({...sidecar,observationId:"mismatch000"}));
    const mismatch=status.readGrants(directory,Date.now(),policy,undefined,undefined,false).find((x:any)=>x.id===handle.id);expect(mismatch.observedMegabytes).toBeNull();expect(mismatch.observationUncertain).toBe(true);
    writeFileSync(stats,JSON.stringify(sidecar));writeFileSync(row,JSON.stringify({...first,observationAtMs:Date.now()-60001}));
    const expired=status.readGrants(directory,Date.now(),policy,undefined,undefined,false).find((x:any)=>x.id===handle.id);expect(expired.observedMegabytes).toBeNull();expect(expired.observationUncertain).toBe(true);
    writeFileSync(row,JSON.stringify(first));
   }
   pending[1]!(null);await sleep(15);
   const raw=JSON.parse(readFileSync(row,"utf8"));expect(raw.observedMegabytes).toBeNull();
   const reading=status.readGrants(directory,Date.now(),policy,undefined,undefined,false).find((x:any)=>x.id===handle.id);expect(reading).toBeDefined();expect(reading.observedMegabytes).toBeNull();expect(reading.observationUncertain).toBe(true);if(staged){const at=Date.now()+3600000,graph={...reading,operation:"graph-plan",admittedAtMs:Date.now()-3600000},unretained={...reading,retainReservation:false};expect(decision.decideHostCapacityV1(policy,{...host,atMs:at},[graph],[],at).unrealizedMegabytes).toBe(4000);expect(decision.decideHostCapacityV1(policy,{...host,atMs:at},[unretained],[],at).unrealizedMegabytes).toBe(4000);}if(warden){const watched=warden.readHostWardenGrantsV1(join(directory,"warden"),{policy,nowMs:Date.now()}).find((x:any)=>x.id===handle.id);expect(watched.reservedMegabytes).toBe(oracle.charged);}expect(decision.chargedHostMegabytesV1({...policy,memory:{...policy.memory,unobserved:{afterMilliseconds:1,keepMegabytes:0,keepBasisPoints:0}}},reading,Date.now()+1000)).toBe(oracle.charged);
  });
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(!staged)("fresh generation vectors agree with independent SQL",()=>{
 const fixture=JSON.parse(readFileSync(join(ticket,"ts-observation-generation-fixture.json"),"utf8"));
 const directory=mkdtempSync(join(ticket,"🗑️generated/","observation-vectors-")),db=new Database(":memory:");mkdirSync(join(directory,"grants"));
 try{
  const query=db.query("select case when ?1 is not null and ?1=?2 and ?3<=?4 and ?4-?3<=?5 and ?6 is not null then ?6 else null end as value");
  for(const vector of fixture.cases){
   const grant={id:"vector0001",operation:"command",jobs:1,cpu:1,reservedMegabytes:4000,admittedAtMs:1,pid:42,startMs:10,bootAtMs:2,observedMegabytes:vector.value,...vector.mainId===null?{}:{observationId:vector.mainId},observationAtMs:vector.at};
   writeFileSync(join(directory,"grants","vector0001.stats"),JSON.stringify({peakMegabytes:128,observations:1,deviationMegabytes:0,...vector.statsId===null?{}:{observationId:vector.statsId}}));
   const sql=query.get(vector.mainId,vector.statsId,vector.at,fixture.now,fixture.maximumAge,vector.value) as {value:number|null};
   expect(sql.value,vector.name).toBe(vector.expected);const reading=status.withGrantStatsV1(directory,grant,fixture.now,fixture.maximumAge);expect(reading.observedMegabytes,vector.name).toBe(sql.value);expect(reading.observationUncertain===true,vector.name).toBe(sql.value===null);
  }
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("adopted owner never inherits the predecessor observation",async()=>{
 const at=Date.now(),id="adopt00001",token="abcdefghijklmnopqrstuv",birth=JSON.parse(readFileSync(join(ticket,"handover-birth-fixture.json"),"utf8")),grant={id,operation:"command",jobs:1,cpu:1,reservedMegabytes:4000,admittedAtMs:at-10,pid:birth.previous.pid,startMs:birth.previous.startMs,bootAtMs:1000,observedMegabytes:128,...staged?{observationId:"sample0001",observationAtMs:at-5}:{},handover:{token,fromPid:42,fromStarted:"parent",offeredAtMs:at-1}};
 let published:any;
 const ledger={protocol:schema.default.definitions.Protocol.const,takeLock:()=>true,grantPath:()=>"scratch",readJson:()=>grant,writeGrant:async(_:unknown,row:unknown)=>{published=row;},alive:()=>true,holderStart:()=>({startMs:birth.successor.startMs}),bootAt:()=>1000,modified:()=>at,delay:async()=>undefined,checkResourceLeaseControl:()=>undefined,fence:()=>({holds:()=>true,release:()=>undefined})};
 const result=await handover.claimHostGrantHandoverV1(ledger as never,{policy,control,environment:{},parent:async()=>({pid:42,started:"parent"}),write:()=>undefined} as never,"scratch",`${id}.${token}`,{operation:"command"} as never,"en",()=>at,43);
 const db=new Database(":memory:");const oracle=db.query("select ?1 as pid, ?2 as startMs, null as observedMegabytes").get(birth.successor.pid,birth.successor.startMs) as typeof birth.expected;db.close();expect(oracle).toEqual(birth.expected);expect(result).toBeDefined();expect(published.pid).toBe(oracle.pid);expect(published.startMs).toBe(oracle.startMs);expect(published.observedMegabytes).toBeNull();expect(published.observationId).toBeUndefined();expect(published.observationAtMs).toBeUndefined();expect(published.observationUncertain).toBe(true);
});

test.skipIf(!staged)("an unknown successor birth never takes the grant lock or publishes",async()=>{
 const birth=JSON.parse(readFileSync(join(ticket,"handover-birth-fixture.json"),"utf8"));
 for(const value of birth.invalidBirths){let locks=0,writes=0;const ledger={protocol:schema.default.definitions.Protocol.const,holderStart:()=>({startMs:value}),takeLock:()=>{locks++;return true;},writeGrant:()=>{writes++;}};
  const result=await handover.claimHostGrantHandoverV1(ledger as never,{policy,control,environment:{},parent:async()=>undefined,write:()=>undefined} as never,"scratch","adopt00001.abcdefghijklmnopqrstuv",{operation:"command"} as never,"en",()=>Date.now(),birth.successor.pid);
  expect(result).toBeUndefined();expect(locks).toBe(0);expect(writes).toBe(0);
 }
});

test("a physical native ledger never enters the directory claimant",async()=>{
 const directory=mkdtempSync(join(ticket,"🗑️generated/","handover-physical-"));let parents=0,body=0;
 try{
  const ledgerSchema=await import(join(base,"🎫️gate/🧬️schema/ledger.json"));writeFileSync(join(directory,ledgerSchema.default.const.protocolFile),ledgerSchema.default.const.protocolText);
  await expect(gate.withHostCapacityV1({directory,policy,request:{id:"request0001",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8",[schema.default.definitions.Protocol.const.handoverEnvironment]:"adopt00001.abcdefghijklmnopqrstuv"},parent:async()=>{parents++;return undefined;},write:()=>undefined},async()=>{body++;})).rejects.toThrow();
  expect(parents).toBe(0);expect(body).toBe(0);expect(readFileSync(join(directory,ledgerSchema.default.const.protocolFile),"utf8")).toBe(ledgerSchema.default.const.protocolText);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(!staged)("the claimant uses the real local process birth",async()=>{
 const at=Date.now(),id="adopt00002",token="abcdefghijklmnopqrstuv",own=status.holderStartV1(process.pid).startMs;
 const grant={id,operation:"command",jobs:1,cpu:1,reservedMegabytes:4000,admittedAtMs:at-10,pid:42,startMs:100,bootAtMs:1000,observedMegabytes:128,handover:{token,fromPid:42,fromStarted:"parent",offeredAtMs:at-1}};let published:any;
 const ledger={protocol:schema.default.definitions.Protocol.const,takeLock:()=>true,grantPath:()=>"scratch",readJson:()=>grant,writeGrant:async(_:unknown,row:unknown)=>{published=row;},alive:()=>true,holderStart:status.holderStartV1,bootAt:()=>1000,modified:()=>at,delay:async()=>undefined,checkResourceLeaseControl:()=>undefined,fence:()=>({holds:()=>true,release:()=>undefined})};
 const result=await handover.claimHostGrantHandoverV1(ledger as never,{policy,control,environment:{},parent:async()=>({pid:42,started:"parent"}),write:()=>undefined} as never,"scratch",`${id}.${token}`,{operation:"command"} as never,"en",()=>at,process.pid);
 expect(result).toBeDefined();expect(published.pid).toBe(process.pid);expect(published.startMs).toBe(own);expect(published.observedMegabytes).toBeNull();
});

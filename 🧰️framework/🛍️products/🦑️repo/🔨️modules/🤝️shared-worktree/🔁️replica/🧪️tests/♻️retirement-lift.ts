/** ♻️ Contract: a retirement that asks for it (`autoLift`) is lifted by the fleet itself once the origin attests a drained queue on the current publish level, and the lifted origin is on probation: a put of it that differs from the head of its path is dropped by the receiver, which retires the origin again (2026-12-12: a retired old binary parks for good and so could never reach the former manual lift condition).
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `RetirementPolicy` `ProbationPutCase` `RetirementWatchCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import attestFixture from "../../🩺️attest/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {liftDrainedRetirementsV1,readRetirementV1,retireAfterProbationBreachV1,writeAttestationV1,writeRetirementV1,type FleetAttestationV1} from "../../🩺️attest/🟦️.ts";
import {PUBLISH_FLOOR_POLICY_V1,REBASELINE_POLICY_V1,RETIREMENT_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {appendEventsV1,formatHlcV1,storeBlobV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-lift-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const level=PUBLISH_FLOOR_POLICY_V1.currentPublishCode;
const hlcOf=(ms:number,origin:string):string=>`${String(ms).padStart(13,"0")}-000000-${origin}`;
const sample=attestFixture.verdicts[0]!.attestations.a as unknown as FleetAttestationV1;
const attestation=(origin:string,wallMs:number,incoming:number,publishCode:number|undefined):FleetAttestationV1=>({...sample,originId:origin,wallMs,queue:{...sample.queue,incoming},...publishCode===undefined?{}:{publishCode},expected:357000,daemonDigest:"abababababababababababababababababababababababababababababababab"}) as FleetAttestationV1;
const put=async(store:string,fact:FleetAttestationV1):Promise<void>=>{await writeAttestationV1(store,fact);writeFileSync(join(store,"v1","origins",fact.originId,"activity.json"),JSON.stringify({version:1,originId:fact.originId,stage:"pause",done:1,total:1,wallMs:fact.wallMs,sinceMs:fact.wallMs,progressMs:fact.wallMs,startedMs:fact.wallMs,turnMs:1,stages:{},absorb:{examined:0,left:0,settled:0}}));};

test("the watch lifts a retirement with autoLift when the origin drained on the current publish level, and only then",async()=>{
 const store=temp("watch"),now=Date.now(),old=now-RETIREMENT_POLICY_V1.minimumRetiredMilliseconds-1000;
 const retire=(origin:string,autoLift:boolean,ms=old)=>writeRetirementV1(store,{version:1,originId:origin,by:"server",hlc:hlcOf(ms,"server"),wallMs:ms,reason:"test",retired:true,...autoLift?{autoLift}:{}});
 mkdirSync(join(store,"v1","origins"),{recursive:true});
 await retire("drained",true);await retire("busy",true);await retire("manual",false);await retire("young",true,now-1000);await retire("old-code",true);await retire("below",true);await retire("silent",true);
 await put(store,attestation("server",now,0,level));
 await put(store,attestation("drained",now,5,level));
 await put(store,attestation("busy",now,500,level));
 await put(store,attestation("manual",now,5,level));
 await put(store,attestation("young",now,5,level));
 await put(store,attestation("old-code",now,5,undefined));
 await put(store,attestation("below",now,5,level-1));
 expect(await liftDrainedRetirementsV1(store,"server",now)).toEqual(["drained"]);
 const lifted=await readRetirementV1(store,"drained");
 expect(lifted?.retired).toBe(false);
 expect(lifted?.by).toBe("server");
 expect(lifted?.probation).toEqual({untilMs:now+RETIREMENT_POLICY_V1.probationMilliseconds});
 expect(lifted!.hlc>hlcOf(old,"server")).toBe(true);
 for(const origin of ["busy","manual","young","old-code","below","silent"])expect((await readRetirementV1(store,origin))?.retired,origin).toBe(true);
 expect(await liftDrainedRetirementsV1(store,"server",now),"a lifted origin is not lifted twice").toEqual([]);
 await put(store,attestation("busy",now,200,level));
 expect(await liftDrainedRetirementsV1(store,"server",now)).toEqual(["busy"]);
 expect(await liftDrainedRetirementsV1(store,"busy",now+1),"a machine never lifts its own retirement").toEqual([]);
 expect(await retireAfterProbationBreachV1(store,"server","drained",{path:"a.txt",hlc:hlcOf(now,"drained")},now+2)).toBe(true);
 const again=await readRetirementV1(store,"drained");
 expect([again?.retired,again?.autoLift,again?.probation]).toEqual([true,true,undefined]);
 expect(again!.hlc>lifted!.hlc).toBe(true);
 expect(again?.reason).toContain("a.txt");
 expect(await retireAfterProbationBreachV1(store,"server","drained",{path:"b.txt",hlc:hlcOf(now,"drained")},now+3),"an origin that is retired is not retired again").toBe(false);
 const healed=now+RETIREMENT_POLICY_V1.minimumRetiredMilliseconds+10;
 await put(store,attestation("server",healed,0,level));await put(store,attestation("drained",healed,5,level));
 expect(await liftDrainedRetirementsV1(store,"server",healed),"a stale-base peer is lifted by the fleet once drained, without an operator").toEqual(["drained"]);
 expect(await retireAfterProbationBreachV1(store,"server","drained",{path:"c.txt",hlc:hlcOf(healed,"drained")},Date.now())).toBe(true);
 expect((await readRetirementV1(store,"drained"))?.autoLift,"a second breach within the window is a strike, not an arm").toBeUndefined();
 const real=healed,early=real+RETIREMENT_POLICY_V1.minimumRetiredMilliseconds+10,late=real+RETIREMENT_POLICY_V1.struckMinimumRetiredMilliseconds+10;
 await put(store,attestation("server",early,0,level));await put(store,attestation("drained",early,5,level));
 expect(await liftDrainedRetirementsV1(store,"server",early),"a strike is kept for the struck minimum").toEqual([]);
 await put(store,attestation("server",late,0,level));await put(store,attestation("drained",late,5,level));
 expect(await liftDrainedRetirementsV1(store,"server",late),"a strike is lifted by the fleet after its cooldown, no person needed").toEqual(["drained"]);
},60_000);

test("a lifted origin is on probation: a put that differs from the head is dropped and retires it again, identical and new paths are applied",async()=>{
 const store=temp("probation"),clock={now:Date.now()},events:ReplicaEventV1[]=[],roots={old:temp("old"),apply:temp("apply"),third:temp("third")};
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const old=await open(roots.old,"old"),apply=await open(roots.apply,"apply",event=>events.push(event)),third=await open(roots.third,"third");
 const write=(name:string,text:string):void=>{mkdirSync(join(roots.old,"lift"),{recursive:true});writeFileSync(join(roots.old,name),text);utimesSync(join(roots.old,name),new Date(clock.now),new Date(clock.now));clock.now+=1;};
 const settle=async():Promise<void>=>{await publishOnceV1(old);await followOnceV1(apply);};
 const lift=async():Promise<void>=>{clock.now+=1;await writeRetirementV1(store,{version:1,originId:"old",by:"server",hlc:hlcOf(clock.now,"server"),wallMs:clock.now,reason:"",retired:false,probation:{untilMs:clock.now+RETIREMENT_POLICY_V1.probationMilliseconds}});clock.now+=5001;};
 try{
  write("lift/a.txt","before\n");await settle();
  await lift();await publishOnceV1(old);
  write("lift/a.txt","before\n");write("lift/new.txt","a new path\n");await settle();await settle();
  expect(readFileSync(join(roots.apply,"lift","new.txt"),"utf8")).toBe("a new path\n");
  expect((await readRetirementV1(store,"old"))?.retired).toBe(false);
  await followOnceV1(third);mkdirSync(join(roots.third,"lift"),{recursive:true});writeFileSync(join(roots.third,"lift","a.txt"),"newer head of another origin\n");await publishOnceV1(third);await followOnceV1(apply);
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8")).toBe("newer head of another origin\n");
  write("lift/a.txt","stale content of an old tree\n");await settle();
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8")).toBe("newer head of another origin\n");
  const retired=await readRetirementV1(store,"old");
  expect([retired?.retired,retired?.autoLift,retired?.by]).toEqual([true,true,"apply"]);
  const finding=events.find(event=>event.event==="refused"&&event.reason==="probation");
  expect(finding?.origin).toBe("old");
  expect(finding?.message).toContain(" / ");
  expect(finding?.message).toContain("Bewährung");
  const audit=readFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;path:string});
  expect(audit.filter(row=>row.reason==="probation").map(row=>row.path)).toEqual(["lift/a.txt"]);
  clock.now+=5001;write("lift/a.txt","another stale content\n");await settle();
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8"),"the retirement rule takes over").toBe("newer head of another origin\n");
 }finally{await closeReplicaV1(old);await closeReplicaV1(apply);await closeReplicaV1(third);}
},120_000);

test("a lifted origin that is in step edits and deletes on the head of its path unhindered, while a stale base, a regressive put and a stale delete retire it again",async()=>{
 const store=temp("fast-forward"),clock={now:Date.now()},roots={old:temp("old"),apply:temp("apply"),third:temp("third")};
 const open=(worktree:string,originId:string):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now});
 const old=await open(roots.old,"old"),apply=await open(roots.apply,"apply"),third=await open(roots.third,"third");
 const at=(root:string,name:string):string=>join(root,"lift",name),text=(root:string,name:string):string|undefined=>{try{return readFileSync(at(root,name),"utf8");}catch{return undefined;}};
 const write=(root:string,name:string,body:string):void=>{mkdirSync(join(root,"lift"),{recursive:true});writeFileSync(at(root,name),body);clock.now+=1;};
 const settle=async():Promise<void>=>{await publishOnceV1(old);await followOnceV1(apply);};
 const lift=async():Promise<void>=>{clock.now+=1;await writeRetirementV1(store,{version:1,originId:"old",by:"server",hlc:hlcOf(clock.now,"server"),wallMs:clock.now,reason:"",retired:false,probation:{untilMs:clock.now+RETIREMENT_POLICY_V1.probationMilliseconds}});clock.now+=5001;};
 const retired=async():Promise<boolean|undefined>=>(await readRetirementV1(store,"old"))?.retired;
 try{
  write(roots.old,"a.txt","one\n");write(roots.old,"b.txt","b one\n");await settle();
  await lift();
  write(roots.old,"new.txt","a new path\n");await settle();await settle();
  write(roots.old,"a.txt","two, edited on the head\n");await settle();
  expect(text(roots.apply,"a.txt"),"a fast-forward edit is admitted").toBe("two, edited on the head\n");
  rmSync(at(roots.old,"a.txt"));clock.now+=1;await settle();
  expect(text(roots.apply,"a.txt"),"a fast-forward delete is admitted").toBeUndefined();
  expect(await retired()).toBe(false);
  await followOnceV1(third);write(roots.third,"b.txt","b two of another origin\n");await publishOnceV1(third);await followOnceV1(apply);
  write(roots.old,"b.txt","b stale, on an old base\n");await settle();
  expect(text(roots.apply,"b.txt"),"a stale base is refused").toBe("b two of another origin\n");
  expect(await retired()).toBe(true);
  const blob=async(body:string):Promise<Readonly<{sha256:string;bytes:number}>>=>{const file=join(roots.old,"blob.tmp");writeFileSync(file,body);return storeBlobV1(store,"old",file);};
  const stale=await blob("b stale, on an old base\n"),older=await blob("b one\n");
  const inject=async(event:Partial<FleetEventV1>):Promise<void>=>{clock.now+=1;await appendEventsV1(store,"old",[{version:1,hlc:formatHlcV1({ms:clock.now,counter:0},"old"),operation:"put",path:"lift/b.txt",base:null,...event}]);await followOnceV1(apply);};
  await lift();
  await inject({sha256:older.sha256,bytes:older.bytes,executable:false,base:stale.sha256});
  expect(text(roots.apply,"b.txt"),"a regressive put (older content on a base that is not the head) is refused").toBe("b two of another origin\n");
  expect(await retired()).toBe(true);
  await lift();
  await inject({operation:"delete",base:stale.sha256});
  expect(text(roots.apply,"b.txt"),"a delete on a stale base is refused").toBe("b two of another origin\n");
  expect(await retired()).toBe(true);
 }finally{await closeReplicaV1(old);await closeReplicaV1(apply);await closeReplicaV1(third);}
},120_000);

test("a lifted origin that builds on the content of a put the receiver holds as a proven fast-forward is not retired",async()=>{
 const store=temp("held-base"),clock={now:Date.now()},events:ReplicaEventV1[]=[],roots={old:temp("old"),apply:temp("apply"),third:temp("third")};
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const old=await open(roots.old,"old"),apply=await open(roots.apply,"apply",event=>events.push(event)),third=await open(roots.third,"third");
 const write=(name:string,text:string):void=>{mkdirSync(join(roots.old,"lift"),{recursive:true});writeFileSync(join(roots.old,name),text);clock.now+=1;};
 const settle=async():Promise<void>=>{await publishOnceV1(old);await followOnceV1(apply);};
 try{
  write("lift/a.txt","held content\n");await settle();
  await followOnceV1(third);mkdirSync(join(roots.third,"lift"),{recursive:true});writeFileSync(join(roots.third,"lift","a.txt"),"head of the fleet\n");clock.now+=1;await publishOnceV1(third);await followOnceV1(apply);
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8")).toBe("head of the fleet\n");
  clock.now+=1;const lifted=hlcOf(clock.now,"server");await writeRetirementV1(store,{version:1,originId:"old",by:"server",hlc:lifted,wallMs:clock.now,reason:"",retired:false,probation:{untilMs:clock.now+RETIREMENT_POLICY_V1.probationMilliseconds}});clock.now+=5001;
  mkdirSync(join(roots.old,".cache","f","boot"),{recursive:true});writeFileSync(join(roots.old,REBASELINE_POLICY_V1.resyncedFile),JSON.stringify({version:1,hlc:lifted}));
  const held=createHash("sha256").update("held content\n").digest("hex"),head=createHash("sha256").update("head of the fleet\n").digest("hex");
  mkdirSync(join(roots.apply,".cache","f"),{recursive:true});
  writeFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),JSON.stringify({version:1,wallMs:clock.now,origin:"m13",hlc:hlcOf(clock.now-1000,"m13"),path:"lift/a.txt",operation:"put",sha256:held,base:head,head,reason:"publish-held"})+"\n");
  write("lift/a.txt","built on the held put\n");await settle();
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8")).toBe("built on the held put\n");
  expect((await readRetirementV1(store,"old"))?.retired).toBe(false);
  expect(events.some(event=>event.event==="refused"&&event.reason==="probation")).toBe(false);
 }finally{await closeReplicaV1(old);await closeReplicaV1(apply);await closeReplicaV1(third);}
},120_000);

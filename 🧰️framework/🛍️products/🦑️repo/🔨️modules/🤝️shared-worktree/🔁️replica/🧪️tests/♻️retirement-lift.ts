/** ♻️ Contract: a retirement that asks for it (`autoLift`) is lifted by the fleet itself once the origin attests a drained queue on the current publish level, and the lifted origin is on probation: a put of it that differs from the head of its path is dropped by the receiver, which retires the origin again (2026-12-12: a retired old binary parks for good and so could never reach the former manual lift condition).
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `RetirementPolicy` `ProbationPutCase` `RetirementWatchCase` */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import attestFixture from "../../🩺️attest/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {liftDrainedRetirementsV1,readRetirementV1,retireAfterProbationBreachV1,writeAttestationV1,writeRetirementV1,type FleetAttestationV1} from "../../🩺️attest/🟦️.ts";
import {PUBLISH_FLOOR_POLICY_V1,RETIREMENT_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-lift-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const level=PUBLISH_FLOOR_POLICY_V1.currentPublishCode;
const hlcOf=(ms:number,origin:string):string=>`${String(ms).padStart(13,"0")}-000000-${origin}`;
const sample=attestFixture.verdicts[0]!.attestations.a as unknown as FleetAttestationV1;
const attestation=(origin:string,wallMs:number,incoming:number,publishCode:number|undefined):FleetAttestationV1=>({...sample,originId:origin,wallMs,queue:{...sample.queue,incoming},...publishCode===undefined?{}:{publishCode}}) as FleetAttestationV1;

test("the watch lifts a retirement with autoLift when the origin drained on the current publish level, and only then",async()=>{
 const store=temp("watch"),now=Date.now(),old=now-RETIREMENT_POLICY_V1.minimumRetiredMilliseconds-1000;
 const retire=(origin:string,autoLift:boolean,ms=old)=>writeRetirementV1(store,{version:1,originId:origin,by:"server",hlc:hlcOf(ms,"server"),wallMs:ms,reason:"test",retired:true,...autoLift?{autoLift}:{}});
 mkdirSync(join(store,"v1","origins"),{recursive:true});
 await retire("drained",true);await retire("busy",true);await retire("manual",false);await retire("young",true,now-1000);await retire("old-code",true);await retire("below",true);await retire("silent",true);
 await writeAttestationV1(store,attestation("drained",now,5,level));
 await writeAttestationV1(store,attestation("busy",now,500,level));
 await writeAttestationV1(store,attestation("manual",now,5,level));
 await writeAttestationV1(store,attestation("young",now,5,level));
 await writeAttestationV1(store,attestation("old-code",now,5,undefined));
 await writeAttestationV1(store,attestation("below",now,5,level-1));
 expect(await liftDrainedRetirementsV1(store,"server",now)).toEqual(["drained"]);
 const lifted=await readRetirementV1(store,"drained");
 expect(lifted?.retired).toBe(false);
 expect(lifted?.by).toBe("server");
 expect(lifted?.probation).toEqual({untilMs:now+RETIREMENT_POLICY_V1.probationMilliseconds});
 expect(lifted!.hlc>hlcOf(old,"server")).toBe(true);
 for(const origin of ["busy","manual","young","old-code","below","silent"])expect((await readRetirementV1(store,origin))?.retired,origin).toBe(true);
 expect(await liftDrainedRetirementsV1(store,"server",now),"a lifted origin is not lifted twice").toEqual([]);
 await writeAttestationV1(store,attestation("busy",now,200,level));
 expect(await liftDrainedRetirementsV1(store,"server",now)).toEqual(["busy"]);
 expect(await liftDrainedRetirementsV1(store,"busy",now+1),"a machine never lifts its own retirement").toEqual([]);
 expect(await retireAfterProbationBreachV1(store,"server","drained",{path:"a.txt",hlc:hlcOf(now,"drained")},now+2)).toBe(true);
 const again=await readRetirementV1(store,"drained");
 expect([again?.retired,again?.autoLift,again?.probation]).toEqual([true,undefined,undefined]);
 expect(again!.hlc>lifted!.hlc).toBe(true);
 expect(again?.reason).toContain("a.txt");
 expect(await retireAfterProbationBreachV1(store,"server","drained",{path:"b.txt",hlc:hlcOf(now,"drained")},now+3),"an origin that is retired is not retired again").toBe(false);
},60_000);

test("a lifted origin is on probation: a put that differs from the head is dropped and retires it again, identical and new paths are applied",async()=>{
 const store=temp("probation"),clock={now:Date.now()},events:ReplicaEventV1[]=[],roots={old:temp("old"),apply:temp("apply")};
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const old=await open(roots.old,"old"),apply=await open(roots.apply,"apply",event=>events.push(event));
 const write=(name:string,text:string):void=>{mkdirSync(join(roots.old,"lift"),{recursive:true});writeFileSync(join(roots.old,name),text);clock.now+=1;};
 const settle=async():Promise<void>=>{await publishOnceV1(old);await followOnceV1(apply);};
 const lift=async():Promise<void>=>{clock.now+=1;await writeRetirementV1(store,{version:1,originId:"old",by:"server",hlc:hlcOf(clock.now,"server"),wallMs:clock.now,reason:"",retired:false,probation:{untilMs:clock.now+RETIREMENT_POLICY_V1.probationMilliseconds}});clock.now+=5001;};
 try{
  write("lift/a.txt","before\n");await settle();
  await lift();
  write("lift/a.txt","before\n");write("lift/new.txt","a new path\n");await settle();
  expect(readFileSync(join(roots.apply,"lift","new.txt"),"utf8")).toBe("a new path\n");
  expect((await readRetirementV1(store,"old"))?.retired).toBe(false);
  write("lift/a.txt","stale content of an old tree\n");await settle();
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8")).toBe("before\n");
  const retired=await readRetirementV1(store,"old");
  expect([retired?.retired,retired?.autoLift,retired?.by]).toEqual([true,undefined,"apply"]);
  const finding=events.find(event=>event.event==="refused"&&event.reason==="probation");
  expect(finding?.origin).toBe("old");
  expect(finding?.message).toContain(" / ");
  expect(finding?.message).toContain("Bewährung");
  const audit=readFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;path:string});
  expect(audit.filter(row=>row.reason==="probation").map(row=>row.path)).toEqual(["lift/a.txt"]);
  clock.now+=5001;write("lift/a.txt","another stale content\n");await settle();
  expect(readFileSync(join(roots.apply,"lift","a.txt"),"utf8"),"the retirement rule takes over").toBe("before\n");
 }finally{await closeReplicaV1(old);await closeReplicaV1(apply);}
},120_000);

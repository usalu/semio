/** 👷️ Contract: the worker takes a renewal that did not get its memory as "try later for memory", never as a refusal of the content: it runs the promote run as a worker does, over the real trampoline, capacity and verification with a gate that has no publication memory, and writes no failure record, so the fleet status does not say "refused".
 * @see ../🟦️.ts
 * @see ../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts `promoteImplementationV1` */
import{afterAll,expect,test}from"bun:test";
import{chmodSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{sealedEntryOfV1}from"../../../🟦️.ts";
import{createPromotionFailurePublisherV1}from"../../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts";
import{promoteImplementationV1}from"../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import{oldToolsFindingsV1}from"../../../../🚢️fleet-status/🖥️hosts/🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"deferred-worker-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const at=(path:string)=>JSON.stringify(new URL(path,import.meta.url).href);
const renewal=`const{startImplementationV1}=await import(${at("../../../🚦️trampoline/🟦️.ts")});
const{withSealedPromotionCapacityV1}=await import(${at("../🟦️.ts")});
const{manualHostScheduleV1}=await import(${at("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⏱️manual-schedule/🟦️.ts")});
const clock=manualHostScheduleV1(1000,0),grants=new Map();
const until=signal=>new Promise((_done,fail)=>{if(signal.aborted)fail(signal.reason);else signal.addEventListener("abort",()=>fail(signal.reason),{once:true});});
const gate={check:()=>256,declare:()=>true,guard:async()=>undefined,
 read:environment=>{const id=environment.SEMIO_HOST_CAPACITY_GRANT;return grants.has(id)?{id,jobs:1,cpu:1,reservedMegabytes:grants.get(id),retainReservation:true}:undefined;},
 reserve:input=>{const id="g"+(grants.size+1),granted=input.quietMegabytes===undefined?until(input.signal):Promise.resolve().then(()=>{grants.set(id,input.quietMegabytes);return{jobs:1,megabytes:input.megabytes,environment:{SEMIO_HOST_CAPACITY_GRANT:id}};});return{granted,release:()=>{grants.delete(id);},ended:async()=>{}};},
 upgrade:signal=>until(signal)};
await clock.drive(startImplementationV1(process.cwd(),["repo","test-file"],process.env,{entry:"door.ts",
 promotionCapacity:(environment,write,signal,work,ports)=>withSealedPromotionCapacityV1(environment,write,signal,work,{...ports,...gate,schedule:clock.schedule,size:()=>({megabytes:989,segmentMegabytes:989,capMegabytes:989,basis:"learned"})}),
 promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{await demand.due();return{status:"fresh",pointer:{digest:"a".repeat(64)}};}}));
process.exit(process.exitCode??0);`;

test.skipIf(process.platform==="win32")("a worker whose renewal gave up for memory waits for memory, keeps no failure record and reads as not refused",async()=>{
 const root=fresh(),script=join(root,"renewal.ts"),repo=join(root,"repo"),store=fresh();
 mkdirSync(sealedEntryOfV1(root,"door.ts").directory,{recursive:true});writeFileSync(script,renewal);writeFileSync(repo,`#!/bin/sh\nexec "${process.execPath}" "${script}"\n`);chmodSync(repo,0o755);
 const port=promoteImplementationV1(root,repo,{PATH:process.env.PATH,SEMIO_HOST_CAPACITY_DIRECTORY:fresh()},60_000,Date.now,async()=>({exact:false,reason:"source",detail:"a.ts"}),()=>{},undefined);
 const answer=await port.promote("c1",new AbortController().signal);
 expect(answer).toMatchObject({ready:false,memory:{seconds:300}});
 expect(answer.cause).toBeUndefined();expect(answer.fault).toBeUndefined();
 expect(await createPromotionFailurePublisherV1({store:()=>store,origin:"g1-m10"})(answer)).toBe(false);
 expect(existsSync(join(store,"v1","origins","g1-m10","promotion-failure.json"))).toBe(false);
 expect(existsSync(join(sealedEntryOfV1(root,"door.ts").directory,"verifications.jsonl"))).toBe(false);
 const now=Date.now(),[finding]=oldToolsFindingsV1({"g1-m10":{version:1,origin:"g1-m10",updatedMs:now,promotedAtMs:now-7_200_000,digest:"a".repeat(64),behindSinceMs:now-7_200_000}},now,{"g1-m10":null},{});
 expect(finding!.why?.kind).not.toBe("refused");
},120_000);

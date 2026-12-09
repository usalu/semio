/** 🪪️ Contract: a process that waits for or runs a scheduler ticket holds a warden claim for as long as the ticket is open (the warden then never ends it as a heavy command without a grant), gives it back when the ticket ends or cannot be submitted, and lightens itself once when it begins to wait (a collection before it blocks, measured). The same claim, handed to the warden as waiting, keeps the loader and everything below it out of the unadmitted list, as the independent Python oracle says.
 * @see ../../🎟️ticket/🟦️.ts
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {SCHEDULER_POLICY_V1,type JobRequestV1,type SchedulerPolicyV1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {runScheduledV1} from "../../🎟️ticket/🟦️.ts";
import {readHostWardenClaimsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {holdWardenClaimV1,openWardenClaimHoldsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🪪️hold/🟦️.ts";
import {runBuildDoorV1} from "../../../🚪️door/🟦️.ts";

const request=(id:string,agent:string,key:string):JobRequestV1=>({id,agent,workspace:"w",class:"compile",priority:"agent",depth:0,key,estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:512,limitMegabytes:512}});
const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));

test("a queued ticket holds the warden claim of its process, lightens it once, and the claim ends with the ticket",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"queued-driver-")),warden=mkdtempSync(join(tmpdir(),"queued-claims-")),policy={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000} as SchedulerPolicyV1;
 const store=createFileSchedulerStoreV1(directory,policy,{host:()=>({budgetMegabytes:600})});
 const calls:string[]=[],lights:number[][]=[],ports={hold:()=>{calls.push("claim");const release=holdWardenClaimV1("scheduler-ticket",{directory:warden});return()=>{calls.push("release");release();};},collect:()=>{calls.push("collect");},resident:()=>550,onLight:(before:number,after:number)=>{lights.push([before,after]);}};
 try{
  let free!:()=>void;const gate=new Promise<void>(resolve=>{free=resolve;});
  const first=runScheduledV1(store,request("a","a","core:a"),async()=>{await gate;return{exit:"ok" as const};});
  await sleep(40);
  const second=runScheduledV1(store,request("b","b","core:b"),async()=>({exit:"ok" as const}),ports);
  await sleep(80);
  expect(readHostWardenClaimsV1(warden,Date.now()).has(process.pid),"a queued ticket holds the claim of its process").toBe(true);
  expect(calls.filter(call=>call==="collect"),"it lightens itself once however long it waits").toHaveLength(1);
  expect(lights).toEqual([[550,550]]);
  free();
  expect([(await first).exit,(await second).exit]).toEqual(["ok","ok"]);
  expect(calls.at(-1),"the claim is given back when the ticket ends").toBe("release");
  expect(readHostWardenClaimsV1(warden,Date.now()).has(process.pid)).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});rmSync(warden,{recursive:true,force:true});}
});

test("an invalid submission gives the claim back at once",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"queued-driver-")),policy={...SCHEDULER_POLICY_V1,pollMs:5} as SchedulerPolicyV1,calls:string[]=[];
 const store=createFileSchedulerStoreV1(directory,policy,{host:()=>({budgetMegabytes:600})});
 try{
  await expect(runScheduledV1(store,{...request("c","c","core:c"),key:""},async()=>({exit:"ok" as const}),{hold:()=>{calls.push("claim");return()=>{calls.push("release");};}})).rejects.toThrow();
  expect(calls).toEqual(["claim","release"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("holds are counted per process: a door and its tickets share one claim file, and the last release removes it",()=>{
 const warden=mkdtempSync(join(tmpdir(),"hold-claims-"));
 try{
  const door=holdWardenClaimV1("repo-door",{directory:warden}),ticket=holdWardenClaimV1("scheduler-ticket",{directory:warden});
  expect(openWardenClaimHoldsV1({directory:warden})).toBe(2);
  expect(readHostWardenClaimsV1(warden,Date.now()).get(process.pid)?.stopped).toBe(false);
  door();door();
  expect(openWardenClaimHoldsV1({directory:warden}),"a release is idempotent").toBe(1);
  expect(readHostWardenClaimsV1(warden,Date.now()).has(process.pid),"the ticket keeps the claim after the door released its own").toBe(true);
  ticket();
  expect(openWardenClaimHoldsV1({directory:warden})).toBe(0);
  expect(readHostWardenClaimsV1(warden,Date.now()).has(process.pid)).toBe(false);
 }finally{rmSync(warden,{recursive:true,force:true});}
});

test("the front door takes its claim for a command that needs the build before the source snapshot and any other heavy step; a light command or a refusal never takes it",async()=>{
 const run=async(args:readonly string[])=>{
  const events:string[]=[],ports={write:()=>{},error:()=>{},exit:()=>{},load:async()=>({runLeasesCliV1:async()=>0,runCapacityCommandV1:async()=>0}),claim:async()=>{events.push("claim");},snapshot:async()=>{events.push("snapshot");return undefined;}};
  const verdict=await runBuildDoorV1("/w",args,{...process.env,SEMIO_LANGUAGE:"en"},ports);
  return{verdict,events};
 };
 expect(await run(["repo","run","a:b"]),"a full command claims first, then takes its snapshot").toEqual({verdict:"full",events:["claim","snapshot"]});
 expect((await run(["repo","run","--help"])).events,"help is light").toEqual([]);
 expect((await run(["repo","leases","status"])).events,"a light verb is answered by the door without a claim").toEqual(["snapshot"]);
 const source=readFileSync(new URL("../../../🚪️door/🏃️main/🟦️.ts",import.meta.url),"utf8");
 const ordered=[source.indexOf("const claim=async"),source.indexOf("await claim();\n   return(await import(\"../../📸️snapshot/🚪️door/🟦️.ts\"))"),source.indexOf("releaseClaim();\n  if(finishSnapshot)")];
 expect(ordered.every(at=>at>0)&&ordered[0]!<ordered[1]!&&ordered[1]!<ordered[2]!,"the main door claims once, before it imports the snapshot door of a command that takes a snapshot (light verbs such as test-file included), and releases the claim when it ends").toBe(true);
 expect(source.indexOf('Object.hasOwn((await import("../../📸️snapshot/🔣️.json"')<source.indexOf("await claim();"),"a command that takes no snapshot never loads the snapshot door nor claims there").toBe(true);
});

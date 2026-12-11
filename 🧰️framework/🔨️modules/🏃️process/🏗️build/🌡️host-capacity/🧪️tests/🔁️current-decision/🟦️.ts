/** 🔁️ A waiter decides with the decision code of the sealed snapshot that is current: the stance rule on the vectors of the independent Python oracle, the snapshot store read as data, and a seeded queue whose snapshot is promoted mid-wait (an edit of the live tree alone starts no process, a promotion starts one, once). */
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {defaultCurrentDecisionPortsV1,evaluateCurrentHostCapacityV1,freshHostEvaluatorV1,hostDecisionStanceV1,type HostDecisionInputV1} from "../../🎫️gate/🔁️current-decision/🟦️.ts";
import {FRESH_EVALUATOR_SOURCE_V1,materializeSealedDecisionV1,sealedCurrentDigestV1,sealedRunOfV1} from "../../🎫️gate/🔁️current-decision/🏛️sealed/🟦️.ts";
import {readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import library from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import vectors from "./🧫️fixtures/🔣️.json";
import live from "../🍽️starved-minimum/🧫️fixtures/🔣️live-2026-12-09.json";

import {chargeLawsPolicyV1} from "../🪨️unit-peak/🧰️plain.ts";
const DECISION="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts",REAL_ENTRY=fileURLToPath(new URL("../../📏️decision/🟦️.ts",import.meta.url));
const policy=readHostCapacityPolicyV1(chargeLawsPolicyV1(library.hostCapacity)),sha=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");
const verdict=(answer:string,extra="")=>`${extra}export function evaluateHostCapacityV1(policy,host,ledger,waiters,nowMs){return {floorMegabytes:0,unrealizedMegabytes:0,admissionAvailableMegabytes:0,headroomMegabytes:0,binding:"available",loadRoom:null,reachableMegabytes:0,decisions:waiters.map(waiter=>({id:waiter.request.id,verdict:"${answer}",jobs:1,reservedMegabytes:waiter.arrivedAtMs,reason:"${answer==="admit"?"fits":"memory"}"}))};}`;

/** The store of one entry as the sealed implementation lays it out: `current.json` names the digest, `<digest>.json` holds every file of the snapshot with its digest. */
const store=()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-")),directory=join(root,"implementation","entry");mkdirSync(directory,{recursive:true});
 const promote=(files:Record<string,string>,label:string)=>{
  const digest=sha(label+JSON.stringify(files));
  writeFileSync(join(directory,digest+".json"),JSON.stringify({version:1,root:"/workspace",entry:"x",files:Object.entries(files).map(([path,text])=>({path,sha256:sha(text),base64:Buffer.from(text).toString("base64")}))}));
  writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,digest}));
  return digest;
 };
 return {root,directory,promote,argv:(digest:string)=>["bun",join(directory,"loader.loader.js"),digest]};
};
const waiters=[{request:{id:"first"},arrivedAtMs:1_000,pid:1},{request:{id:"mine"},arrivedAtMs:2_000,pid:2}] as unknown as readonly HostWaiterV1[];
const input:HostDecisionInputV1={policy,host:live.host as unknown as HostSampleV1,ledger:[],waiters,nowMs:5_000};

test("The stance equals the Python oracle on every pair of versions, and keeps the loaded code only while the sealed snapshot is the one it loaded or there is none",()=>{
 for(const row of vectors.stances)expect(hostDecisionStanceV1(row.loaded,row.current??undefined),JSON.stringify(row)).toBe(row.expect as "keep");
 expect(vectors.stances.some(row=>row.expect==="fresh")&&vectors.stances.some(row=>row.expect==="keep")).toBe(true);
});

test("The sealed run is read from the command line and the current snapshot from the pointer of the store, never from the live tree",()=>{
 const sealed=store();
 try{
  const first=sealed.promote({[DECISION]:verdict("wait")},"one");
  expect(sealedRunOfV1(sealed.argv(first))).toEqual({directory:sealed.directory,digest:first});
  expect(sealedRunOfV1(["bun","/live/tree/entry.ts","repo"]),"a process that does not run sealed").toBeUndefined();
  expect(sealedRunOfV1(["bun",join(sealed.directory,"loader.loader.js"),"not-a-digest"])).toBeUndefined();
  expect(sealedCurrentDigestV1(sealed.directory)).toBe(first);
  const second=sealed.promote({[DECISION]:verdict("admit")},"two");
  expect(sealedCurrentDigestV1(sealed.directory),"a promotion moves it").toBe(second);
  rmSync(join(sealed.directory,"current.json"));
  expect(sealedCurrentDigestV1(sealed.directory),"an unreadable pointer").toBeUndefined();
 }finally{rmSync(sealed.root,{recursive:true,force:true});}
});

test("The decision code is taken out of the snapshot with every file it imports, checked against its digest, once per snapshot",()=>{
 const sealed=store();
 try{
  const base=DECISION.replace("/🟦️.ts",""),digest=sealed.promote({[DECISION]:`import {answer} from "./helper.ts";\n${verdict("wait")}`,[base+"/helper.ts"]:"export const answer=1;",[base+"/unrelated.ts"]:"export const other=1;"},"closure");
  const code=materializeSealedDecisionV1(sealed.directory,digest,DECISION)!;
  expect(readFileSync(code.entry,"utf8")).toContain("helper.ts");
  expect(readFileSync(join(code.entry,"..","helper.ts"),"utf8")).toBe("export const answer=1;");
  expect(()=>readFileSync(join(code.entry,"..","unrelated.ts"))).toThrow();
  expect(readFileSync(code.program,"utf8")).toBe(FRESH_EVALUATOR_SOURCE_V1);
  writeFileSync(code.entry,"changed after the extraction");
  expect(materializeSealedDecisionV1(sealed.directory,digest,DECISION)!.entry,"found, not written again").toBe(code.entry);
  expect(readFileSync(code.entry,"utf8")).toBe("changed after the extraction");
  const text=readFileSync(join(sealed.directory,digest+".json"),"utf8");
  const forged=sha("forged");writeFileSync(join(sealed.directory,forged+".json"),text.replace(sha(`import {answer} from "./helper.ts";\n${verdict("wait")}`),sha("something else")));
  expect(materializeSealedDecisionV1(sealed.directory,forged,DECISION),"a file that does not hash to its digest").toBeUndefined();
  expect(materializeSealedDecisionV1(sealed.directory,sha("missing"),DECISION)).toBeUndefined();
 }finally{rmSync(sealed.root,{recursive:true,force:true});}
});

test("An edit of the live tree alone starts no process; a new sealed snapshot is adopted at the next poll for the same place and age, with one process for every poll after it",async()=>{
 const sealed=store(),liveTree=mkdtempSync(join(tmpdir(),"live-"));
 try{
  const first=sealed.promote({[DECISION]:verdict("wait")},"one");
  let spawned=0;const ports=defaultCurrentDecisionPortsV1(sealed.argv(first),{onSpawn:()=>{spawned++;}});
  const poll=()=>evaluateCurrentHostCapacityV1(input,ports);
  expect((await poll()).decisions.map(row=>row.verdict)).toEqual(["wait","wait"]);
  for(let edit=0;edit<20;edit++){writeFileSync(join(liveTree,"decision.ts"),verdict("admit",`// half-edited ${edit}\n`));expect((await poll()).decisions[1]!.verdict,`edit ${edit} of the live tree`).toBe("wait");}
  expect(spawned,"20 edits of the live tree, 21 polls").toBe(0);
  const second=sealed.promote({[DECISION]:verdict("admit")},"two");
  const adopted=await poll();
  expect(adopted.decisions.map(row=>[row.id,row.verdict]),"the promoted code decides at the very next poll").toEqual([["first","admit"],["mine","admit"]]);
  expect(adopted.decisions.map(row=>row.reservedMegabytes),"the fresh code saw the arrival time of each waiter: place and age are kept").toEqual([1_000,2_000]);
  for(let again=0;again<10;again++)expect((await poll()).decisions[1]!.verdict).toBe("admit");
  expect(spawned,"one process for the promotion, not one per poll").toBe(1);
  sealed.promote({[DECISION]:verdict("wait")},"three");
  expect((await poll()).decisions[1]!.verdict,"the next promotion is adopted as well").toBe("wait");
  expect(spawned).toBe(2);
  expect(second).not.toBe(first);
 }finally{rmSync(sealed.root,{recursive:true,force:true});rmSync(liveTree,{recursive:true,force:true});}
});

test("A snapshot whose decision code cannot run leaves the waiter with its own verdict and is not started again at every poll",async()=>{
 const sealed=store();
 try{
  const first=sealed.promote({[DECISION]:verdict("wait")},"one");
  let spawned=0;const ports=defaultCurrentDecisionPortsV1(sealed.argv(first),{onSpawn:()=>{spawned++;}});
  sealed.promote({[DECISION]:"throw new Error('broken snapshot');"},"broken");
  for(let poll=0;poll<5;poll++)expect((await evaluateCurrentHostCapacityV1(input,ports)).decisions[1]!.verdict).toBe("wait");
  expect(spawned,"the retry delay holds the next start").toBe(1);
  const unreadable=defaultCurrentDecisionPortsV1(sealed.argv(first));
  rmSync(join(sealed.directory,"current.json"));
  expect(await evaluateCurrentHostCapacityV1(input,unreadable)).toMatchObject({decisions:[{verdict:"wait"},{verdict:"wait"}]});
  expect(defaultCurrentDecisionPortsV1(["bun","/live/tree/entry.ts"]).current(),"not a sealed run: nothing to adopt").toBeUndefined();
 }finally{rmSync(sealed.root,{recursive:true,force:true});}
});

test("The request that starved 40 minutes under stale code is admitted by the fresh evaluator of the real decision code, with the very queue it waited in",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"evaluator-"));
 try{
  const program=join(folder,"evaluator.mjs");writeFileSync(program,FRESH_EVALUATOR_SOURCE_V1);
  const evaluate=freshHostEvaluatorV1({program,entry:REAL_ENTRY});
  const answer=await evaluate({policy,host:live.host as unknown as HostSampleV1,ledger:live.grants as unknown as readonly HostGrantV1[],waiters:live.waiters as unknown as readonly HostWaiterV1[],nowMs:(live.host as {atMs:number}).atMs});
  expect(answer!.decisions[0]).toMatchObject({id:live.waiters[0]!.request.id,verdict:"admit"});
 }finally{rmSync(folder,{recursive:true,force:true});}
});

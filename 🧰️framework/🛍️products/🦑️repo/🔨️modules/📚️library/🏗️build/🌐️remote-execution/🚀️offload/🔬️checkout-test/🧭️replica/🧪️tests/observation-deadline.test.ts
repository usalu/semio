import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import observation from "../🧬️schema/🔣️.json";
import cases from "./observation-deadline.json";
import {headJudgementV1,unprovenHeadsV1} from "../⚖️judgement/🟦️.ts";

test.each(cases)("$name", async row=>{
 const source=ts.createSourceFile("replica.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const names=["CheckoutReplicaObservationErrorV1","fleetCheckoutReplicaV1"];
 const owners=names.map(name=>{
  const statement=source.statements.find(value=>(ts.isClassDeclaration(value)||ts.isFunctionDeclaration(value))&&value.name?.text===name);
  if(!statement)throw Error("Observation owner missing");
  return statement.getText(source).replace(/^export /u,"");
 });
 const code=ts.transpileModule(owners.join("\n")+";return fleetCheckoutReplicaV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const started:string[]=[],completed:string[]=[],millis=73,report=observation.divergence.milliseconds,store="/fleet",executable="/reader";
 const take=async<T>(name:string,value:T):Promise<T>=>{
  started.push(name);
  if(row.hang.includes(name))return new Promise(()=>{});
  completed.push(name);return value;
 };
 const runBoundedOffloadPhaseV1=async<T>(work:(signal:AbortSignal)=>Promise<T>,options:{milliseconds:number})=>{
  if(options.milliseconds===report){
   if(row.hang.includes("divergence")){started.push("divergence");return {kind:"timeout"};}
   if("completeAfter" in row && row.completeAfter > options.milliseconds) return {kind:"timeout"};
   return {kind:"done",value:await work(new AbortController().signal)};
  }
  expect(options.milliseconds).toBe(millis);
  const controller=new AbortController();
  let finished:{value:T}|undefined,failed:{error:unknown}|undefined;
  void work(controller.signal).then(value=>{finished={value};},error=>{if(!controller.signal.aborted)failed={error};});
  await new Promise<void>(resolve=>setImmediate(resolve));
  controller.abort();
  if(failed)throw failed.error;
  return finished?{kind:"done",value:finished.value}:{kind:"timeout"};
 };
 const ports={
  observation,runBoundedOffloadPhaseV1,headJudgementV1,unprovenHeadsV1,freshSecondsV1:60,headAuthorityV1:{origins:["g1-server"]},listOriginsV1:async()=>[],resolve:(...parts:string[])=>parts.join("/"),
  readFleetMachineV1:()=>({storeRoot:store,originId:"self"}),
  storeGateV1:{settle:()=>take("store",undefined),skip:()=>undefined},
  readAttestationV1:()=>take("attestation",{platform:"macos"}),
  readNamedReadyWorkerV1:()=>take("reader",{origin:"peer"}),
  fleetManifestDivergedOriginsV1:()=>take("divergence",new Set()),
  checkoutPeerEligibilityV1:()=>({eligible:true}),checkoutPeerTakesV1:()=>true,
  CHECKOUT_TEST_POLICY_V1:{wait:{replicaMilliseconds:millis}},
 };
 const open=new Function(...Object.keys(ports),code)(...Object.values(ports));
 const view=open("/checkout",()=>0,executable,()=>take("scheduler",undefined));
 const failure=await view.peers(undefined,undefined,"peer").then(()=>undefined,(error:unknown)=>error) as {en?:string;de?:string}|undefined;
 const db=new Database(":memory:");
 try{
  if("completeAfter" in row) {
   const decision=db.query("SELECT ?1 < ?2 AS completes").get(row.completeAfter,report) as {completes:number};
   expect(decision.completes).toBe(1);
  }
  if("unjudged" in row){
   for(const language of ["en","de"] as const)expect(failure?.[language]).toBe(observation.messages[language].unjudged.replace("{path}",store).replace("{milliseconds}",String(report)));
   return;
  }
  const result=db.query("select group_concat(value, ',') as pending from json_each(?1) where value not in (select value from json_each(?2))").get(JSON.stringify(row.started),JSON.stringify(completed)) as {pending:string};
  expect(started).toEqual(row.started);
  expect(result.pending?.split(",")??[]).toEqual([...row.pending,...row.abandoned??[]]);
  if(row.pending.length===0){expect(failure).toBeUndefined();return;}
  for(const language of ["en","de"] as const){
   const text=observation.messages[language];
   const sources=row.pending.map(name=>text.sources[name as keyof typeof text.sources].replace("{path}",()=>name==="reader"?executable:store)).join(", ");
   expect(failure?.[language]).toBe(text.deadline.replace("{milliseconds}",String(millis)).replace("{sources}",()=>sources));
  }
 }finally{db.close();}
});

test("a divergence report that stalls keeps the last complete judgement in force until it is too old",async()=>{
 const source=ts.createSourceFile("replica.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owners=["CheckoutReplicaObservationErrorV1","fleetCheckoutReplicaV1"].map(name=>source.statements.find(value=>(ts.isClassDeclaration(value)||ts.isFunctionDeclaration(value))&&value.name?.text===name)!.getText(source).replace(/^export /u,""));
 const code=ts.transpileModule(owners.join("\n")+";return fleetCheckoutReplicaV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 let at=0,stalled=false;
 const ports={
  observation,readFleetMachineV1:()=>({storeRoot:"/fleet",originId:"self"}),storeGateV1:{settle:async()=>{},skip:()=>undefined},
  readAttestationV1:async()=>({platform:"macos"}),readNamedReadyWorkerV1:async()=>({origin:"peer",platform:null,liveness:"ready"}),
  headJudgementV1,unprovenHeadsV1,freshSecondsV1:60,headAuthorityV1:{origins:["g1-server"]},listOriginsV1:async()=>[],resolve:(...parts:string[])=>parts.join("/"),
  fleetManifestDivergedOriginsV1:async()=>new Set(["peer"]),
  checkoutPeerEligibilityV1:()=>({eligible:true}),checkoutPeerTakesV1:()=>true,checkoutReadyPlatformV1:()=>true,checkoutPeerWhyV1:(rows:{origin:string}[])=>rows.map(row=>row.origin).join(),
  runBoundedOffloadPhaseV1:async(work:(signal:AbortSignal)=>Promise<unknown>,options:{milliseconds:number})=>stalled&&options.milliseconds===observation.divergence.milliseconds?{kind:"timeout"}:{kind:"done",value:await work(new AbortController().signal)},
  CHECKOUT_TEST_POLICY_V1:{wait:{replicaMilliseconds:73}},
 };
 const view=new Function(...Object.keys(ports),code)(...Object.values(ports))("/checkout",()=>at,"/reader");
 const refused=async()=>(await view.refused(undefined,undefined,"peer")).en as string;
 expect(await refused()).toBe("peer");
 stalled=true;at=observation.divergence.staleMilliseconds-1;
 expect(await refused()).toBe("peer");
 at=observation.divergence.staleMilliseconds;
 await expect(refused()).rejects.toThrow("no worker is trusted");
});

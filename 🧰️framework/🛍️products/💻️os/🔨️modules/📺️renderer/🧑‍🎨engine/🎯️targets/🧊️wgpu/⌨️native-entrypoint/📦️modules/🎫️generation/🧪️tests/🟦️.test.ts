import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createServer,type IncomingMessage,type ServerResponse} from "node:http";
import {randomBytes,timingSafeEqual} from "node:crypto";
import {basename,isAbsolute,resolve} from "node:path";
import {once} from "node:events";
import Ajv2020 from "ajv/dist/2020";
import ts from "typescript";
import schema from "../../🧬️schema/📜️generation-offer.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};

test("generation broker retains each accepted model until its own retirement",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("broker.ts",source,ts.ScriptTarget.Latest,true);
 const wanted=["offerFor","authorized","reply","withNativeGenerationBrokerV1"],functions=wanted.map(name=>tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name));
 if(functions.some(value=>!value))throw Error("Production generation broker required");
 const code=ts.transpileModule("const MAX_ACCEPTED=offerSchema.$defs.Policy.const.maximumAccepted,MAX_RELEASED=offerSchema.$defs.Policy.const.maximumReleased,MAX_RESPONSE=offerSchema.$defs.Policy.const.maximumResponseBytes;"+functions.map(value=>value!.getText(tree).replace(/^export /u,"")).join("\n")+"\nreturn withNativeGenerationBrokerV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const waitingOracle=new Ajv2020({strict:false}).compile(schema.$defs.CapacityWaiting);for(const row of rows.wait)expect(waitingOracle(row.value)).toBe(row.accepted);
 const oracle=new Ajv2020({strict:false}).compile(schema),held=new Set<number>();let generation=0,rechecks=0,acquisitions=0,clock=0,invalid=false,failFinal=false,rosterHook:undefined|(()=>Promise<void>),consumes:string[]=[],gate:undefined|{started:()=>void;wait:Promise<void>},releaseGate:undefined|{started:()=>void;wait:Promise<void>};
 const control={signal:new AbortController().signal};
 const ports={createServer,randomBytes,timingSafeEqual,basename,isAbsolute,resolve,once,Buffer,performance:{now:()=>clock},offerSchema:schema,
  validateJsonSchemaSubset:(_schema:unknown,value:unknown)=>oracle(value)?[]:[...oracle.errors??[]],
  requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},createRequestedIssuedResourceControlV1:(control:unknown)=>control,
  encodeNativeGenerationChannelV1:(port:number,capability:string)=>JSON.stringify({schema:"semio.native.generation-channel/v1",port,capability}),
  nativeRuntimeModelHeadsV1:async()=>[resolve("/models",generation.toString(16).padStart(24,"0"))],
  withNativeRuntimeReplacementModelsV1:async(_w:unknown,_i:unknown,_m:unknown,_c:unknown,_abi:unknown,run:(scope:unknown)=>Promise<unknown>)=>{const lease=acquisitions++,selected=generation;held.add(lease);try{return await run({mode:"prototype",models:[{intent:{pluginId:"stdio"},consumes:[...consumes],model:{root:resolve("/models",selected.toString(16).padStart(24,"0")),receipt:{packageId:"semio:stdio",wasmSha256:selected.toString(16).padStart(64,"0"),semanticDescriptorSha256:"b".repeat(64)}}}],recheck:async()=>{if(!held.has(lease))throw Error("released");rechecks++;if(gate){gate.started();await gate.wait}if(invalid)throw Error("invalid retained group")}})}finally{if(releaseGate){releaseGate.started();await releaseGate.wait}held.delete(lease);if(failFinal)throw Error("final group recheck failed")}}
 };
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[...consumes]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  expect((await fetch(origin+"/v1/offer")).status).toBe(403);
  const first=await (await fetch(origin+"/v1/offer",{headers})).json();expect(oracle(first)).toBe(true);expect(held.has(0)).toBe(true);
  expect((await fetch(origin+"/v1/accept/"+first.offerId,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/accept/"+first.offerId,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(204);expect(acquisitions).toBe(1);
  generation=1;const second=await (await fetch(origin+"/v1/offer",{headers})).json();expect(oracle(second)).toBe(true);expect(held.size).toBe(2);
  expect((await fetch(origin+"/v1/accept/"+second.offerId,{method:"POST",headers})).status).toBe(204);
  consumes=["stdio-base"];const changed=await (await fetch(origin+"/v1/offer",{headers})).json();expect(changed.modules[0].consumes).toEqual(["stdio-base"]);expect(acquisitions).toBe(3);
  expect((await fetch(origin+"/v1/reject/"+changed.offerId,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/retire/"+first.offerId,{method:"POST",headers})).status).toBe(204);expect([...held]).toEqual([1]);
  expect((await fetch(origin+"/v1/retire/"+first.offerId,{method:"POST",headers})).status).toBe(204);
  generation=2;const third=await (await fetch(origin+"/v1/offer",{headers})).json();expect(held.size).toBe(2);
  expect((await fetch(origin+"/v1/reject/"+third.offerId,{method:"POST",headers})).status).toBe(204);
  const db=new Database(":memory:");let retried:Response|undefined;try{for(const row of rows.retry){clock=row.elapsed;const expected=(db.query("select case when ?1 < ?2 then 204 else 200 end as status").get(row.elapsed,schema.$defs.Policy.const.rejectedRetryMilliseconds) as {status:number}).status;expect(row.status).toBe(expected);retried=await fetch(origin+"/v1/offer",{headers});expect(retried.status).toBe(row.status)}}finally{db.close()}
  const retryOffer=await retried!.json();
  expect((await fetch(origin+"/v1/reject/"+retryOffer.offerId,{method:"POST",headers})).status).toBe(204);expect([...held]).toEqual([1]);
  expect((await fetch(origin+"/v1/reject/"+third.offerId,{method:"POST",headers})).status).toBe(204);
  for(const path of rows.refused)expect((await fetch(origin+path,{method:"POST",headers})).status).toBeGreaterThanOrEqual(400);
  generation=3;const stale=await (await fetch(origin+"/v1/offer",{headers})).json();consumes=["new-dependency"];
  expect((await fetch(origin+"/v1/accept/"+stale.offerId,{method:"POST",headers})).status).toBe(409);expect([...held]).toEqual([1]);
  const refreshed=await (await fetch(origin+"/v1/offer",{headers})).json();expect(refreshed.modules[0].consumes).toEqual(["new-dependency"]);
  expect((await fetch(origin+"/v1/reject/"+refreshed.offerId,{method:"POST",headers})).status).toBe(204);
  generation=4;const staleHead=await (await fetch(origin+"/v1/offer",{headers})).json();generation=5;
  expect((await fetch(origin+"/v1/accept/"+staleHead.offerId,{method:"POST",headers})).status).toBe(409);expect([...held]).toEqual([1]);
  const refreshedHead=await (await fetch(origin+"/v1/offer",{headers})).json();expect(refreshedHead.modules[0].wasmSha256).toBe((5).toString(16).padStart(64,"0"));
  expect((await fetch(origin+"/v1/reject/"+refreshedHead.offerId,{method:"POST",headers})).status).toBe(204);
  generation=6;const fourth=await (await fetch(origin+"/v1/offer",{headers})).json();
  let started!:()=>void,unblock!:()=>void;const entered=new Promise<void>(yes=>{started=yes}),wait=new Promise<void>(yes=>{unblock=yes});gate={started,wait};
  const accepting=fetch(origin+"/v1/accept/"+fourth.offerId,{method:"POST",headers});await entered;
  expect((await fetch(origin+"/v1/reject/"+fourth.offerId,{method:"POST",headers})).status).toBe(204);
  unblock();expect((await accepting).status).toBe(409);gate=undefined;expect([...held]).toEqual([1]);
  generation=7;const fifth=await (await fetch(origin+"/v1/offer",{headers})).json();
  let began!:()=>void,resume!:()=>void;const begun=new Promise<void>(yes=>{began=yes}),pause=new Promise<void>(yes=>{resume=yes});gate={started:began,wait:pause};
  void fetch(origin+"/v1/accept/"+fifth.offerId,{method:"POST",headers}).catch(()=>{});await begun;setTimeout(resume,20);
 });
 expect(held.size).toBe(0);expect(rechecks).toBeGreaterThan(0);
 const inspectionDb=new Database(":memory:");try{for(const row of rows.pendingInspection){const result=inspectionDb.query("select case ? when 'initial' then 1 when 'retry' then 1 when 'accept' then 2 else 3 end as checks").get(row.phase) as {checks:number};expect(row.checks).toBe(result.checks)}}finally{inspectionDb.close()}
 const staleDb=new Database(":memory:");try{for(const row of rows.stalePending){const result=staleDb.query("select case when ? then 409 else 200 end as status, case when ? then 0 else 1 end as retained").get(row.changed?1:0,row.changed?1:0) as {status:number;retained:number};expect(row.status).toBe(result.status);expect(row.retained).toBe(result.retained)}}finally{staleDb.close()}
 const invalidDb=new Database(":memory:");try{for(const row of rows.invalidPending){const result=invalidDb.query("select 409 as status, case when ? = 'accepted-before-failure' then 1 else 0 end as retained").get(row.name) as {status:number;retained:number};expect(row.status).toBe(result.status);expect(row.retained).toBe(result.retained)}}finally{invalidDb.close()}
 const ownershipDb=new Database(":memory:");try{for(const row of rows.retirement){const result=ownershipDb.query("select case when ?1 = ?2 then 200 else 204 end as status").get(row.retired,row.latest) as {status:number};expect(row.expected).toBe(result.status)}}finally{ownershipDb.close()}
 gate=undefined;generation=0;consumes=[];
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  const accept=async()=>{const response=await fetch(origin+"/v1/offer",{headers});expect(response.status).toBe(200);const offer=await response.json();expect((await fetch(origin+"/v1/accept/"+offer.offerId,{method:"POST",headers})).status).toBe(204);return offer.offerId as string};
  const old=await accept();generation=1;await accept();generation=0;const current=await accept();
  expect(current).not.toBe(old);const before=acquisitions;
  expect((await fetch(origin+"/v1/retire/"+old,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(rows.retirement[0]!.expected);expect(acquisitions).toBe(before);
  expect((await fetch(origin+"/v1/retire/"+current,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(rows.retirement[1]!.expected);
 });
 expect(held.size).toBe(0);
 gate=undefined;generation=0;consumes=[];clock=0;
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  const offer=async()=>{const response=await fetch(origin+"/v1/offer",{headers});expect(response.status).toBe(200);return response.json()};
  const old=await offer();expect((await fetch(origin+"/v1/accept/"+old.offerId,{method:"POST",headers})).status).toBe(204);
  generation=1;const changed=await offer();expect((await fetch(origin+"/v1/accept/"+changed.offerId,{method:"POST",headers})).status).toBe(204);
  generation=0;const rejected=await offer();expect((await fetch(origin+"/v1/reject/"+rejected.offerId,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/retire/"+old.offerId,{method:"POST",headers})).status).toBe(204);
  expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(rows.retirement[2]!.expected);
  clock=schema.$defs.Policy.const.rejectedRetryMilliseconds;expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(200);
 });
 expect(held.size).toBe(0);
 gate=undefined;generation=0;consumes=[];invalid=false;clock=0;
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  invalid=true;failFinal=true;expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(rows.invalidPending[0]!.status);expect(held.size).toBe(rows.invalidPending[0]!.retained);
  invalid=false;failFinal=false;expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(204);
  clock=schema.$defs.Policy.const.rejectedRetryMilliseconds;const retry=await (await fetch(origin+"/v1/offer",{headers})).json();expect((await fetch(origin+"/v1/reject/"+retry.offerId,{method:"POST",headers})).status).toBe(204);
  generation=1;const refreshed=await (await fetch(origin+"/v1/offer",{headers})).json();expect(held.size).toBe(1);
  invalid=true;expect((await fetch(origin+"/v1/accept/"+refreshed.offerId,{method:"POST",headers})).status).toBe(rows.invalidPending[1]!.status);expect(held.size).toBe(rows.invalidPending[1]!.retained);
  invalid=false;generation=2;const next=await fetch(origin+"/v1/offer",{headers});expect(next.status).toBe(200);const offer=await next.json();
  expect((await fetch(origin+"/v1/accept/"+offer.offerId,{method:"POST",headers})).status).toBe(204);expect(held.size).toBe(1);
 });
 expect(held.size).toBe(0);invalid=false;
 gate=undefined;generation=0;consumes=[];clock=0;
 await run("/workspace",{},async()=>{if(rosterHook)await rosterHook();return [{pluginId:"stdio",cratePath:"component",consumes:[]}]},control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  const offer=await (await fetch(origin+"/v1/offer",{headers})).json();let started!:()=>void,resume!:()=>void,calls=0;
  const entered=new Promise<void>(yes=>{started=yes}),wait=new Promise<void>(yes=>{resume=yes});
  rosterHook=async()=>{if(++calls===1){started();await wait;throw Error("advertisement invalidated")}};
  const advertisement=fetch(origin+"/v1/offer",{headers});await entered;
  expect((await fetch(origin+"/v1/accept/"+offer.offerId,{method:"POST",headers})).status).toBe(204);
  resume();expect((await advertisement).status).toBe(rows.invalidPending[2]!.status);expect(held.size).toBe(rows.invalidPending[2]!.retained);rosterHook=undefined;
  expect((await fetch(origin+"/v1/retire/"+offer.offerId,{method:"POST",headers})).status).toBe(204);expect(held.size).toBe(0);
 });
 expect(held.size).toBe(0);
 gate=undefined;generation=0;consumes=[];clock=0;
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[...consumes]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  const first=await fetch(origin+"/v1/offer",{headers});expect(first.status).toBe(rows.stalePending[0]!.status);const stale=await first.json();expect(held.size).toBe(rows.stalePending[0]!.retained);
  generation=1;expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(rows.stalePending[1]!.status);expect(held.size).toBe(rows.stalePending[1]!.retained);
  const fresh=await fetch(origin+"/v1/offer",{headers});expect(fresh.status).toBe(200);const offer=await fresh.json();expect(offer.offerId).not.toBe(stale.offerId);expect(offer.modules[0].wasmSha256).toBe((1).toString(16).padStart(64,"0"));
  consumes=["stdio-base"];expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(rows.stalePending[2]!.status);expect(held.size).toBe(rows.stalePending[2]!.retained);
  const changed=await (await fetch(origin+"/v1/offer",{headers})).json();expect(changed.modules[0].consumes).toEqual(["stdio-base"]);
  expect((await fetch(origin+"/v1/reject/"+changed.offerId,{method:"POST",headers})).status).toBe(204);
 });
 expect(held.size).toBe(0);
 gate=undefined;generation=0;consumes=[];clock=0;
 await run("/workspace",{},async()=>{if(rosterHook)await rosterHook();return [{pluginId:"stdio",cratePath:"component",consumes:[]}]},control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  const offer=await (await fetch(origin+"/v1/offer",{headers})).json();let started!:()=>void,resume!:()=>void,calls=0;
  const entered=new Promise<void>(yes=>{started=yes}),wait=new Promise<void>(yes=>{resume=yes});
  rosterHook=async()=>{if(++calls===1){started();await wait}};
  const advertisement=fetch(origin+"/v1/offer",{headers});await entered;
  expect((await fetch(origin+"/v1/accept/"+offer.offerId,{method:"POST",headers})).status).toBe(204);
  generation=1;resume();expect((await advertisement).status).toBe(409);expect(held.size).toBe(1);rosterHook=undefined;
  expect((await fetch(origin+"/v1/retire/"+offer.offerId,{method:"POST",headers})).status).toBe(204);expect(held.size).toBe(0);
 });
 expect(held.size).toBe(0);
 gate=undefined;generation=0;consumes=[];clock=0;
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  let started!:()=>void,resume!:()=>void;const entered=new Promise<void>(yes=>{started=yes}),wait=new Promise<void>(yes=>{resume=yes});gate={started,wait};
  const before=rechecks,abandoned=fetch(origin+"/v1/offer",{headers,signal:AbortSignal.timeout(40)}).then(()=>false,()=>true);await entered;expect(await abandoned).toBe(true);
  expect(rechecks-before).toBe(rows.pendingInspection[0]!.checks);resume();gate=undefined;await new Promise(resolve=>setTimeout(resolve,30));
  const response=await fetch(origin+"/v1/offer",{headers});expect(response.status).toBe(200);const offer=await response.json();expect(rechecks-before).toBe(rows.pendingInspection[1]!.checks);
  expect((await fetch(origin+"/v1/accept/"+offer.offerId,{method:"POST",headers})).status).toBe(204);expect(rechecks-before).toBe(rows.pendingInspection[2]!.checks);
  expect((await fetch(origin+"/v1/retire/"+offer.offerId,{method:"POST",headers})).status).toBe(204);
  const replacement=await fetch(origin+"/v1/offer",{headers});expect(replacement.status).toBe(200);const next=await replacement.json();expect(rechecks-before).toBe(rows.pendingInspection[3]!.checks);
  expect((await fetch(origin+"/v1/reject/"+next.offerId,{method:"POST",headers})).status).toBe(204);
 });
 expect(held.size).toBe(0);
 gate=undefined;generation=0;consumes=[];const acceptedIds:string[]=[];
 await run("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[]}],control,"a".repeat(64),async(text:string)=>{
  const channel=JSON.parse(text),origin="http://127.0.0.1:"+channel.port,headers={Authorization:"Bearer "+channel.capability};
  for(let i=0;i<schema.$defs.Policy.const.maximumAccepted;i++){
   generation=i;const response=await fetch(origin+"/v1/offer",{headers});expect(response.status).toBe(200);const offer=await response.json();acceptedIds.push(offer.offerId);
   expect((await fetch(origin+"/v1/accept/"+offer.offerId,{method:"POST",headers})).status).toBe(204);
  }
  expect(held.size).toBe(256);
  expect((await fetch(origin+"/v1/retire/"+acceptedIds[255],{method:"POST",headers})).status).toBe(204);
  const restored=await fetch(origin+"/v1/offer",{headers});expect(restored.status).toBe(200);const restoredOffer=await restored.json();
  expect((await fetch(origin+"/v1/accept/"+restoredOffer.offerId,{method:"POST",headers})).status).toBe(204);expect(held.size).toBe(256);
  expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(204);
  generation=256;const waiting=await fetch(origin+"/v1/offer",{headers});expect(waiting.status).toBe(429);const waitBody=await waiting.json();expect(new Ajv2020({strict:false}).compile(schema.$defs.CapacityWaiting)(waitBody)).toBe(true);expect(waitBody).toEqual({schema:"semio.native.generation-wait/v1",reason:"retained-generations"});
  let releasing!:()=>void,finishRelease!:()=>void;const releaseStarted=new Promise<void>(yes=>{releasing=yes}),releaseWait=new Promise<void>(yes=>{finishRelease=yes});releaseGate={started:releasing,wait:releaseWait};
  const retiring=fetch(origin+"/v1/retire/"+acceptedIds[0],{method:"POST",headers});await releaseStarted;
  expect((await fetch(origin+"/v1/offer",{headers})).status).toBe(429);finishRelease();expect((await retiring).status).toBe(204);releaseGate=undefined;
  const resumed=await fetch(origin+"/v1/offer",{headers});expect(resumed.status).toBe(200);const candidate=await resumed.json();
  expect((await fetch(origin+"/v1/reject/"+candidate.offerId,{method:"POST",headers})).status).toBe(204);
 });
 expect(held.size).toBe(0);
 let failedServer:ReturnType<typeof createServer>|undefined;
 const failPorts={...ports,createServer:(handler:(request:IncomingMessage,response:ServerResponse)=>void)=>{failedServer=createServer(handler);return failedServer},encodeNativeGenerationChannelV1:()=>{throw Error("bootstrap failed")}};
 const failRun=new Function(...Object.keys(failPorts),code)(...Object.values(failPorts));
 await expect(failRun("/workspace",{},async()=>[{pluginId:"stdio",cratePath:"component",consumes:[]}],control,"a".repeat(64),async()=>{})).rejects.toThrow("bootstrap failed");
 expect(failedServer?.listening).toBe(false);
});

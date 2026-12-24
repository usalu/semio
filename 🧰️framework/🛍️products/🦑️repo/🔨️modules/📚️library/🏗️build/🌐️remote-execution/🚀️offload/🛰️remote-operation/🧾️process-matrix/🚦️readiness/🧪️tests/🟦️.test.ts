import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createHash,generateKeyPairSync,sign,verify} from "node:crypto";
import schema from "../🔣️.json";
import fixture from "./🔣️.json";
import {processMatrixReadinessTextV1,verifyProcessMatrixReadinessV1} from "../🟦️.ts";
import {requireProcessMatrixReadinessV1,publishProcessMatrixReadinessAdvisoryV1} from "../🏠️local.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withIssuedResourceOperationV1,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {READY_STAGES_V1,readyToolWarmEnvironmentV1} from "../../../../../🛰️sidecar/🚦️ready/🟦️.ts";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {relative} from "node:path";
import {requireProcessReadinessSourceV1} from "../📸️source.ts";
import sourceCases from "./source-cases.json" with {type:"json"};
import {runCapturedBuildSourceV1 as runReadinessEntryV1} from "../📜️entry.ts";
import {remoteExecutionLivePropertiesV1,remoteExecutionPlatformMatchesV1} from "../../../../../🟦️.ts";
import {planDispatchV1,placementIdleCountV1} from "../../../../../🗓️scheduler/⚖️placement/🟦️.ts";

test("signed source rows require canonical current publisher bytes",async()=>{
 const root=process.cwd(),entry=relative(root,fileURLToPath(new URL("../🏠️local.ts",import.meta.url))).replaceAll("\\","/"),sha256=createHash("sha256").update(readFileSync(new URL("../🏠️local.ts",import.meta.url))).digest("hex"),db=new Database(":memory:"),validator=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["mutation","accepted"],properties:{mutation:{enum:["none","digest","missing-entry","duplicate","escape","abort","extra"]},accepted:{type:"boolean"}}});
 try{for(const row of sourceCases){expect(validator(row)).toBe(true);let source:any={entry,files:[{path:entry,sha256}]};const stop=new AbortController();if(row.mutation==="digest")source.files[0].sha256="0".repeat(64);if(row.mutation==="missing-entry")source.entry="wrong";if(row.mutation==="duplicate")source.files.push({...source.files[0]});if(row.mutation==="escape")source.files[0].path="../foreign";if(row.mutation==="extra")source.files[0].extra=true;if(row.mutation==="abort")stop.abort();let accepted=true;try{await requireProcessReadinessSourceV1(root,source,stop.signal);}catch{accepted=false;}const oracle=db.query("select ?='none' accepted").get(row.mutation) as {accepted:number};expect(accepted,row.mutation).toBe(row.accepted);expect(accepted,row.mutation).toBe(Boolean(oracle.accepted));}}finally{db.close();}
});

test("the readiness entry refuses a fabricated loader proof",async()=>{
 const fake={version:1,snapshot:null,root:process.cwd(),sha256:"a".repeat(64),loaderSha256:"b".repeat(64),recheck:()=>{}};
 await expect(runReadinessEntryV1(["dev","process-matrix"],fake as never)).rejects.toThrow();
});

test("worker-specific readiness requires a fresh authentic complete observation",async()=>{
 const facts={version:1 as const,worker:fixture.worker,platform:"linux" as const,observedMs:fixture.observedMs,browserPin:"1234",browserLocation:"/browser",rustPin:"nightly",compilerPreflight:true as const,source:{entry:"publisher.ts",files:[{path:"publisher.ts",sha256:"a".repeat(64)}]},volumes:fixture.roles.map(role=>({role:role as "workspace"|"dependencies"|"products"|"rust"|"tools",freeBytes:100,totalBytes:200,freeInodes:null,totalInodes:null}))},keys=generateKeyPairSync("ed25519"),signature=sign(null,Buffer.from(processMatrixReadinessTextV1(facts)),keys.privateKey).toString("base64url"),receipt={version:1,facts,signature},authenticate=async(_worker:string,text:string,signature:string)=>verify(null,Buffer.from(text),keys.publicKey,Buffer.from(signature,"base64url"));
 expect(new Ajv({strict:true,allowUnionTypes:true}).validate({definitions:schema.definitions,$ref:"#/definitions/Receipt"},receipt)).toBe(true);
 const db=new Database(":memory:");try{expect((db.query("select count(distinct json_extract(value,'$.role')) as n from json_each(?)").get(JSON.stringify(facts.volumes)) as {n:number}).n).toBe(5);}finally{db.close();}
 expect(await verifyProcessMatrixReadinessV1(receipt,fixture.worker,fixture.platform,fixture.observedMs+59999,authenticate)).toEqual(facts);
 await expect(verifyProcessMatrixReadinessV1(receipt,fixture.worker,fixture.platform,fixture.observedMs+60001,authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixReadinessV1(receipt,"other",fixture.platform,fixture.observedMs,authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixReadinessV1(receipt,fixture.worker,"darwin",fixture.observedMs,authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixReadinessV1({...receipt,facts:{...facts,browserPin:"different"}},fixture.worker,fixture.platform,fixture.observedMs,authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixReadinessV1({...receipt,facts:{...facts,source:{...facts.source,files:[{path:"publisher.ts",sha256:"b".repeat(64)}]}}},fixture.worker,fixture.platform,fixture.observedMs,authenticate)).rejects.toThrow();
 await expect(verifyProcessMatrixReadinessV1({...receipt,facts:{...facts,volumes:[...facts.volumes.slice(0,4),facts.volumes[0]]}},fixture.worker,fixture.platform,fixture.observedMs,authenticate)).rejects.toThrow();
 await expect(requireProcessMatrixReadinessV1("/missing","other",{},new AbortController().signal)).rejects.toThrow();
});

test("Process capability is matchable only before its unique signed-observation expiry",()=>{
 const required=[{name:"semio-operation",value:"process-matrix"}],ordinary=[{name:"semio-operation",value:"tools"}],offered=[...required,{name:schema.policy.expiryProperty,value:"1700000060000"}],now=1700000000000;
 expect(remoteExecutionPlatformMatchesV1(required,offered,now)).toBe(true);expect(remoteExecutionPlatformMatchesV1(required,offered,now+60000)).toBe(false);expect(remoteExecutionPlatformMatchesV1(required,required,now)).toBe(false);expect(remoteExecutionPlatformMatchesV1(required,[...offered,offered[1]!],now)).toBe(false);expect(remoteExecutionPlatformMatchesV1(required,[required[0]!,{name:schema.policy.expiryProperty,value:"NaN"}],now)).toBe(false);expect(remoteExecutionPlatformMatchesV1(ordinary,ordinary,now+60001)).toBe(true);
 expect(remoteExecutionLivePropertiesV1([...offered,...ordinary],now)).toEqual([...offered,...ordinary]);expect(remoteExecutionLivePropertiesV1([...offered,...ordinary],now+60000)).toEqual(ordinary);
 const worker={id:"w",name:"worker",origin:"g1-m04",properties:[...offered,...ordinary],concurrency:1,running:0,waiting:true,draining:false,refusedUntilMs:0},operation={id:"x",requester:"requester",platform:required,tried:new Set<string>()},table={get:()=>undefined};
 expect(planDispatchV1([operation],[worker],table,now)).toEqual([{operation:"x",worker:"w"}]);expect(planDispatchV1([operation],[worker],table,now+60000)).toEqual([]);expect(placementIdleCountV1(operation,[worker],table,now+60000).compatible).toBe(0);expect(planDispatchV1([{...operation,platform:ordinary}],[worker],table,now+60000)).toEqual([{operation:"x",worker:"w"}]);
});

test("workspace publication runs after its producer and preserves original cancellation",async()=>{
 const runtime=new URL("../../../../../../⌨️command/⚙️runtime/🟦️.ts",import.meta.url),source=readFileSync(runtime,"utf8"),release=source.indexOf("finally{prepare?.finish();}"),call=source.indexOf("await publishProcessMatrixReadinessAdvisoryV1(");expect(release).toBeGreaterThan(0);expect(call).toBeGreaterThan(release);expect(typeof (await import(runtime.href)).runCapturedBuildSourceV1).toBe("function");
 const stop=new AbortController(),failure=Error("cancelled original"),key=schema.policy.environment;
 await expect(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:readiness-cancel",maximumElapsedMilliseconds:20000},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"test:readiness-cancel",10000,stop.signal);await publishProcessMatrixReadinessAdvisoryV1("/fixture",invocation,control,{[key]:"1"},true,async()=>{stop.abort(failure);throw failure;});})).rejects.toBe(failure);
});

test("the final workspace stage marks only bounded failure-contained advisory publication",async()=>{
 const stage=READY_STAGES_V1.find(row=>row.name==="workspace")!,key=schema.policy.environment;
 expect(readyToolWarmEnvironmentV1(stage,{})[key]).toBe(schema.policy.enabled);
 expect(readyToolWarmEnvironmentV1({...stage,name:"tools"},{[key]:"1"})[key]).toBeUndefined();
 expect(readyToolWarmEnvironmentV1({...stage,arguments:["tools","verify"]},{[key]:"1"})[key]).toBeUndefined();
 let calls=0;
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:readiness-advisory",maximumElapsedMilliseconds:20000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:readiness-advisory",10000),publish=async()=>{calls++;};
  expect(await publishProcessMatrixReadinessAdvisoryV1("/fixture",invocation,control,{},true,publish)).toBe(false);
  expect(await publishProcessMatrixReadinessAdvisoryV1("/fixture",invocation,control,{[key]:"1"},false,publish)).toBe(false);
  expect(await publishProcessMatrixReadinessAdvisoryV1("/fixture",invocation,control,{[key]:"1"},true,publish)).toBe(true);expect(calls).toBe(1);
  expect(await publishProcessMatrixReadinessAdvisoryV1("/fixture",invocation,control,{[key]:"1"},true,async(_root,_invocation,phase)=>{await withIssuedResourceOperationV1(phase,async()=>{throw Error("tracked unavailable");});})).toBe(false);
  await withIssuedResourceOperationV1(control,async()=>{calls++;});expect(calls).toBe(2);
 });
});


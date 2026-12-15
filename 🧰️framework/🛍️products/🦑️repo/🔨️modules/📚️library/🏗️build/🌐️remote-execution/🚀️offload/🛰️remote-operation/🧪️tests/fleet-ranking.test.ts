import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./fleet-ranking.json" with {type:"json"};
import {rankRemoteWorkersByLoadV1,selectRemoteWorkersV1} from "../🔌️client/🟦️.ts";

test("fresh idle headroom is a preference before the cap and failures preserve selection",async()=>{
 const validate=new Ajv().compile({type:"object",required:["ready","expireSeconds","machines","expected"],properties:{ready:{type:"array",items:{type:"string"}},expireSeconds:{type:"number"},machines:{type:"array",items:{type:"object",required:["origin","headroom","ageSeconds","worker"],properties:{origin:{type:"string"},headroom:{type:"boolean"},ageSeconds:{type:"number"},worker:{type:"object",required:["state"],properties:{state:{type:"string"}}}}}},expected:{type:"array",items:{type:"string"}}}});
 expect(validate(fixture)).toBe(true);
 const target={kind:"any" as const,capability:"graph",headroomMegabytes:1},ready=fixture.ready.map(origin=>({origin}));
 const ranked=await rankRemoteWorkersByLoadV1(ready,async()=>fixture);
 expect(selectRemoteWorkersV1(target,ranked)).toEqual(fixture.expected);
 expect(selectRemoteWorkersV1(target,await rankRemoteWorkersByLoadV1(ready,async()=>{throw Error("offline");}))).toEqual(["a","b","c","d"]);
 expect(selectRemoteWorkersV1({kind:"worker",name:"a"},ranked)).toEqual(["a"]);
 expect(selectRemoteWorkersV1(target,ranked,new Set(["e"]))).toEqual(["a","b","c","d"]);
});

test("the narrow reader validates the fleet wire schema and makes only the scheduler request",async()=>{
 const {readRemoteExecutionFleetLoadV1}=await import("../../../🚢️status/🟦️.ts");
 const {readRemoteExecutionPolicyV1}=await import("../../../🟦️.ts");
 const schema=(await import("../../../../🏃️execution/🧬️schema/🌐️remote-execution.json",{with:{type:"json"}})).default;
 const counts=Object.fromEntries(schema.definitions.Counter.required.map((key:string)=>[key,0]));
 const body={version:1,service:"semio-remote-execution",wallMs:0,expireSeconds:30,machines:[],tasks:[],queued:0,executing:0,counters:counts};
 const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/FleetLoad"});
 expect(valid(body)).toBe(true);
 const policy=readRemoteExecutionPolicyV1(),environment={[policy.environment.endpoint]:"http://example.test:1",[policy.environment.scheduler]:"http://example.test:2"},calls:string[]=[];
 const fetcher=Object.assign((url:RequestInfo|URL)=>{calls.push(String(url));return Promise.resolve(new Response(JSON.stringify(body)));},{preconnect:fetch.preconnect});
 const result=await readRemoteExecutionFleetLoadV1({root:"/nonexistent",environment},fetcher);
 expect<unknown>(result?.table).toEqual(body);expect(calls).toEqual(["http://example.test:2/v1/fleet/load"]);
 const invalid={...body,extra:true};expect(valid(invalid)).toBe(false);
 await expect(readRemoteExecutionFleetLoadV1({root:"/nonexistent",environment},Object.assign(()=>Promise.resolve(new Response(JSON.stringify(invalid))),{preconnect:fetch.preconnect}))).rejects.toThrow();
});

test("the operation uses injected load before limiting the Ready peers",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts"),declined:string[]=[];
 const ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>fixture.ready},load:async()=>fixture,openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test"}),ship:async()=>({declined:true,detail:"fixture"})};
 await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target:{kind:"any",capability:"tools",headroomMegabytes:0},budget:{seconds:30,memoryMegabytes:512},language:"en",onDeclined:worker=>declined.push(worker),ports:ports as never});
 expect(declined).toEqual(fixture.expected);
});

test("the action declares its effective memory budget to scheduler placement",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts"),{remoteExecutionPeakMegabytesV1}=await import("../../../🟦️.ts"),properties: {name:string;value:string}[][]=[];
 const ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>["worker"]},openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test"}),ship:async(input:{platform:{name:string;value:string}[]})=>{properties.push(input.platform);return {declined:true,detail:"fixture"};}};
 await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},platform:"linux-x64",budget:{seconds:30,memoryMegabytes:3072},language:"en",ports:ports as never});
 await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},platform:"linux-x64",budget:{seconds:30,memoryMegabytes:1},language:"en",ports:ports as never});
 const {remoteOperationTableV1}=await import("../📐️policy/🟦️.ts");expect(properties).toHaveLength(2);expect(remoteExecutionPeakMegabytesV1(properties[1]!)).toBe(remoteOperationTableV1().get("leases status")!.spec.memoryMegabytes);const peak=remoteExecutionPeakMegabytesV1(properties[0]!);expect(peak).toBe(3072);
 const valid=new Ajv().compile({type:"array",items:{type:"object",required:["free","committed","available","cooldown","admit"],additionalProperties:false,properties:{free:{type:"integer",minimum:0},committed:{type:"integer",minimum:0},available:{type:"integer",minimum:0},cooldown:{type:"integer",minimum:0},admit:{type:"boolean"}},allOf:[{if:{anyOf:[{properties:{available:{type:"integer",maximum:3071}}},{properties:{cooldown:{type:"integer",minimum:1,maximum:3072}}}]},then:{properties:{admit:{const:false}}},else:{properties:{admit:{const:true}}}}]}});expect(valid(fixture.placement)).toBe(true);
 const {placementHasHeadroomV1}=await import("../../../🗓️scheduler/⚖️placement/🟦️.ts");
 for(const row of fixture.placement){expect(row.available).toBe(row.free-row.committed);const worker={draining:false,running:0,concurrency:1,refusedUntilMs:0,committedMegabytes:row.committed,cooldowns:row.cooldown?[{untilMs:2,peakMegabytes:row.cooldown}]:[]},entry={report:{pressure:"normal",headroom:true,freeMegabytes:row.free}};expect(placementHasHeadroomV1(worker as never,entry as never,1,peak)).toBe(row.admit);}

});

test("an unbound named fleet reader never opens a remote session or falls back to the installed reader",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts");
 const input={root:"/unavailable",memoRoot:"/unavailable",id:"leases status",arguments:{},target:{kind:"worker" as const,name:"selected"},
  budget:{seconds:5,memoryMegabytes:64},language:"en" as const,ports:{openSession:async()=>{throw Error("unbound selection must never open a session");}}};
 for(const environment of [{},{SEMIO_FLEET_NATIVE_READER:"relative",SEMIO_TOOL_REPO:"relative"},
  {SEMIO_FLEET_NATIVE_READER:"/not-the-launcher",SEMIO_TOOL_REPO:"/launcher"}]){
  const outcome=await runRemoteOperationV1({...input,environment});
  expect(outcome).toMatchObject({kind:"fault",fault:{code:"unavailable",en:expect.stringContaining("launcher-bound fleet reader unavailable")}});
 }
});

test("zero and one ready worker need no fleet load read and empty placement reports the platform",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts");
 const validate=new Ajv().compile({type:"array",items:{type:"object",required:["platform","ready"],properties:{platform:{type:"string"},ready:{type:"array",maxItems:1,items:{type:"string"}}}}});
 expect(validate(fixture.smallFleets)).toBe(true);
 for(const {platform,ready} of fixture.smallFleets){
  const candidates=ready.map(origin=>({origin}));let loads=0;
  const load=async()=>{loads++;return undefined;};
  expect(await rankRemoteWorkersByLoadV1(candidates,load)).toEqual(candidates);
  expect(loads).toBe(0);
  if(ready.length)continue;
  const ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>[]},load,openSession:async()=>{throw Error("empty placement attempted a session");}};
  const outcome=await runRemoteOperationV1({root:"/none",memoRoot:"/none",environment:{},id:"leases status",arguments:{},target:{kind:"any",capability:"doctor",headroomMegabytes:256},platform:platform as "win32-x64",language:"en",budget:{seconds:15,memoryMegabytes:256},ports:ports as never});
  expect(outcome).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable",en:expect.stringContaining(platform),de:expect.stringContaining(platform)}});
  const local=await runRemoteOperationV1({root:"/none",memoRoot:"/none",environment:{},id:"leases status",arguments:{},target:{kind:"any",capability:"doctor",headroomMegabytes:256},language:"de",budget:{seconds:15,memoryMegabytes:256},ports:ports as never});
  expect(local).toMatchObject({kind:"fault",fault:{de:expect.stringContaining(process.platform+"-"+process.arch)}});
  expect(loads).toBe(0);
 }
});

test("incomplete named observations retain the reader path and cause in each selected language",async()=>{
 const {checkoutReplicaIncompleteV1}=await import("../../🔬️checkout-test/🧭️replica/🟦️.ts");
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts");
 const row=fixture.observationFailure;
 const replica={origin:"requester",cut:async()=>({}),peers:async()=>{throw checkoutReplicaIncompleteV1({part:"part.worker",origin:"selected",source:"source.reader",cause:"cause.unanswered",path:row.reader});}};
 const outcome=await runRemoteOperationV1({root:"/none",memoRoot:"/none",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"selected"},platform:"win32-x64",language:"de",budget:{seconds:15,memoryMegabytes:256},ports:{replica} as never});
 expect(outcome.kind).toBe("fault");
 if(outcome.kind==="fault"){
  expect(outcome.fault.en).toContain(row.reader);
  expect(outcome.fault.de).toContain(row.reader);
  expect(outcome.fault.en).toContain(row.en);
  expect(outcome.fault.de).toContain(row.de);
  expect(outcome.fault.de).not.toContain(row.en);
 }
});

test("an empty placement names, in both languages, what each worker that could not be used says about itself",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts");
 const refused=async()=>({en:": g1-m12 working in stage native 1/5; g1-m14 working in stage native 1/5: its previous attempt failed with: error: boom",de:": g1-m12 working in Stufe native 1/5; g1-m14 working in Stufe native 1/5: sein voriger Versuch scheiterte mit: error: boom"});
 const ask=(target:unknown,language:"en"|"de",replica:object)=>runRemoteOperationV1({root:"/none",memoRoot:"/none",environment:{},id:"leases status",arguments:{},target:target as never,platform:"darwin-arm64",language,budget:{seconds:15,memoryMegabytes:256},ports:{replica,load:async()=>undefined,openSession:async()=>{throw Error("empty placement attempted a session");}} as never});
 const base={origin:"requester",cut:async()=>({}),peers:async()=>[]};
 const any={kind:"any",capability:"doctor",headroomMegabytes:256};
 expect(await ask(any,"en",{...base,refused})).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable",en:"no ready checkout candidate for darwin-arm64: g1-m12 working in stage native 1/5; g1-m14 working in stage native 1/5: its previous attempt failed with: error: boom"}});
 expect(await ask({kind:"worker",name:"g1-m12"},"de",{...base,refused})).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable",de:expect.stringContaining("g1-m12 working in Stufe native 1/5")}});
 expect(await ask(any,"en",base)).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable",en:"no ready checkout candidate for darwin-arm64"}});
 expect(await ask(any,"en",{...base,refused:async()=>{throw Error("store unreadable");}})).toMatchObject({kind:"fault",fault:{en:"no ready checkout candidate for darwin-arm64"}});
});

import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./fleet-ranking.json" with {type:"json"};
import {rankRemoteWorkersByLoadV1,selectRemoteWorkersV1} from "../🔌️client/🟦️.ts";

test("fresh idle headroom is a preference before the cap and failures preserve selection",async()=>{
 const validate=new Ajv().compile({type:"object",required:["ready","expireSeconds","machines","expected"],properties:{ready:{type:"array",items:{type:"string"}},expireSeconds:{type:"number"},machines:{type:"array",items:{type:"object",required:["origin","headroom","ageSeconds","worker"],properties:{origin:{type:"string"},headroom:{type:"boolean"},ageSeconds:{type:"number"},worker:{type:"object",required:["state"],properties:{state:{type:"string"}}}}}},expected:{type:"array",items:{type:"string"}}}});
 expect(validate(fixture)).toBe(true);
 const target={kind:"any" as const,capability:"graph",headroomMegabytes:1},ready=fixture.ready.map(origin=>({origin}));
 const ranked=await rankRemoteWorkersByLoadV1(ready,async()=>fixture);
 expect(selectRemoteWorkersV1(target,ranked)).toEqual(["e","b","c","d"]);expect(selectRemoteWorkersV1({...target,headroomMegabytes:0},ranked)).toEqual(fixture.expected);
 expect(selectRemoteWorkersV1(target,await rankRemoteWorkersByLoadV1(ready,async()=>{throw Error("offline");}))).toEqual(["a","b","c","d"]);
 expect(selectRemoteWorkersV1({kind:"worker",name:"a"},ranked)).toEqual(["a"]);
 expect(selectRemoteWorkersV1(target,ranked,new Set(["e"]))).toEqual(["b","c","d","f"]);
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

test("scheduler observation ends inside its budget even when the transport does not settle", async () => {
 const {readRemoteExecutionFleetLoadV1} = await import("../../../🚢️status/🟦️.ts");
 const {readRemoteExecutionPolicyV1} = await import("../../../🟦️.ts");
 const validate = new Ajv().compile({
  type: "array", minItems: 2, items: {
   type: "object", additionalProperties: false,
   required: ["cancelBefore", "expectedError", "expectedRequests"],
   properties: {
    cancelBefore: {type:"boolean"},
    expectedError: {enum:["AbortError","TimeoutError"]},
    expectedRequests: {enum:[0,1]},
   },
  },
 });
 expect(validate(fixture.schedulerObservation)).toBe(true);
 const policy = readRemoteExecutionPolicyV1();
 const environment = {[policy.environment.endpoint]:"http://example.test:1",[policy.environment.scheduler]:"http://example.test:2"};
 for (const row of fixture.schedulerObservation) {
  const request = new AbortController();
  const signals: Array<AbortSignal | null | undefined> = [];
  if (row.cancelBefore) request.abort();
  const stalled = Promise.withResolvers<Response>();
  const fetcher = Object.assign((_url: RequestInfo|URL, init?: RequestInit) => {
   signals.push(init?.signal);
   return stalled.promise;
  }, {preconnect:fetch.preconnect});
  const observing = readRemoteExecutionFleetLoadV1({root:"/nonexistent",environment,signal:request.signal,timeoutMilliseconds:75},fetcher);
  let stop!: ReturnType<typeof setTimeout>;
  const outer = new Promise<never>((_, reject) => {
   stop = setTimeout(() => reject(Error("The observation outlived its budget")), 700);
  });
  try {
   await expect(Promise.race([observing, outer])).rejects.toMatchObject({name:row.expectedError});
  } finally {
   clearTimeout(stop);
   stalled.resolve(new Response());
  }
  expect(signals).toHaveLength(row.expectedRequests);
  expect(signals.every(signal => signal?.aborted === true)).toBe(true);
 }
}, 1000);

test("the operation ranks by injected load within the effective budget before limiting the Ready peers",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts"),declined:string[]=[];
 const ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>fixture.ready},load:async()=>fixture,openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test"}),ship:async()=>({declined:true,detail:"fixture"})};
 await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target:{kind:"any",capability:"tools",headroomMegabytes:0},budget:{seconds:30,memoryMegabytes:512},language:"en",onDeclined:worker=>declined.push(worker),ports:ports as never});
 expect(declined).toEqual(fixture.expectedWithOperationBudget);
});

test("the action declares its effective memory budget to scheduler placement",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts"),{remoteExecutionPeakMegabytesV1}=await import("../../../🟦️.ts"),properties: {name:string;value:string}[][]=[];
 const ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>["worker"],namedSetup:async()=>({ready:true,detail:"ready"})},openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test"}),ship:async(input:{platform:{name:string;value:string}[]})=>{properties.push(input.platform);return {declined:true,detail:"fixture"};}};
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
 const replica={origin:"requester",cut:async()=>({}),namedSetup:async()=>{throw checkoutReplicaIncompleteV1({part:"part.worker",origin:"selected",source:"source.reader",cause:"cause.unanswered",path:row.reader});}};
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

test("a worker whose scheduler row shows too little room for the declared peak is not asked, and the fault names every room",async()=>{
 const {remoteRoomMegabytesV1,runRemoteOperationV1}=await import("../🔌️client/🟦️.ts"),row=(origin:string,freeMegabytes:number|undefined,availableMegabytes:number|undefined,headroom=true,ageSeconds=1)=>({origin,headroom,ageSeconds,worker:{state:"idle"},...freeMegabytes===undefined?{}:{freeMegabytes},...availableMegabytes===undefined?{}:{availableMegabytes}});
 expect(remoteRoomMegabytesV1(row("a",2531,7315),30)).toBe(2531);
 expect(remoteRoomMegabytesV1(row("a",9000,2000),30)).toBe(976);
 expect(remoteRoomMegabytesV1(row("a",4000,undefined),30)).toBe(0);
 expect(remoteRoomMegabytesV1(row("a",4000,9000,false),30)).toBe(0);
 expect(remoteRoomMegabytesV1(row("a",4000,9000,true,31),30)).toBeUndefined();
 expect(remoteRoomMegabytesV1(row("a",undefined,9000),30)).toBeUndefined();
 const table={expireSeconds:30,machines:[row("a",2531,7315),row("b",3721,9173),row("c",4000,undefined),row("d",1000,5000)]},ready=["a","b","c","d","e"].map(origin=>({origin}));
 const ranked=await rankRemoteWorkersByLoadV1(ready,async()=>table);
 expect(selectRemoteWorkersV1({kind:"any",capability:"test",headroomMegabytes:3072},ranked)).toEqual(["b","e"]);
 const faults:string[]=[],ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>["a","c","d"]},load:async()=>table,openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test"}),ship:async()=>{throw Error("no worker may be asked");}};
 const outcome=await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"test-file",arguments:{paths:["a.ts"]},target:{kind:"any",capability:"test",headroomMegabytes:3072},budget:{seconds:30,memoryMegabytes:3072},language:"en",onDeclined:worker=>faults.push(worker),ports:ports as never});
 expect(faults).toEqual([]);expect(outcome.kind).toBe("fault");
 if(outcome.kind==="fault"){expect(outcome.fault.code).toBe("unavailable");expect(outcome.fault.en).toContain("3072 MB");expect(outcome.fault.en).toContain("a 2531, d 1000, c 0");}
});

test("a named worker is resolved against the fleet store roster too, so a scheduler that listed only a few workers does not make the name unknown",async()=>{
 const {runRemoteOperationV1}=await import("../🔌️client/🟦️.ts"),scheduler={own:"requester",workers:[{origin:"g1-m13",properties:[],concurrency:10,running:0,draining:false}]};
 const run=(name:string)=>runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name},language:"en",budget:{seconds:15,memoryMegabytes:256},ports:{replica:{origin:"requester",cut:async()=>({}),roster:async()=>["g1-m07","g1-m13"]},fleetWorkers:async()=>scheduler} as never});
 const known=await run("g1-m07"),unknown=await run("g1-m99");
 expect(known.kind==="fault"&&known.fault.code).toBe("worker-registration-missing");
 expect(unknown.kind==="fault"&&unknown.fault.code).toBe("worker-unknown");
 if(unknown.kind==="fault")expect(unknown.fault.en).toContain("g1-m07");
});

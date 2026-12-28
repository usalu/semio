/** 🔎️ Contract: when every worker asked by `repo fleet run --on any` turned the operation away for a momentary reason only (memory, headroom, slots, load), the operation waits in the scheduler queue for any compatible worker (unpinned, `semio-offload=queue`) within the declared budget and says what it waits for in English and German; a permanent reason, an unreadable refusal or a failure of the fleet ends the run at once; workers the scheduler's load table marks absent are no candidates and never prevent asking any worker. It equals an independent Python oracle.
 * @see ./waiting.py, ../🔌️client/🟦️.ts */
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{rankRemoteWorkersByLoadV1,remoteDeclineOfV1}from"../🔌️client/🟦️.ts";
import{runFleetRunCliV1}from"../⌨️command/🟦️.ts";
import fixture from"./waiting.json"with{type:"json"};

const oracle=():Readonly<{present:string[][];queued:boolean[];accepted:boolean[];reasons:Readonly<Record<"en"|"de",Readonly<{others:string;fault:string;bare:string}>>>}>=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./waiting.py",import.meta.url)),fileURLToPath(new URL("./waiting.json",import.meta.url)),fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 return JSON.parse(done.stdout);
};

type Decline="queue"|Readonly<{text:string;refusal?:Parameters<typeof remoteDeclineOfV1>[0]}>;
const scenarios=fixture.scenarios as unknown as readonly Readonly<{name:string;queued:boolean;declines:readonly Decline[];en:readonly string[]|null;de:readonly string[]|null}>[];
const answer=(row:Decline)=>row==="queue"?{kind:"declined",reason:"queue-timeout",detail:"queue"}:{kind:"declined",reason:"no-idle-machine",detail:row.text,...row.refusal===undefined?{}:{refusal:row.refusal}};

test("the fixture agrees with the independent oracle, and a decline is read from the stated reason alone",()=>{
 const expected=oracle().queued;
 for(const [at,row] of scenarios.entries())expect(row.queued,row.name).toBe(expected[at]!);
 const stated=scenarios[0]!.declines[0] as Exclude<Decline,"queue">;
 expect(remoteDeclineOfV1(stated.refusal,"asked","any text")).toMatchObject({worker:"g1-m10",stage:"refused",predicate:"memory",kind:"momentary",measured:100,needed:512});
 expect(remoteDeclineOfV1(undefined,"asked",stated.text)).toMatchObject({worker:"asked",stage:"unstated",kind:"momentary"});
});

test("the run waits in the scheduler queue only when the oracle says so, and names what it waits for",async()=>{
 const expected=oracle().queued;
 for(const [at,row] of scenarios.entries()){
  for(const language of["en","de"] as const){
   const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"waiting-")),progress:string[]=[],shipped:string[]=[];
   let asked=0;
   try{
    const workers=row.declines.map((decline,index)=>(decline==="queue"?undefined:decline.refusal?.worker)??"g1-w"+index);
    const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>workers.map(origin=>({origin})),openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{shipped.push(JSON.stringify(input));return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>{const pin=/"semio-pin","value":"([^"]+)"/u.exec(shipped.at(-1)!)?.[1],decline=pin===undefined?undefined:row.declines[workers.indexOf(pin)];asked++;return answer(decline??"queue");}}};
    expect(await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},()=>{},ports as never),row.name).toBe(2);
    expect(asked===row.declines.length+1,row.name).toBe(expected[at]!);
    const lines=progress.filter(line=>line.includes(language==="en"?"waiting in the scheduler queue":"wartet in der Warteschlange"));
    if(expected[at]!){const last=shipped.at(-1)!;expect(last,row.name).toContain('"semio-offload","value":"queue"');expect(last,row.name).not.toContain("semio-pin");}
    expect(lines.length,row.name).toBe(expected[at]!?1:0);
    const wanted=row[language];
    if(wanted!==null)expect(progress.filter(line=>!line.startsWith("Fleet")&&line!==""),row.name).toEqual([...wanted]);
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }
});

test("a run that waits names the workers that are no candidates, and one that waited in vain says why instead of naming the queue",async()=>{
 const wanted=oracle().reasons,row=fixture.reasons;
 for(const language of["en","de"] as const)for(const known of[true,false]){
  expect(wanted[language]).toEqual(row[language]);
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"waiting-")),progress:string[]=[],written:string[]=[],capabilities:(string|undefined)[]=[];
  let shipped="";
  try{
   const refused=async(_platform:unknown,_signal:unknown,_origin:unknown,capability?:string)=>{capabilities.push(capability);return row.refused;};
   const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined,...known?{refused}:{}},candidates:async()=>[{origin:"g1-m11"}],openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{shipped=JSON.stringify(input);return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>answer(shipped.includes("semio-pin")?row.decline as unknown as Decline:"queue")}};
   expect(await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},(text:string)=>{written.push(text);},ports as never)).toBe(2);
   expect(progress.filter(line=>line===row[language].others).length).toBe(known?1:0);
   const last=JSON.parse(written.at(-1)!);
   expect(last.fault.code).toBe("unavailable");
   expect(last.fault[language]).toBe(known?row[language].fault:row[language].bare);
   expect(new Set(capabilities).size).toBe(known?1:0);
   if(known)expect(capabilities[0]).toBeString();
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a worker the scheduler's load table marks absent is no candidate, as the independent oracle says",async()=>{
 const expected=oracle().present;
 for(const [at,row] of fixture.load.entries()){
  const states=row.states as unknown as Readonly<Record<string,string>>,table={expireSeconds:30,machines:Object.entries(states).map(([origin,state])=>({origin,headroom:true,ageSeconds:row.ageSeconds,worker:{state},freeMegabytes:4000,availableMegabytes:9000}))};
  expect((await rankRemoteWorkersByLoadV1(row.candidates.map(origin=>({origin})),async()=>table)).map(each=>each.origin).sort(),row.name).toEqual(expected[at]!);
 }
 expect(schema.policy.waiting.excluded).not.toContain("absent");
});

test("an operation on a named worker waits in that worker's queue for the declared budget; the first ask of any worker does not",async()=>{
 for(const row of fixture.named){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"named-wait-")),waits:(number|null)[]=[];
  try{
   const ports={registry:join(root,"registry"),scratch:root,progress:()=>{},ports:{fleetWorkers:async()=>({workers:[{origin:"g1-m10",properties:[{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}]}]}),replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>[{origin:"g1-m10"}],openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async()=>({digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}}),execute:async(input:Readonly<{queueMilliseconds?:number}>)=>{waits.push(input.queueMilliseconds??null);return{kind:"declined",reason:"infrastructure",detail:"stop"};}}};
   await runFleetRunCliV1(root,["run","leases","status","--on="+row.on,"--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},()=>{},ports as never);
   expect(waits,row.on).toEqual(row.queueMilliseconds);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("when every candidate is absent the run asks any worker and names the absent ones",async()=>{
 for(const language of["en","de"] as const){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"waiting-")),progress:string[]=[],shipped:string[]=[];
  try{
   const table={expireSeconds:30,machines:["g1-m03","g1-m13"].map(origin=>({origin,headroom:false,ageSeconds:1,worker:{state:"absent"}}))};
   const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>[{origin:"g1-m03"},{origin:"g1-m13"}],load:async()=>table,openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{shipped.push(JSON.stringify(input));return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>({kind:"declined",reason:"queue-timeout",detail:"queue"})}};
   expect(await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},()=>{},ports as never)).toBe(2);
   expect(shipped.length).toBe(1);
   expect(shipped[0]).not.toContain("semio-pin");
   expect(progress.filter(line=>line.includes("g1-m13")&&line.includes("absent")).length).toBeGreaterThan(0);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("queue timeout distinguishes an observed execution stage",async()=>{
 const cases=JSON.parse(require("node:fs").readFileSync(new URL("./waiting-stages.json",import.meta.url),"utf8")).cases as {stages:string[];accepted:boolean}[];
 for(const [index,row] of cases.entries())for(const language of ["en","de"] as const){
  expect(row.accepted).toBe(oracle().accepted[index]);
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"waiting-stage-")),written:string[]=[];
  try{
   const ports={registry:join(root,"registry"),scratch:root,progress:()=>{},ports:{fleetWorkers:async()=>({workers:[{origin:"g1-m10",properties:[{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}]}]}),replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>[{origin:"g1-m10"}],openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async()=>({digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}}),readChunk:async()=>undefined,execute:async(input:{onStage:(stage:string)=>void})=>{for(const stage of row.stages)input.onStage(stage);return {kind:"declined",reason:"queue-timeout",detail:"queue"};}}};
   expect(await runFleetRunCliV1(root,["run","leases","status","--on=g1-m10","--seconds=1"],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},(text:string)=>written.push(text),ports as never)).toBe(2);
   const result=JSON.parse(written.at(-1)!);expect(result.fault[language]).toContain(row.accepted?schema.messages[language]["why.accepted-queue"]:schema.messages[language]["why.queue"].replace("{seconds}","1"));
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

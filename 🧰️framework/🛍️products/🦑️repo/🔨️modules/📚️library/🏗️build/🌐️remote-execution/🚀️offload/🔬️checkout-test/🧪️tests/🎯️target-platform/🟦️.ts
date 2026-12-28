import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {dirname,join} from "node:path";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {fileURLToPath} from "node:url";
import {OFFLOAD_POLICY_V1} from "../../../📐️policy/🟦️.ts";
import {checkoutExecutionHostV1,checkoutExecutionPlatformIsV1,checkoutReadyPlatformV1} from "../../📐️policy/🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {runRemoteOperationV1} from "../../../🛰️remote-operation/🔌️client/🟦️.ts";
import {remoteRunArgumentsV1,runFleetRunCliV1} from "../../../🛰️remote-operation/⌨️command/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import placementFaults from "./placement-faults.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};

const require=createRequire(import.meta.url),Ajv=require("ajv");
const cwd=dirname(fileURLToPath(import.meta.url));

test("the target platform maps the neutral fixture and draft-07 enum",()=>{
 const valid=new Ajv().compile(schema.definitions.ExecutionPlatform);
 for(const row of rows){
  const platform=row.platform;
  expect(checkoutExecutionPlatformIsV1(platform)).toBe(valid(platform));
  if(checkoutExecutionPlatformIsV1(platform)&&"os" in row&&typeof row.os==="string"&&typeof row.arch==="string")
   expect(checkoutExecutionHostV1(platform)).toEqual([{name:"Arch",value:row.arch},{name:"OSFamily",value:row.os}]);
 }
 expect(checkoutReadyPlatformV1("win32-x64","windows")).toBe(true);
 expect(checkoutReadyPlatformV1("win32-x64","win32-arm64")).toBe(false);
 expect(checkoutReadyPlatformV1("win32-x64","linux")).toBe(false);
 expect(remoteRunArgumentsV1(["run","--on","windows-fixture","--platform=win32-x64","doctor"]).platform).toBe("win32-x64");
 expect(()=>remoteRunArgumentsV1(["run","--on","windows-fixture","--platform=windows-amd64","doctor"])).toThrow();
});

test("a named Windows action uses Windows properties and never a requester platform or peer",async()=>{
 const observations:{platform?:string;origin?:string;signal?:AbortSignal;properties?:Record<string,string>}[]=[];
 const target=rows.find(row=>"pinned" in row)!;
 const pinned=target.pinned,refusedWorker=target.refused;
 if(typeof pinned!=="string"||typeof refusedWorker!=="string")throw Error("Named target fixture required");
 const controller=new AbortController();
 const ports={
  replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},
   async peers(platform?:string,signal?:AbortSignal,origin?:string){observations.push({platform,signal,origin});return platform===target.platform&&origin===pinned?[pinned]:[];},
   async namedSetup({origin,platform}:{origin:string;platform?:string},signal?:AbortSignal){observations.push({platform,origin,signal});return{ready:platform===target.platform&&origin===pinned,detail:""};}},
  async openSession(){return {endpoint:"http://fixture",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};},
  async ship({platform}:Parameters<NonNullable<NonNullable<Parameters<typeof offloadCheckoutTestV1>[0]["ports"]>["ship"]>>[0]){
   observations.at(-1)!.properties=Object.fromEntries(platform.map(row=>[row.name,row.value]));
   return {declined:"infrastructure" as const,detail:"fixture"};
  },
 };
 const basis={root:cwd,memoRoot:cwd,environment:{},language:"en" as const,signal:controller.signal,ports};
 await offloadCheckoutTestV1({...basis,file:"fixture.test.ts",budgetSeconds:1,target:{platform:"win32-x64",worker:pinned}});
 await runRemoteOperationV1({...basis,id:"doctor",arguments:{},target:{kind:"worker",name:pinned},platform:"win32-x64",budget:{seconds:1,memoryMegabytes:1}});
 expect(observations).toHaveLength(2);
 for(const observation of observations){
  expect(observation.platform).toBe(target.platform);
  expect(observation.origin).toBe(pinned);
  expect(observation.signal).toBe(controller.signal);
  expect(observation.properties).toMatchObject({Arch:"amd64",OSFamily:"windows","semio-pin":pinned});
 }
 const refused=await offloadCheckoutTestV1({...basis,file:"fixture.test.ts",budgetSeconds:1,target:{platform:"win32-x64",worker:refusedWorker}});
 expect(refused).toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect(observations.at(-1)?.origin).toBe(refusedWorker);
 expect(observations.at(-1)?.properties).toBeUndefined();
});


test("named dashboard argv uses the observed worker platform, and refuses missing observations",async()=>{
 for(const row of rows.filter(row=>"os" in row&&"arch" in row)){
  const parsed=remoteRunArgumentsV1(["run","--on=selected","test-file","--","fixture.test.ts"]);
  const observations:{platform?:string;origin?:string;properties?:Record<string,string>}[]=[];
  const properties=[{name:"OSFamily",value:row.os!},{name:"Arch",value:row.arch!}];
  const ports={
   async fleetWorkers(){return {own:"requester",workers:[{origin:"decoy",properties:[{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}],concurrency:1,running:0,draining:false},{origin:"selected",properties,concurrency:1,running:0,draining:false}]};},
   replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},async peers(platform?:string,_signal?:AbortSignal,origin?:string){observations.push({platform,origin});return origin==="selected"&&platform===row.platform?[origin]:[];},async namedSetup({origin,platform}:{origin:string;platform?:string}){observations.push({platform,origin});return{ready:origin==="selected"&&platform===row.platform,detail:""};}},
   async openSession(){return {endpoint:"http://fixture",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};},
   async ship({platform}:Parameters<NonNullable<NonNullable<Parameters<typeof offloadCheckoutTestV1>[0]["ports"]>["ship"]>>[0]){observations.at(-1)!.properties=Object.fromEntries(platform.map(item=>[item.name,item.value]));return {declined:"infrastructure" as const,detail:"fixture"};},
  };
  const basis={root:cwd,memoRoot:cwd,environment:{},language:"en" as const,budget:{seconds:1,memoryMegabytes:1},...parsed,ports};
  await runRemoteOperationV1(basis);
  expect(observations[0]).toMatchObject({platform:row.platform,origin:"selected",properties:{OSFamily:row.os,Arch:row.arch,"semio-pin":"selected"}});
  observations.length=0;
  const offline=await runRemoteOperationV1({...basis,ports:{...ports,fleetWorkers:async()=>undefined}});
  expect(offline).toMatchObject({kind:"fault",fault:{code:"worker-observation-missing"}});expect(observations).toHaveLength(0);
  await runRemoteOperationV1({...basis,platform:row.platform as "win32-x64",ports:{...ports,fleetWorkers:async()=>{throw Error("explicit platform must take precedence");}}});
  expect(observations[0]?.platform).toBe(row.platform);
  for(const language of ["en","de"]){
   observations.length=0;const directory=mkdtempSync(join(tmpdir(),"semio-target-fixture-"));
   try{
    const output:string[]=[];
    const status=await runFleetRunCliV1(cwd,["run","--on=selected","test-file","--","fixture.test.ts"],{SEMIO_LANGUAGE:language},line=>output.push(line),{ports,registry:directory,scratch:directory,progress:()=>{}});
    expect(status).toBe(2);expect(output.length).toBeGreaterThan(0);
    expect(observations[0]).toMatchObject({platform:row.platform,origin:"selected",properties:{OSFamily:row.os,Arch:row.arch,"semio-pin":"selected"}});
   }finally{rmSync(directory,{recursive:true,force:true});}
  }
 }
});


test("named placement refuses ambiguous and malformed scheduler properties",async()=>{
 const fixture=rows.find(row=>"invalidObservations" in row)!;
 const parsed=remoteRunArgumentsV1(["run","--on=selected","test-file","--","fixture.test.ts"]);
 const worker=(properties:readonly {name:string;value:string}[])=>({origin:"selected",properties,concurrency:1,running:0,draining:false});
 const bad=[...fixture.invalidObservations!.map(properties=>[worker(properties)]),[worker([{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}]),worker([{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}])]];
 for(const workers of bad){
  let offered=false;
  const ports={fleetWorkers:async()=>({own:"requester",workers}),replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},async peers(){offered=true;return ["selected"];}}};
  const result=await runRemoteOperationV1({root:cwd,memoRoot:cwd,environment:{},language:"de",budget:{seconds:1,memoryMegabytes:1},...parsed,ports});
  expect(result).toMatchObject({kind:"fault",fault:{code:workers.length===1?"worker-platform-invalid":"worker-registration-ambiguous"}});expect(offered).toBe(false);
 }
});


test("cancelling the scheduler observation returns cancellation before a worker is offered",async()=>{
 const parsed=remoteRunArgumentsV1(["run","--on=selected","test-file","--","fixture.test.ts"]),controller=new AbortController();let offered=false;
 const ports={fleetWorkers:async(_environment:unknown,_root:unknown,options?:{signal?:AbortSignal})=>{await new Promise<void>(resolve=>options?.signal?.addEventListener("abort",()=>resolve(),{once:true}));return undefined;},replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},async peers(){offered=true;return ["selected"];}}};
 const pending=runRemoteOperationV1({root:cwd,memoRoot:cwd,environment:{},language:"en",budget:{seconds:1,memoryMegabytes:1},...parsed,ports,signal:controller.signal});
 setTimeout(()=>controller.abort(),10);
 expect(await pending).toMatchObject({kind:"fault",fault:{code:"cancelled"}});expect(offered).toBe(false);
});


test("a nonresponsive scheduler observation is bounded",async()=>{
 const parsed=remoteRunArgumentsV1(["run","--on=selected","test-file","--","fixture.test.ts"]);let offered=false;
 const ports={fleetWorkers:async()=>await new Promise<undefined>(()=>{}),replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},async peers(){offered=true;return ["selected"];}}};
 const start=performance.now(),result=await runRemoteOperationV1({root:cwd,memoRoot:cwd,environment:{},language:"en",budget:{seconds:1,memoryMegabytes:1},...parsed,ports});
 expect(result).toMatchObject({kind:"fault",fault:{code:"worker-observation-timeout"}});expect(offered).toBe(false);expect(performance.now()-start).toBeLessThan(OFFLOAD_POLICY_V1.limits.fleetStatusMaximumMilliseconds+2000);
},OFFLOAD_POLICY_V1.limits.fleetStatusMaximumMilliseconds+5000);


test("SQLite independently classifies the neutral named placement fixtures",()=>{
 const db=new Database(":memory:");
 try{
  const classify=db.query(`SELECT CASE WHEN NOT json_extract(?1,'$.registered') THEN 'worker-registration-missing'
   WHEN NOT json_extract(?1,'$.ready') THEN 'worker-checkout-unavailable'
   WHEN json_extract(?1,'$.claimed') THEN 'worker-claimed' END`);
  for(const row of placementFaults)expect(classify.values(JSON.stringify(row))).toEqual([[row.code]]);
 }finally{db.close();}
});

test("named placement reports the first unsatisfied prerequisite in both languages",async()=>{
 const parsed=remoteRunArgumentsV1(["run","--on=selected","test-file","--","fixture.test.ts"]);
 const worker={origin:"selected",properties:[{name:"Arch",value:"amd64"},{name:"OSFamily",value:"linux"}],concurrency:1,running:0,draining:false};
 for(const row of placementFaults){
  const ports={fleetWorkers:async()=>({own:"requester",workers:row.registered?[worker]:[]}),candidates:async()=>row.ready?[{origin:"selected"}]:[],replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);}}};
  const result=await runRemoteOperationV1({root:cwd,memoRoot:cwd,environment:{},language:"en",budget:{seconds:1,memoryMegabytes:1},...parsed,ports,claim:new Set(row.claimed?["selected"]:[])});
  expect(result.kind).toBe("fault");
  if(result.kind==="fault"){
   expect(result.fault.code).toBe(row.code);
   expect(result.fault.en).toContain("selected");expect(result.fault.de).toContain("selected");expect(result.fault.de).not.toBe(result.fault.en);
  }
 }
});

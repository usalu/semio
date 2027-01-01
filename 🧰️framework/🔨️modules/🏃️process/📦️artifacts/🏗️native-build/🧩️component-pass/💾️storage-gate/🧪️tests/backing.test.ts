import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/backing-shortfall.json" with {type:"json"};
import {laneStorageShortfallDeviceV1,runtimeLaneShortfallDeviceV1,retryNativeBuildLaneStorageV1,NativeBuildReserveShortfallV1} from "../🟦️.ts";
import provisional from "./🧫️fixtures/provisional-backing.json" with {type:"json"};

test("backing shortfall is exclusive and has an independent SQLite oracle",()=>{
 const validate=new Ajv().compile(schema.definitions.BackingShortfall);using db=new Database(":memory:");
 for(const row of fixture){const {expected,...facts}=row;expect(validate(facts)).toBe(true);const home=facts.mounts.find(m=>m.device===facts.homeDevice)?.available??Number.MAX_SAFE_INTEGER,other=Math.min(Number.MAX_SAFE_INTEGER,...facts.mounts.filter(m=>m.device!==facts.homeDevice).map(m=>m.available));const oracle=db.query("select case when ?1>=?2 and ?3<?2 and ?4>=?2 then ?5 else null end as device").get(facts.hostBytes,facts.neededBytes,home,other,facts.homeDevice) as {device:string|null};expect(laneStorageShortfallDeviceV1({...facts,laneDevice:facts.homeDevice,hostDevice:"host",started:0,serial:true})??null).toBe(oracle.device);expect(oracle.device).toBe(expected);}
});

test("provisional wait preserves settlement, verification and cancellation",async()=>{
 const failure=new NativeBuildReserveShortfallV1(3,4,undefined,provisional),reason=Error("cancelled");
 for(const outcome of ["relieved","expired","cancelled"]){const events:string[]=[],abort=new AbortController();let runs=0;const actual=await retryNativeBuildLaneStorageV1(async()=>{events.push("begin");try{if(++runs===1)throw failure;return "same-cut";}finally{events.push("settled");}},{signal:abort.signal,laneDevice:()=>"3",verifyProvisional:async()=>{events.push("verify");return true;},recover:async()=>{events.push("recover");return false;},waitProvisional:async()=>{events.push("wait");if(outcome==="cancelled")abort.abort(reason);return outcome==="relieved";}}).catch(error=>error);expect(actual).toBe(outcome==="relieved"?"same-cut":outcome==="cancelled"?reason:failure);expect(events.slice(0,5)).toEqual(["begin","settled","verify","recover","wait"]);expect(runs).toBe(outcome==="relieved"?2:1);}
});

test("backing recovery starts only after the failed attempt settles",async()=>{
 const {createScriptProcessEnvelope,createIssuedResourceControlV1,withScriptProcessEnvelope}=await import("../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),{retryComponentBuildStorageV1,NativeBuildStorageShortfallV1}=await import("../🟦️.ts"),events:string[]=[];let calls=0;
 const envelope=createScriptProcessEnvelope({version:1,owner:"fixture:backing-retry",maximumElapsedMilliseconds:0},{fixture:"backing"},Date.now());
 const value=await withScriptProcessEnvelope(envelope,invocation=>retryComponentBuildStorageV1(async()=>{calls++;events.push("begin");try{if(calls===1)throw new NativeBuildStorageShortfallV1(60,"short");return "same-cut";}finally{events.push("settled");}},{control:createIssuedResourceControlV1(invocation,"fixture:backing",0),recoverBacking:async minimum=>{events.push("sample");expect(minimum).toBe(60);return true;}}));
 expect(value).toBe("same-cut");expect(events).toEqual(["begin","settled","sample","begin","settled"]);
});

test("provisional policy declares a bounded wait",()=>{const policy=schema.definitions.Policy.const;expect(policy.provisionalWaitMilliseconds).toBe(60000);expect(policy.pollMilliseconds).toBeGreaterThan(0);expect(policy.pollMilliseconds).toBeLessThanOrEqual(policy.provisionalWaitMilliseconds);});

test("runtime backing attribution requires unique mount and no effects",async()=>{const rows=await Bun.file(new URL("./runtime-backing.json",import.meta.url)).json();const validate=new Ajv().compile(schema.definitions.RuntimeBackingShortfall);using db=new Database(":memory:");for(const row of rows){const {expected,...facts}=row;expect(validate(facts)).toBe(true);const home=facts.mounts.find((m:{device:string})=>m.device===facts.homeDevice).available,other=Math.min(1e9,...facts.mounts.filter((m:{device:string})=>m.device!==facts.homeDevice).map((m:{available:number})=>m.available));const oracle=db.query("select case when not ?1 and not ?2 and ?3 >= ?4 and ?5 < ?4 and ?6 >= ?4 then ?7 else null end as device").get(Number(facts.stageActive),Number(facts.effectsStarted),facts.hostBytes,facts.neededBytes,home,other,facts.homeDevice) as {device:string|null};expect(runtimeLaneShortfallDeviceV1({...facts,laneDevice:facts.homeDevice,hostDevice:"host"})??null).toBe(oracle.device);expect(oracle.device).toBe(expected);}});

test("runtime backing retry verifies ownership before and after settled recovery",async()=>{
 for(const changed of [false,true]){const events:string[]=[],failure=new NativeBuildReserveShortfallV1(3,4,undefined,provisional);let attempts=0,checks=0;const result=await retryNativeBuildLaneStorageV1(async()=>{events.push("begin");try{if(++attempts===1)throw failure;return "same-cut";}finally{events.push("settled");}},{signal:new AbortController().signal,laneDevice:()=>"3",verifyProvisional:async()=>{events.push("verify");return ++checks===1||!changed;},recover:async minimum=>{events.push("recover");expect(minimum).toBe(4);return true;}}).catch(error=>error);expect(result).toBe(changed?failure:"same-cut");expect(events.slice(0,5)).toEqual(["begin","settled","verify","recover","verify"]);expect(attempts).toBe(changed?1:2);}
});

test("unproven and foreign-device reserve refusals never recover",async()=>{
 const failures=[new NativeBuildReserveShortfallV1(3,4),new NativeBuildReserveShortfallV1(3,4,"foreign"),new NativeBuildReserveShortfallV1(3,5,undefined,provisional)];
 for(const failure of failures){let called=false;const result=await retryNativeBuildLaneStorageV1(async()=>{throw failure;},{signal:new AbortController().signal,laneDevice:()=>"3",verifyProvisional:async()=>true,recover:async()=>{called=true;return true;}}).catch(error=>error);expect(result).toBe(failure);expect(called).toBe(false);}
});

test("preflight backing recovery and runtime custody remain distinct",async()=>{
 const {createScriptProcessEnvelope,createIssuedResourceControlV1,withScriptProcessEnvelope}=await import("../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),{retryComponentBuildStorageV1,NativeBuildStorageShortfallV1}=await import("../🟦️.ts"),failure=new NativeBuildStorageShortfallV1(75,"short");let attempts=0,recovered=false;
 const result=await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:preflight",maximumElapsedMilliseconds:0},{fixture:"backing"},Date.now()),invocation=>retryComponentBuildStorageV1(async()=>{if(++attempts===1)throw failure;return "same-cut";},{control:createIssuedResourceControlV1(invocation,"fixture:preflight",0),recoverBacking:async()=>{recovered=true;return true;}}));expect(result).toBe("same-cut");expect(recovered).toBe(true);
 const runtime=new NativeBuildReserveShortfallV1(3,4,undefined,provisional);let growth=false;const refused=await retryNativeBuildLaneStorageV1(async()=>{throw runtime;},{signal:new AbortController().signal,laneDevice:()=>"3",recover:async()=>{growth=true;return true;}}).catch(error=>error);expect(refused).toBe(runtime);expect(growth).toBe(false);
});

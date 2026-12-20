import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{withMcpBuildCapacityV1,withMcpStagingPrerequisiteV1,type McpBuildGateV1}from"../🟦️.ts";
import vectors from"./staging-prerequisite.json" with{type:"json"};

test("the independently admitted prerequisite completes before staging begins",async()=>{
 using db=new Database(":memory:");
 const kept=db.query("SELECT key,value FROM json_each(?1) WHERE key NOT IN ('SEMIO_HOST_CAPACITY_GRANT','SEMIO_HOST_CAPACITY_PLAN','SEMIO_HOST_CAPACITY_PHASE_MARKS','SEMIO_HOST_CAPACITY_HANDOVER') ORDER BY key");
 for(const row of vectors){const events:string[]=[];let child:NodeJS.ProcessEnv={};const signal=new AbortController().signal,gate:McpBuildGateV1=async(_options,body)=>{events.push("grant");return body({id:"stage",jobs:1,cpu:1,reservedMegabytes:1421,plan:{} as never,inherited:false,adopted:false,bypassed:false,environment:{SEMIO_HOST_CAPACITY_GRANT:"stage"}});};const environment:NodeJS.ProcessEnv={...row.environment};const value=await withMcpStagingPrerequisiteV1(environment,signal,async childEnvironment=>{events.push("ensure");child=childEnvironment;},()=>withMcpBuildCapacityV1("stage",signal,()=>{},async admitted=>{events.push("stage");expect(admitted.SEMIO_HOST_CAPACITY_GRANT).toBe("stage");expect(environment).toEqual(row.environment);return 7;},{gate,environment}));expect(value,row.name).toBe(7);expect(events,row.name).toEqual(["ensure","grant","stage"]);expect(child,row.name).toEqual(row.expect);expect(Object.fromEntries((kept.all(JSON.stringify(row.environment)) as {key:string;value:string}[]).map(item=>[item.key,item.value])),row.name).toEqual(row.expect);}
});

test("a blocked prerequisite holds no staging grant and cancellation prevents staging",async()=>{
 const controller=new AbortController(),events:string[]=[],reason=Error("cancelled");let entered!:()=>void;const ready=new Promise<void>(resolve=>{entered=resolve;});
 const operation=withMcpStagingPrerequisiteV1({SEMIO_HOST_CAPACITY_GRANT:"parent"},controller.signal,async(_environment,signal)=>{events.push("ensure");entered();await new Promise<void>((_resolve,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}));},async()=>{events.push("stage");});
 await ready;expect(events).toEqual(["ensure"]);controller.abort(reason);await expect(operation).rejects.toBe(reason);expect(events).toEqual(["ensure"]);
});

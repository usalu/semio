import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./faults.json" with {type:"json"};
import {createFleetClientV1,fleetFaultReasonV1,readFleetSettingsV1} from "../../🟦️.ts";
import {obtainFleetUnitV1,type FleetUnitV1} from "../../../🟦️.ts";
import {obtainFleetUnitV1 as obtainCoreFleetUnitV1} from "../../../⚙️core.ts";

const rig=(status:number)=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"fleet-busy-"))),settings=readFleetSettingsV1(root,{SEMIO_REMOTE_CACHE_ENDPOINT:"https://fleet.invalid",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:root})!;
 let calls=0;const client=createFleetClientV1(settings,{fetch:(async()=>{calls++;return new Response("Busy\n",{status,headers:{"retry-after":"3"}});}) as unknown as typeof fetch});
 return {client,calls:()=>calls,done:()=>rmSync(root,{recursive:true,force:true})};
};

test("a busy server (503, 429) is a miss and a claim that is unavailable, never a down fault: after twenty refusals the client still uses the cache",async()=>{
 for(const status of [503,429]){
  const test=rig(status);
  try{
   for(let index=0;index<20;index++){
    expect(await test.client.getResult("a".repeat(64))).toBe("miss");
    expect(await test.client.claim("b".repeat(64),"owner",1000)).toEqual({state:"unavailable",fault:"down"});
   }
   expect(test.client.state()).toBe("ok");
   expect(test.client.usable()).toBe(true);
   expect(test.calls()).toBe(40);
  }finally{test.done();}
 }
});

test("a server that is really down (500, 502) still trips the breaker after two faults, as before",async()=>{
 const test=rig(502);
 try{
  await test.client.getResult("a".repeat(64));await test.client.getResult("a".repeat(64));
  expect(test.client.state()).toBe("down");
 }finally{test.done();}
});

test("each overlapping lookup owns its classified fault and a shared breaker has no exact cause",async()=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"fleet-classified-")));
 const settings=readFleetSettingsV1(root,{SEMIO_REMOTE_CACHE_ENDPOINT:"https://fleet.invalid/path",SEMIO_REMOTE_CACHE_TOKEN:"fixture-secret",SEMIO_REMOTE_CACHE_RETRIES:"0",SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS:"1"})!;
 using oracle=new Database(":memory:");
 const classify=oracle.query("select case when ?1='deadline' then 'timeout' when ?1='throw' then 'transport' when ?2 in (401,403) then 'denied' when ?2=405 then 'unsupported' when ?2 in (404,429,503) then null else 'http' end category");
 const validate=new Ajv({strict:true}).compile(schema.definitions.BreakerObservation);
 const responses=vectors.map(()=>Promise.withResolvers<void>()),entered=Promise.withResolvers<void>();
 let calls=0;
 const client=createFleetClientV1(settings,{fetch:async(url,init)=>{
  const at=Number(new URL(String(url)).pathname.split("/").at(-1)),row=vectors[at]!;
  if(++calls===vectors.length)entered.resolve();
  await responses[at]!.promise;
  if(row.reply==="throw")throw Error("fixture-secret including URL and response");
  if(row.reply==="deadline")return new Promise((_done,fail)=>init!.signal!.addEventListener("abort",()=>fail(init!.signal!.reason),{once:true}));
  return new Response("status payload fixture-secret",{status:row.status!});
 }});
 try{
  const started=Date.now(),work=vectors.map((_row,at)=>client.observeFault!(()=>client.getResult(String(at))));
  await entered.promise;
  for(const response of [...responses].reverse())response.resolve();
  const actual=await Promise.all(work);
  for(const [at,row] of vectors.entries()){
   const {value,fault}=actual[at]!;
   expect(value,row.name).toBe(row.result);
   expect(fault?.category??null,row.name).toBe(row.category);
   expect(classify.get(row.reply,row.status),row.name).toEqual({category:row.category});
   if(fault){
    expect(validate(fault),row.name).toBe(true);
    expect(fault.observedAtMs).toBeGreaterThanOrEqual(started);
    expect(fault.observedAtMs).toBeLessThanOrEqual(Date.now());
    expect(fleetFaultReasonV1("fault",fault)).not.toContain("fixture-secret");
   }
  }
  expect(client.state()).toBe("down");
  const other=createFleetClientV1(settings,{fetch:async()=>new Response(null,{status:404})});
  expect(other.state()).toBe("down");
  const later=await other.observeFault!(()=>other.getResult("later"));
  expect(later).toEqual({value:"miss"});
  expect(await client.observeFault!(async()=>client.state())).toEqual({value:other.state()});
  const shared={category:"shared-unknown" as const,observedAtMs:Date.now()};
  expect(validate(shared)).toBe(true);
  expect(fleetFaultReasonV1("breaker: down",shared)).toBe("breaker: down [fleet-fault] "+JSON.stringify(shared));
  expect(readFileSync(join(settings.stateDirectory,"down"),"utf8")).toMatch(/^(\d+\n)+$/u);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("both unit lookup paths report the observed reason without changing fallback",async()=>{
 const {client,done}=rig(405),events:string[]=[];
 const unit={client,key:"a".repeat(64),root:"unused"} as FleetUnitV1;
 try{
  for(const obtain of [obtainFleetUnitV1,obtainCoreFleetUnitV1]){
   const result=await obtain(unit,(kind,_elapsed,_waited,reason)=>{if(kind==="remote-skip"&&reason)events.push(reason);});
   expect(result).toMatchObject({outcome:"compile",reason:"fault",hold:undefined});
  }
  expect(events).toHaveLength(2);
  const validate=new Ajv({strict:true}).compile(schema.definitions.BreakerObservation);
  for(const event of events){
   expect(event.startsWith("fault [fleet-fault] ")).toBe(true);
   const observed=JSON.parse(event.slice("fault [fleet-fault] ".length));
   expect(validate(observed)).toBe(true);
   expect(observed.category).toBe("unsupported");
  }
 }finally{done();}
});

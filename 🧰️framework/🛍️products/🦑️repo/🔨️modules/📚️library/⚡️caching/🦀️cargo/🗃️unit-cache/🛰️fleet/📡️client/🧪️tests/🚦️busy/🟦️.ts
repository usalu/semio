import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFleetClientV1,readFleetSettingsV1} from "../../🟦️.ts";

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

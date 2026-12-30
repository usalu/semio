/** 🧤️ Law: a test class held back at the hub ends the search at once: one request, no pause, no second machine, and the reason of the mark reaches the caller, who runs the file itself. A plain "no machine is idle" keeps searching as before.
 * @see ../../🔌️client/🟦️.ts, ../../../../🗓️scheduler/🚰️drain/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";

const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const said="test-file is held back from all workers at the hub until 2026-12-29T12:00Z: tools of test copies; run it on your own machine";

/** 🎬️ Asks two ready machines through a scheduler that answers every request with `refusal`; counts the requests and the pauses on a made-up clock. */
async function ask(refusal:Readonly<Record<string,unknown>>|undefined,worker?:string){
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-held-")));let requests=0,pauses=0,now=1_000_000;
 try{
  mkdirSync(join(root,".cache/f"),{recursive:true});writeFileSync(join(root,".cache/f/machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:join(root,"store")}));
  const outcome=await offloadCheckoutTestV1({root,memoRoot:root,environment:{},file:"lib/a.test.ts",budgetSeconds:10,language:"en",...worker===undefined?{}:{target:{platform:undefined as never,worker}},ports:{now:()=>now,sleep:async(milliseconds:number)=>{pauses++;now+=milliseconds;},replica:{origin:"g1-server",cut:async()=>({"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:""}),digest:()=>"a".repeat(64),peers:async()=>["g1-m16","g1-m21"]} as never,openSession:async()=>session,ship:(async()=>({digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined})) as never,execute:(async()=>{requests++;return {kind:"declined",reason:"no-idle-machine",detail:said,...refusal===undefined?{}:{refusal}};}) as never}});
  return {outcome,requests,pauses};
 }finally{rmSync(root,{recursive:true,force:true});}
}

test("a held class ends the search with one request and the reason of the mark, free and with a named machine",async()=>{
 for(const worker of [undefined,"g1-m16"]){
  const held=await ask({stage:"excluded",predicate:"drained",momentary:false,said},worker);
  expect([worker,held.requests,held.pauses]).toEqual([worker,1,0]);
  expect(held.outcome).toMatchObject({kind:"local",reason:"no-idle-machine",detail:said});
 }
});

test("a machine that is drained or a fleet that is busy is searched on as before",async()=>{
 for(const refusal of [undefined,{stage:"excluded",predicate:"drained",momentary:false,worker:"g1-m16",said:"drained"}]){
  const busy=await ask(refusal);
  expect(busy.requests).toBeGreaterThan(1);expect(busy.pauses).toBeGreaterThan(0);expect(busy.outcome.kind).toBe("local");
 }
});

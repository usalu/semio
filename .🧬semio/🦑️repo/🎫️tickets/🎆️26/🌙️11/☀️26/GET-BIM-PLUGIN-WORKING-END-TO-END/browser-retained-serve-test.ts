import {retainedServeProofV1} from "./browser-retained-serve-proof.ts";
import fixture from "./browser-retained-serve-fixture.json" with {type:"json"};
import schema from "./browser-retained-serve-schema.json" with {type:"json"};
import {Database} from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import assert from "node:assert/strict";
const validate=new Ajv({strict:false}).compile(schema);assert.ok(validate(fixture.expected));assert.equal(validate({...fixture.expected,unknown:true}),false);
using db=new Database(":memory:");const oracle=db.query("select case when ? = 'none' and ? != 'refuse' then 1 else 0 end as accepted");
for(const row of fixture.cases){
 const events:string[]=[],active={cut:false,boot:false,frontend:false},expected=fixture.expected,controller=new AbortController();let materialized=row.lazy==="hit",ready=0,accepted=true;
 const mutation=(value:any)=>{const copy={...value};if(["cut","componentSha256","browserReceiptSha256"].includes(row.mutation))copy[row.mutation]="b".repeat(64);else if(["plugin","package"].includes(row.mutation))copy[row.mutation]="other";return copy;};
 const product=(identity:any)=>({identity,recheck:async()=>{assert.ok(active.cut&&active.boot);events.push("recheck");},stage:async()=>{assert.ok(active.frontend);events.push("stage");}});
 const ports={
  holdCut:async(_digest:string,body:any)=>{active.cut=true;try{return await body({digest:expected.cut,recheck:async()=>{assert.ok(active.cut);events.push("cut");}});}finally{active.cut=false;}},
  holdBoot:async(_cut:any,body:any)=>{if(row.mutation==="missing")throw Error("missing boot");active.boot=true;try{return await body(product(mutation(expected)));}finally{active.boot=false;}},
  holdFrontend:async(_cut:any,body:any)=>{if(row.mutation==="frontend")throw Error("missing frontend");active.frontend=true;try{return await body();}finally{active.frontend=false;}},
  withProduct:async(_cut:any,_id:string,body:any)=>{if(!materialized)return false;const value={...expected,...row.mutation==="lazy"?{componentSha256:"b".repeat(64)}:{}};await body(product(value));return true;},
  admitMaterialization:async(signal:AbortSignal,body:any)=>{signal.throwIfAborted();events.push("admit");if(row.mutation==="abort-lazy"){controller.abort();signal.throwIfAborted();}if(row.lazy==="refuse")throw Error("admission refused");await body();},
  materializeFrontend:async()=>{events.push("materialize");if(row.mutation!=="post-missing")materialized=true;},
  withDemand:async(request:any,body:any)=>body({request}),
  serve:async(_cut:any,channel:any,onReady:any)=>{await channel.request(row.mutation==="unknown"?"other":"bim");await onReady(row.mutation==="endpoint"?{...expected,browserReceiptSha256:"b".repeat(64)}:expected);if(row.mutation==="duplicate")await onReady(expected);events.push("serve");},
  onReady:()=>{assert.ok(active.cut&&active.boot&&active.frontend);ready++;events.push("ready");},
 };
 if(row.mutation==="cancel")controller.abort();
 try{await retainedServeProofV1(expected,new Map([["bim",expected]]),controller.signal,ports);}catch{accepted=false;}
 assert.equal(accepted,row.accepted,row.name);assert.equal(Number(accepted),(oracle.get(row.mutation,row.lazy) as {accepted:number}).accepted,row.name);
 if(row.mutation==="abort-lazy")assert.equal(events.includes("materialize"),false);
 if(accepted){assert.equal(ready,1);assert.ok(events.includes("stage"));assert.equal(events.includes("admit"),row.lazy==="miss");if(row.lazy==="miss")assert.ok(events.indexOf("admit")<events.indexOf("materialize"));}
 assert.deepEqual(active,{cut:false,boot:false,frontend:false});
}
console.log(JSON.stringify({cases:fixture.cases.length,schema:"closed",oracle:"sqlite"}));

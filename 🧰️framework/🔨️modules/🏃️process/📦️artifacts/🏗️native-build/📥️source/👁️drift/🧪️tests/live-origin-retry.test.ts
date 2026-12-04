import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {concurrentEditV1,concurrentEditErrorOfV1,retryOnConcurrentEditV1} from "../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {liveCargoOriginDriftV1,liveCargoOriginMismatchV1} from "../🟦️.ts";
import detailFixture from "./drift-detail.json" with {type:"json"};
import fixture from "./live-origin-retry.json" with {type:"json"};

test("live-origin drift escapes pinned build and the owner captures a new snapshot",async()=>{
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["kind","captures","innerAttempts"],additionalProperties:false,properties:{kind:{enum:["origin","ordinary"]},captures:{type:"array",items:{type:"string"}},innerAttempts:{type:"integer"}}}}}};expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const db=new Database(":memory:"),options={sleep:async()=>{},onRetry:()=>{},modifiedAgeMs:()=>undefined};
 try{for(const row of fixture.cases){let snapshots=0,attempts=0;const captures:string[]=[];await retryOnConcurrentEditV1("build",async()=>{const snapshot=++snapshots===1?"snapshot-a":"snapshot-b";try{return await retryOnConcurrentEditV1("build",async()=>{captures.push(snapshot);if(++attempts===1)throw row.kind==="origin"?liveCargoOriginDriftV1("/source","live source changed"):concurrentEditV1("input","/source","ordinary","build");},options);}catch(error){const change=concurrentEditErrorOfV1(error);if(change)throw concurrentEditV1(change.reason,change.path,change.message,"build");throw error;}},options);const oracle=db.query("select case when ?1 then ?2 else ?3 end as second").get(Number(row.kind==="origin"),"snapshot-b","snapshot-a") as {second:string};expect(captures).toEqual(row.captures);expect(captures[1]).toBe(oracle.second);expect(attempts).toBe(row.innerAttempts);}}finally{db.close();}
});

test("live-origin detail retains both digests under the churn bound",()=>{
 const db=new Database(":memory:"),path="/"+"long/".repeat(40)+"source.rs";
 try{for(const row of detailFixture.cases){const error=liveCargoOriginMismatchV1({path,expected:row.expected,observed:row.observed}),oracle=db.query("select json_object('expected', ?1, 'observed', ?2) as evidence").get(row.expected,row.observed) as {evidence:string};expect(error.path).toBe(path);expect(error.detail).toContain(oracle.evidence);expect(error.detail!.length).toBeLessThanOrEqual(240);expect(error.detail).not.toContain(path);}}finally{db.close();}
});

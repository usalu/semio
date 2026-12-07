import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./readiness-lifetime.json" with {type:"json"};
import {startServeReadinessV1} from "../🪪️identity/🟦️.ts";

test("serve readiness cannot publish after its owner has stopped",async()=>{
 const schema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",additionalProperties:false,required:["outcome","stop","publish"],properties:{outcome:{enum:["ready","dead","timeout"]},stop:{type:"boolean"},publish:{type:"boolean"}}}}}},db=new Database(":memory:");
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 try{for(const row of fixture.cases){let finish!:(value:typeof row.outcome)=>void,published=0;const wait=new Promise<typeof row.outcome>(resolve=>{finish=resolve;}),task=startServeReadinessV1(()=>wait,()=>{published++;});if(row.stop)task.stop();finish(row.outcome);await task.settled;const oracle=Boolean(db.query("select ?1 = \"ready\" and ?2 = 0").values(row.outcome,Number(row.stop))[0]![0]);expect(Boolean(published),row.outcome).toBe(oracle);expect(oracle).toBe(row.publish);task.stop();}}
 finally{db.close();}
});


test("stopping during asynchronous verification cannot publish the lease",async()=>{
 let finish!:()=>void,published=0;const validation=new Promise<void>(resolve=>{finish=resolve;}),task=startServeReadinessV1(async()=>"ready",()=>{published++;},()=>validation);
 await Promise.resolve();task.stop();finish();await task.settled;expect(published).toBe(0);
});

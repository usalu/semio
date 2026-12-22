import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {offloadGateV1} from "../../🚦️admission/🟦️.ts";
import rows from "./broker-final.json";
import schema from "./broker-final.schema.json";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("worker fit preserves the bounded queue when the local broker must wait",async()=>{
 expect(validateJsonSchemaSubset(schema,rows)).toEqual([]);const db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("SELECT CASE WHEN ?1=1 AND ?2=\x27wait\x27 THEN \x27final-beyond-host\x27 ELSE \x27final\x27 END AS reason").get(Number(row.beyond),row.broker) as {reason:string};expect(oracle.reason).toBe(row.reason);const answer=await offloadGateV1({mode:"distribute",door:false,priorityFinal:async()=>row.priority,expensive:()=>true,workerFits:async()=>true,beyondHost:()=>row.beyond,broker:async()=>row.broker as "wait"|"admit"|"unknown",localSlot:async()=>false,worth:()=>"worth",slotQueueMilliseconds:()=>0,host:async()=>"admit"});expect(answer).toEqual({offload:true,queue:true,reason:row.reason});}}finally{db.close();}
});

import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./green-signer.json" with {type:"json"};
import {readyGreenSignerDelayV1,READY_POLICY_V1} from "../🟦️.ts";

test("a failed Green signer is deferred without accepting the stage",()=>{
 const db=new Database(":memory:"),pattern=READY_POLICY_V1.greenSignerRefusal.pattern;
 try{for(const row of rows){const oracle=db.query("SELECT ?1 AND ?2<>0 AND EXISTS (SELECT 1 FROM json_each(?3) WHERE instr(value,?4)>0) AS deferred").get(row.green?1:0,row.exit,JSON.stringify(row.tail),pattern) as {deferred:number};expect(Boolean(oracle.deferred)).toBe(row.defer);expect(readyGreenSignerDelayV1(row.green,row.exit,row.tail)).toBe(row.defer?READY_POLICY_V1.greenSignerRefusal.retryMilliseconds:0);}}finally{db.close();}
});

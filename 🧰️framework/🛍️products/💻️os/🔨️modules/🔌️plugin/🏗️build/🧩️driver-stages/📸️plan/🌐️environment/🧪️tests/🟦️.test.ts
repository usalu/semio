import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};
import {componentSourceEnvironmentV1} from "../🟦️.ts";
test("component pass receives only its verified held snapshot",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);const db=new Database(":memory:"),sql=db.query("SELECT CASE WHEN ?1 = ?2 THEN \x27empty\x27 WHEN ?3 IS NOT NULL AND ?3 = ?4 THEN \x27cut\x27 ELSE \x27refuse\x27 END AS result");
 try{for(const row of cases){const oracle=(sql.get(row.workspace,row.source,row.digest,row.receipt) as {result:string}).result;expect(oracle,row.name).toBe(row.expected);let calls=0;const read=async()=>{calls++;return {SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:row.source,SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN:row.workspace,SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:row.receipt!};};if(row.expected==="refuse")await expect(componentSourceEnvironmentV1(row.workspace,row.source,row.digest??undefined,read)).rejects.toThrow();else{const result=await componentSourceEnvironmentV1(row.workspace,row.source,row.digest??undefined,read);expect(result.SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST??null,row.name).toBe(row.receipt);expect(calls).toBe(row.expected==="cut"?1:0);}}}finally{db.close();}
});

test("refuses a receipt for a different root or origin",async()=>{
 const digest="a".repeat(64),base={SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:"/cut",SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN:"/repo",SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:digest};
 for(const field of ["SEMIO_UNIT_CACHE_SNAPSHOT_ROOT","SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN"] as const)await expect(componentSourceEnvironmentV1("/repo","/cut",digest,async()=>({...base,[field]:"/other"}))).rejects.toThrow("receipt differs");
});

import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./🚸️child.json" with {type:"json"};
import {rootDevPlaygroundPreparedChildV1,rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import {preparedPlaygroundChildArgumentsV1} from "../../📸️cut/🟦️.ts";

test("retained emitter projection requires exact parent and issued demand",()=>{
 const db=new Database(":memory:"),q=db.query("SELECT CASE WHEN ?2=0 THEN 1 WHEN ?1 IN ('cad','stdio-pdf-1-7') AND ?3=1 THEN 1 ELSE 0 END AS allowed");
 try{for(const r of rows){const args=["dev","playground",r.variant,"react","prototype",...r.emitter?["--published-emitter",["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":")]:[],r.digest?"--source-cut="+"b".repeat(64):"--source-cut"],oracle=q.get(r.variant,Number(r.emitter),Number(r.digest)) as {allowed:number};expect(Boolean(oracle.allowed)).toBe(r.allowed);const admitted=rootDevPlaygroundRequestV1(args);expect(Boolean(admitted)).toBe(r.allowed);if(!admitted){expect(rootDevPlaygroundPreparedChildV1(args)).toBeUndefined();continue;}const child=rootDevPlaygroundPreparedChildV1(args);if(r.emitter){expect(child).toEqual(["dev","playground",r.variant,"react","prototype","--source-cut="+"b".repeat(64)]);expect(()=>preparedPlaygroundChildArgumentsV1(args,false)).toThrow();expect(preparedPlaygroundChildArgumentsV1(args,true)).toEqual(child);}else expect(child).toBeUndefined();}}finally{db.close();}
});

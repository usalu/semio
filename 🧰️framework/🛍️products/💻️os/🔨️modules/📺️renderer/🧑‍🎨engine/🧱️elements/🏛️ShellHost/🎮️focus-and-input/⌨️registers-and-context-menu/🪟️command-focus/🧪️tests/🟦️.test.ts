import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {selectCommandWindowV1} from "../🟦️.ts";

test("command focus belongs to the target and a declared window",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){const expected=db.query("select case when ?1 is not null and ?2 is ?3 and exists(select 1 from json_each(?4) where value=?1) then ?1 else null end as result").get(row.focus,row.owner,row.target,JSON.stringify(row.windows)) as {result:string|null};expect(selectCommandWindowV1(row.focus,row.owner,row.target,row.windows)??null,row.name).toBe(expected.result);expect(expected.result,row.name).toBe(row.expected);}}finally{db.close();}
});

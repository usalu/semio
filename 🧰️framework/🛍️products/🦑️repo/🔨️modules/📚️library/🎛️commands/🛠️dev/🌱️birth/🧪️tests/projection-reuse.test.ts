import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./projection-reuse.json" with {type:"json"};
import {currentProjectionV1} from "../../🎮️playground/📇️projection/🟦️.ts";

test("projection reuse requires a current receipt and stable readable output",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases.cases){let calls=0;const projection={entries:["pdf"]};const actual=currentProjectionV1(()=>calls++===0?row.before:row.after,()=>{if(!row.readable)throw Error("unreadable");return projection;},()=>row.current);const oracle=db.query("select ?1=?2 and ?3 and ?4 as accepted").get(row.before,row.after,Number(row.current),Number(row.readable)) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(actual===projection).toBe(row.accepted);}}finally{db.close();}
});

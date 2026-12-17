import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {isAllGeneratedStageV1} from "../🌐️all/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("the standalone generated route selects the same cases as SQLite",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const result=db.query("select ?='generated' and ?='all' as selected").get(row.stage,row.scan) as {selected:number};expect(isAllGeneratedStageV1(row)).toBe(row.selected);expect(Boolean(result.selected)).toBe(row.selected);}}finally{db.close();}
});

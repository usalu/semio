import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {playgroundGeneratedScanV1} from "../🚪️route/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("generated stage ownership agrees with the independent SQLite route",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const result=db.query("select case when ?1='generated' then case ?2 when 'react' then 'react' else 'all' end end as selected").get(row.stage,("scan" in row ? row.scan : null)) as {selected:string|null};expect(playgroundGeneratedScanV1(row)).toBe(row.selected);expect(result.selected).toBe(row.selected);}}finally{db.close();}
});

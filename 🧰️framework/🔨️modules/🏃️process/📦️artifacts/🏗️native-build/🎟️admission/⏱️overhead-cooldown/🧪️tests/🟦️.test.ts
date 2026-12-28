import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json";
import {skipOverheadGrowthV1} from "../🟦️.ts";

test("timed-out growth retries after expiry, grant change or smaller ask",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const expected=db.query("SELECT ?1 >= 100 AND ?1 < 100 + ?2 AND ?3 = 1024 AND ?4 >= 50 AS skip").get(row.now,row.wait,row.allowance,row.extra) as {skip:number};expect(Boolean(expected.skip),row.name).toBe(row.skip);expect(skipOverheadGrowthV1({at:100,allowance:1024,extra:50},row.now,row.allowance,row.extra,row.wait),row.name).toBe(row.skip);}expect(skipOverheadGrowthV1(undefined,100,1024,50,100)).toBe(false);}finally{db.close();}
});

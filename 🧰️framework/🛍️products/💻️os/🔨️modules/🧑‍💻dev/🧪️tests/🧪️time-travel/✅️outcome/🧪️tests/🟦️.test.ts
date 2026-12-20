import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./🔣️.json";
import {timeTravelAcceptanceStatusV1} from "../🟦️.ts";
test("acceptance outcomes agree with SQLite",()=>{using db=new Database(":memory:");for(const r of rows){const o=db.query("select case when ?1>0 and ?2=0 and ?3=0 and ?4=0 and ?5=0 and ?6 is null then 'pass' else 'fail' end result").get(r.verdicts,r.failed,r.uncaught,r.hard,Number(r.cancelled),r.invalidatedBy) as {result:string};expect(timeTravelAcceptanceStatusV1(r)).toBe(r.expected);expect(o.result).toBe(r.expected);}});

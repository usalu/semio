import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};

test("explicit cache status and excluded sibling boundaries agree with SQLite",()=>{
 using db=new Database(":memory:");const oracle=db.query("select json_extract(?1,'$[0]')='cache' and json_extract(?1,'$[1]')='status' and not exists(select 1 from json_each(?1) where value in ('--deep','--help','--tasks') or value='--tool' or value like '--tool=%') as shallow");
 for(const row of fixture)expect(Boolean((oracle.get(JSON.stringify(row.args)) as {shallow:number}).shallow),row.id).toBe(row.shallow);
});

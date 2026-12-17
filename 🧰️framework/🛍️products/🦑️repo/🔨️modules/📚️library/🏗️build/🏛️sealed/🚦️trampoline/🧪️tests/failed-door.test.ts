import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{failedOwnedDoorStartV1}from"../🟦️.ts";
import cases from"./failed-door.json";

test("only an unsignalled owned door exit before ready is quarantined",()=>{using db=new Database(":memory:");for(const row of cases){const model=db.query("select (?1 = 'exited-before-start' and ?2 is not null and ?2 <> 0 and ?3 is null) as quarantined").get(row.stage,row.exit,row.signal) as {quarantined:number};expect(Boolean(model.quarantined)).toBe(row.quarantine);expect(failedOwnedDoorStartV1({...row,error:"",line:""} as never)).toBe(row.quarantine);}});

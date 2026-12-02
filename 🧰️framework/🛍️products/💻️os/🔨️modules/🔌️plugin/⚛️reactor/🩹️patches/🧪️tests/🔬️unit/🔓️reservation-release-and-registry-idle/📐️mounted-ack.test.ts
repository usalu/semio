import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./📐️mounted-ack.json";

test("mounted publication admission agrees with SQLite revision ordering",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){const value=db.query("select ?1 >= ?2 as admitted").get(row.acknowledged,row.revision) as {admitted:number};expect(Boolean(value.admitted)).toBe(row.admitted);}}finally{db.close();}
});

import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️capture.json";
test("upload page extent oracle",()=>{const db=new Database(":memory:");try{const q=db.query("SELECT CASE WHEN ?1=?3 AND ?4 BETWEEN 1 AND 16384 AND ?3+?4<=?2 THEN ?3+?4 ELSE NULL END AS end");for(const [cursor,total,offset,size,end] of fixture.pages){expect((q.get(cursor,total,offset,size) as {end:number|null}).end).toBe(end);}}finally{db.close();}});

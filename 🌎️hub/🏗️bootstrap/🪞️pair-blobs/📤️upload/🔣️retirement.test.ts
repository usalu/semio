import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️retirement.json";

test("capture retirement includes every reserved page and shell",()=>{
 const db=new Database(":memory:");
 try{const query=db.query("SELECT ((?1 + 16383) / 16384) + 1 AS steps");for(const row of fixture.cases){const result=query.get(row.length) as {steps:number};expect(result.steps,row.name).toBe(row.steps);expect(row.received).toBeLessThanOrEqual(row.length);}}finally{db.close();}
});

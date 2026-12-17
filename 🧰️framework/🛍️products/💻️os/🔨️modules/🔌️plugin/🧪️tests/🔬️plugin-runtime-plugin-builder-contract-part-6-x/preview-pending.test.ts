import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import law from "./preview-pending.json";

test("the unfinished keyed birth keeps its preview key",()=>{
 const db=new Database(":memory:");
 try{expect(db.query("SELECT (? > 0) AS retained").get(law.birthTurns)).toEqual({retained:Number(law.keyRetainedUntilBirthRetires)});}finally{db.close()}
});

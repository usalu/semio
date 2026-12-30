import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import law from "./request-work.json";
import schema from "./request-work.schema.json";

test("a request is refused only when the Source can never open another scope",()=>{
 expect(new Ajv().compile(schema)(law)).toBe(true);
 using db=new Database(":memory:");
 for(const {name,quoted,free,source,units} of law.cases){
  const row=db.query("select case when max(?1,?2)<=?3 then null else min(?4,max(0,?1-1)) end as units").get(free,source,law.scopeWork,quoted);
  expect(row,name).toEqual({units});
 }
});

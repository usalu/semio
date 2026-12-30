import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/📇️history-head/";
const fixture=JSON.parse(readFileSync(root+"📏️budget.json","utf8"));
const schema=JSON.parse(readFileSync(root+"📏️budget.schema.json","utf8"));

test("headed, headless and refused boundaries match an independent SQL oracle",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const decide=db.query("select case when ?1+?2<=?4 then 'headed' when ?1+?3<=?4 then 'headless' else 'refused' end as selection, case when ?1+?2<=?4 then 1 else 2 end as fitCalls");
 const [pack,headed,headless]=[23,147,101];
 for(const row of fixture.cases){const limit=row.limit==="headed"?pack+headed:row.limit==="headless"?pack+headless:pack+headless-1;
  expect(decide.get(pack,headed,headless,limit)).toEqual({selection:row.selection,fitCalls:row.fitCalls});
 }
});

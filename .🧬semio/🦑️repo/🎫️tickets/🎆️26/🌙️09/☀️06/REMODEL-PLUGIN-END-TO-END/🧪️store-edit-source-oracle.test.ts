import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/↩️retraction-and-bounded-history-read-laws/";
const rows=JSON.parse(readFileSync(root+"🧫️source-frontier.json","utf8"));
const schema=JSON.parse(readFileSync(root+"🧫️source-frontier.schema.json","utf8"));

test("the actual stale edit-source cases differ from the original Store frontier",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 using db=new Database(":memory:");
 const compare=db.query("select ?1 = ?2 and ?3 = ?4 as same");
 const revision=Buffer.alloc(32,7);
 for(const row of rows){const current=Buffer.from(revision);if(row.revisionByte!==null)current[row.revisionByte]^=1;
  const result=compare.get(9,9+row.generationDelta,revision,current) as {same:number};
  expect(result.same,row.name).toBe(0);
 }
});

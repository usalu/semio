import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./incarnation-handoff.json";
import {readFileSync} from "node:fs";
test("direct emission retains the captured frontier incarnation",()=>{
 const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs","utf8");
 const direct=source.split("pub fn admit_original_emission(")[1]?.split("pub struct OriginalEmissionAdmission")[0];
 const expression=direct?.match(/original_emission_body:Some\(body\),document_incarnation:([^,]+)/)?.[1];
 expect(expression).toBe("frontier.document_incarnation");
 const db=new Database(":memory:");
 for(const c of fixture.cases){const expected=db.query("select ? as value").get(c.captured) as {value:number|null};expect(expected.value).toBe(c.expected);}
 db.close();
});

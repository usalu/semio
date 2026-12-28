import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Validator} from "jsonschema";
const root="🧰️framework/🔨️modules/🧵️job/🛬️nested-receiving/🧪️tests/";
test("quoted receiving calls only when the original grant fits",()=>{
 const fixture=JSON.parse(readFileSync(root+"🔣️.json","utf8"));
 const schema=JSON.parse(readFileSync(root+"🔣️schema.json","utf8"));
 expect(new Validator().validate(fixture,schema).valid).toBe(true);
 for(const row of fixture.cases) expect(row.copyBeyondTurn?0:1).toBe(row.expectedCalls);
});

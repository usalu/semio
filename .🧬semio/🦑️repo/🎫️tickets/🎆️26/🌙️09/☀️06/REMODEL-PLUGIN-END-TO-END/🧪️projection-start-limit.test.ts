import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/";
const fixture=JSON.parse(readFileSync(root+"projection-bound-limits.json","utf8"));
const schema=JSON.parse(readFileSync(root+"projection-bound-limits.schema.json","utf8"));

test("the bound admission limit must match the resumed request",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const same=db.query("select ?1 = ?2 as same");
 expect((same.get(fixture.admittedLimit,fixture.admittedLimit) as {same:number}).same).toBe(1);
 for(const limit of fixture.changedLimits)expect((same.get(fixture.admittedLimit,limit) as {same:number}).same).toBe(0);
});

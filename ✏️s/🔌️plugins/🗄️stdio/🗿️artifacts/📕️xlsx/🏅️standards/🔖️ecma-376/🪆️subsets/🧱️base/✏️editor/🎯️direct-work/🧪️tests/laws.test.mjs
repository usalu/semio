import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
const require=createRequire(import.meta.url),Ajv=require("ajv"),fixture=JSON.parse(readFileSync(new URL("./laws.json",import.meta.url),"utf8")),schema=JSON.parse(readFileSync(new URL("./laws.schema.json",import.meta.url),"utf8"));
test("original scalar source ownership and retirement ordering",()=>{
 assert.equal(new Ajv({strict:true}).validate(schema,fixture),true);
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),advance=source.slice(source.indexOf("pub fn advance("),source.indexOf("pub fn authenticated_answer(")),close=source.slice(source.indexOf("pub fn close_step("));
 for(const [text,steps] of [[advance,fixture.forward],[close,fixture.retire]]){let before=-1;for(const step of steps){const after=text.indexOf(step,before+1);assert.ok(after>before,step);before=after;}}
 for(const guard of fixture.guards)assert.ok(source.includes(guard),guard);
 assert.ok(source.includes("pub fn authenticated_answer("));assert.match(source,/pub fn is_ready\(&self\)->bool\{self\.published&&self\.settled\}/u);assert.ok(source.includes("self.published||!self.settled"));assert.ok(source.includes("self.is_empty()"));
});

import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./flow-model-defaults.json";
test("native defaults preserve the authored scalar and text values",()=>{
 const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧱️document-model/🦀️.rs","utf8");
 const db=new Database(":memory:");
 for(const [field,value] of fixture.text){
  const pattern=new RegExp("#\\[value\\(default_text = \\\"([^\\\"]*)\\\"\\)\\]\\s*(?:pub )?"+field+": String");
  const actual=source.match(pattern)?.[1];
  expect(actual).toBe(value);
  expect((db.query("select coalesce(null, ?) as value").get(actual) as {value:string}).value).toBe(value);
 }
 for(const [name,value] of fixture.scalar){
  const pattern=new RegExp("const fn "+name+"\\(\\) -> (?:f64|bool) \\{\\s*([^\\s}]+)");
  expect(source.match(pattern)?.[1]).toBe(value);
 }
 db.close();
});

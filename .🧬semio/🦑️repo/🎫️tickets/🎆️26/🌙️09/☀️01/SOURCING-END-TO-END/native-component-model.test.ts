import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import { readFileSync } from "node:fs";
import { join } from "node:path";
const root = process.cwd();
const schema = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️components/🔣️.schema.json"), "utf8"));
const fixture = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️components/🧫️fixture.json"), "utf8"));
test("component handoff is closed and preserves the exact selected identities", () => {
 const validate = new Ajv2020({strict:false}).compile(schema), db = new Database(":memory:");
 try {
  expect(validate(fixture)).toBe(true);
  expect(db.query("select count(*) as n from json_each(?1,'$.models') where json_extract(value,'$.pluginId') in ('puzzle','sourcing')").get(JSON.stringify(fixture))).toEqual({n:2});
  for (const change of [(x:any)=>x.version=2,(x:any)=>x.sourceDigest="bad",(x:any)=>x.models[0].extra=true,(x:any)=>delete x.models[0].receipt,(x:any)=>x.extra=true]) { const x=structuredClone(fixture); change(x); expect(validate(x)).toBe(false); }
 } finally { db.close(); }
});

import { test, expect } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixture from "./🔣️preview-scroll.json" with { type: "json" };
test("only overflowing read-only previews acquire scroll focus", () => {
 const schema = { type:"object", additionalProperties:false, required:["cases"], properties:{cases:{type:"array",items:{type:"object",additionalProperties:false,required:["id","interactive","height","content","focus"],properties:{id:{type:"string"},interactive:{type:"boolean"},height:{type:"number"},content:{type:"number"},focus:{type:"boolean"}}}}}};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true); const db=new Database(":memory:");
 try { for(const row of fixture.cases) { const result=db.query("select (?1 = 0 and ?2 > ?3 + 1) as focus").get(row.interactive?1:0,row.content,row.height) as {focus:number}; expect(Boolean(result.focus)).toBe(row.focus); } } finally { db.close(); }
});

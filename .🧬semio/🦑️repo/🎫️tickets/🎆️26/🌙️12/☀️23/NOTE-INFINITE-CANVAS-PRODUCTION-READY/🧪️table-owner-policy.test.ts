import { test, expect } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixture from "./🔣️table-owner-policy.json" with { type: "json" };
test("host owner policy has an independent SQL oracle", () => {
 const schema = { type:"object", additionalProperties:false, required:["cases"], properties:{cases:{type:"array",items:{type:"object",additionalProperties:false,required:["id","owner","stored","active","expected"],properties:{id:{type:"string"},owner:{type:["string","null"]},stored:{type:"string"},active:{type:"boolean"},expected:{type:"boolean"}}}}}};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true); const db=new Database(":memory:");
 try { for(const row of fixture.cases) { const result=db.query("select (?1 is not null and ?2 = 1 and ?1 = ?3) as allowed").get(row.owner,row.active?1:0,row.stored) as {allowed:number}; expect(Boolean(result.allowed)).toBe(row.expected); } } finally { db.close(); }
});

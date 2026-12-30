import { expect, test } from "bun:test";
import Ajv from "ajv";
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/🔬️unit/🔣️archive-read-cases.json";
test("neutral Store read scenarios carry exact extents and expected custody decisions", async () => {
 const fixture=await Bun.file(path).json();
 const entry={type:"object",additionalProperties:false,required:["value","rootByte","extent"],properties:{value:{type:"integer",minimum:1,maximum:255},rootByte:{type:"integer",minimum:1,maximum:255},extent:{type:"integer",minimum:1,maximum:255}}};
 const schema={type:"object",required:["version","before","after","cases"],properties:{version:{const:1},before:entry,after:entry,cases:{type:"object",required:["current","foreign","stale","fresh","revokedDuringRead"],additionalProperties:{type:"boolean"}}},additionalProperties:false};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 for (const row of [fixture.before,fixture.after]) expect([row.rootByte,row.extent]).toEqual([row.value,row.value]);
 expect(fixture.cases).toEqual({current:true,foreign:false,stale:false,fresh:true,revokedDuringRead:false});
 expect(fixture.before.value).not.toBe(fixture.after.value);
});

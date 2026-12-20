import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
const read=(path:string)=>JSON.parse(readFileSync(new URL(path,import.meta.url),"utf8"));
const fixture=read("🧫️font-family.json"),schema=read("🧬️font-family.json");
test("catalog choices and direct graph bindings satisfy the shared schema",()=>{
 const validate=new Ajv2020({strict:false}).compile(schema);expect(validate(fixture)).toBe(true);
 expect(new Set(fixture.options.map((option:{value:string})=>option.value)).size).toBe(4);
 for(const row of fixture.cases)expect(row.choice).toBe(row.connected&&row.schema==="text"&&row.targetKind===fixture.operator&&row.targetPort===fixture.port);
});

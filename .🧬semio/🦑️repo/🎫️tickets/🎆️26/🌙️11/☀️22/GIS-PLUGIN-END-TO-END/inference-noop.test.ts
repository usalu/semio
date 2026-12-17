import { expect,test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

test("unbound inference remains a no-op and artifact binding stays unavailable",()=>{
 const rows=readFileSync(new URL("./inference-noop.tsv",import.meta.url),"utf8").trim().split("\n").map(line=>{const [name,artifact,binding,outcome]=line.split("\t");return {name,artifact,binding,outcome};});
 const schema={type:"array",minItems:3,items:{type:"object",additionalProperties:false,required:["name","artifact","binding","outcome"],properties:{name:{type:"string"},artifact:{enum:["0","1"]},binding:{enum:["0","1"]},outcome:{enum:["none","error"]}}}};
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 for(const row of rows)expect(row.outcome).toBe(row.artifact==="0"?"none":"error");
});

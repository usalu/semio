import { expect,test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

test("heavy admission books the whole request",()=>{
 const rows=readFileSync(new URL("./cases.tsv",import.meta.url),"utf8").trim().split("\n").map(line=>{const [name,heavy,minimum,preferred,jobs,shrink]=line.split("\t");return {name,heavy,minimum:Number(minimum),preferred:Number(preferred),jobs:Number(jobs),shrink};});
 const positive={type:"integer",minimum:1},schema={type:"array",minItems:4,items:{type:"object",additionalProperties:false,required:["name","heavy","minimum","preferred","jobs","shrink"],properties:{name:{type:"string"},heavy:{enum:["0","1"]},minimum:positive,preferred:positive,jobs:positive,shrink:{enum:["0","1"]}}}};
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 for(const row of rows){expect(row.jobs).toBe(row.heavy==="1"?row.preferred:row.minimum);expect(row.shrink).toBe(row.heavy==="1"?"0":"1");}
});

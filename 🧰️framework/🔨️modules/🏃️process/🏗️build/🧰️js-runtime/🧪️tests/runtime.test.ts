import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

test("runtime precedence corpus has independent schema and oracle", () => {
 const rows=readFileSync(new URL("./cases.tsv",import.meta.url),"utf8").trim().split("\n").map(line=>{const [name,install,first,second,expected]=line.split("\t");return {name,install,first,second,expected};});
 const schema={type:"array",minItems:4,items:{type:"object",additionalProperties:false,required:["name","install","first","second","expected"],properties:{name:{type:"string",minLength:1},install:{enum:["0","1"]},first:{enum:["0","1"]},second:{enum:["0","1"]},expected:{enum:["install","first","second","none"]}}}};
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 for(const row of rows) expect(row.expected).toBe(row.install==="1"?"install":row.first==="1"?"first":row.second==="1"?"second":"none");
});

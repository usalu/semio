import { expect,test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

test("standard formats agree with independent locale formatting",()=>{
 const rows=readFileSync(new URL("./cases.tsv",import.meta.url),"utf8").trim().split("\n").map(line=>{const [id,code,value,en,de]=line.split("\t");return {id:Number(id),code,value:Number(value),en,de};});
 const schema={type:"array",minItems:6,items:{type:"object",additionalProperties:false,required:["id","code","value","en","de"],properties:{id:{enum:[1,2,3,4,9,10]},code:{type:"string"},value:{type:"number"},en:{type:"string"},de:{type:"string"}}}};
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 for(const row of rows){const digits=[2,4,10].includes(row.id)?2:0,group=[3,4].includes(row.id),percent=[9,10].includes(row.id),value=percent?row.value*100:row.value;for(const [locale,key] of [["en-US","en"],["de-DE","de"]] as const){const result=new Intl.NumberFormat(locale,{useGrouping:group,minimumFractionDigits:digits,maximumFractionDigits:digits}).format(value)+(percent?"%":"");expect(row[key]).toBe(result);}}
});

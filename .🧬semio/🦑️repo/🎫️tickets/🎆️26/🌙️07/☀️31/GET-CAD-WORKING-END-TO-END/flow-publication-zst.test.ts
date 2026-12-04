import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./flow-publication-zst-cases.json" with {type:"json"};

test("pending child mutations retain logical items and only physical backing",()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:5,items:{type:"object",required:["name","length","size","capacityPresent","required"],properties:{name:{type:"string"},length:{type:"integer",minimum:0},size:{type:"integer",minimum:0},capacityPresent:{type:"boolean"},required:{type:"boolean"}}}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs","utf8");
 expect(source).toMatch(/fn mutation_vec_needs_retirement<T>\(.*?\).*?\{[^}]*!values\.is_empty\(\)[^}]*size_of::<T>\(\)[^}]*values\.capacity\(\)/s);
 expect(source.match(/mutation_vec_needs_retirement\(&self\.artifact_mutations\)/g)?.length).toBe(3);
 const db=new Database(":memory:");try{for(const row of cases.cases){const got=db.query("select (?1>0 or (?2>0 and ?3)) as required").get(row.length,row.size,Number(row.capacityPresent)) as {required:number};expect(Boolean(got.required),row.name).toBe(row.required);}}finally{db.close();}
});

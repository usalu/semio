import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
test("compiler codegen vectors have a shared bounded admission schema",()=>{const rows=readFileSync(new URL("./🔣️codegen.tsv",import.meta.url),"utf8").trim().split("\n").map(line=>line.split("\t"));for(const name of ["AdmitRequestV1","CachedRequestV1"]){const field=(schema.definitions as any)[name].properties.codegenUnits;expect(field).toBeDefined();const validate=new Ajv({strict:true}).compile(field);for(const [,expected] of rows)if(expected!=="-")expect(validate(expected==="!"?0:Number(expected))).toBe(expected!=="!");for(const value of [0,-1,1.5,"8",null])expect(validate(value)).toBe(false);}});

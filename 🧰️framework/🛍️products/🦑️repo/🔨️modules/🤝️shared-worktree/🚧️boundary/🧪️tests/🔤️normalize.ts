import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import table from "../🔤️normalize/🔣️.json" with {type:"json"};
import vectors from "./🧫️fixtures/normalize.json" with {type:"json"};
import {computeNormalizeTableV1,renderNormalizeTableV1} from "../🔤️normalize/📜️script.ts";

const compile=(name:string)=>new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});

test("the normalization table and the vectors satisfy the closed schema",()=>{
 const tables=compile("NormalizeTable"),cases=compile("NormalizeVectors");
 expect(tables(table),JSON.stringify(tables.errors?.[0])).toBe(true);
 expect(cases(vectors),JSON.stringify(cases.errors?.[0])).toBe(true);
});

test("the checked-in table equals the one this runtime computes",()=>{
 expect<string|undefined>(table.unicode).toBe(process.versions.unicode);
 expect(renderNormalizeTableV1(computeNormalizeTableV1())).toBe(readFileSync(new URL("../🔤️normalize/🔣️.json",import.meta.url),"utf8"));
});

test("every vector is the NFC of the reference runtime, and NFC is idempotent",()=>{
 expect(vectors.cases.length).toBeGreaterThan(1000);
 for(const [input,wanted] of vectors.cases as [string,string][]){expect(input.normalize("NFC")).toBe(wanted);expect(wanted.normalize("NFC")).toBe(wanted);}
});

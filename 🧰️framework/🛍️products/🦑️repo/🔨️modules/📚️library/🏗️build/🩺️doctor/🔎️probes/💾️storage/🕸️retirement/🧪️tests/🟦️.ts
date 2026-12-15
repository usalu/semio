import {expect,test} from "bun:test";
import Ajv from "ajv";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import schema from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json";

type Vector={id:string;intent?:unknown;raw?:string;schemaValid:boolean;verdict:"ok"|"closed-intent"};
const cases=vectors.cases as Vector[];
const text=(row:Vector):string=>row.raw??JSON.stringify(row.intent);
const ajv=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/RetirementIntent"});
const parse=(row:Vector):unknown=>{try{return JSON.parse(text(row));}catch{return undefined;}};

test("every vector is accepted or refused by the closed retirement intent schema under an independent Ajv exactly as the vectors state",()=>{
 for(const row of cases)expect(ajv(parse(row)),row.id).toBe(row.schemaValid);
});

test("the repository validator reaches the verdict of every vector, so the Rust doctor that reads the same schema refuses the same intents",()=>{
 const definition={definitions:schema.definitions,$ref:"#/definitions/RetirementIntent"};
 for(const row of cases){
  const value=parse(row);
  expect(value===undefined?false:validateJsonSchemaSubset(definition,value,definition).length===0,row.id).toBe(row.schemaValid);
  expect(row.verdict,row.id).toBe(row.schemaValid?"ok":"closed-intent");
 }
});

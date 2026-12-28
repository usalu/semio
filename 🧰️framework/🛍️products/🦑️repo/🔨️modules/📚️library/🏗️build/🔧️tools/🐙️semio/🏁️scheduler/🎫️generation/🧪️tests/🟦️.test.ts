import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import {readTaskGenerationReceiptDataV1} from "../🟦️.ts";
test("neutral receipt admits only the declared producer, graph and exact output owner set",()=>{
 const ajv=new Ajv({strict:false});const valid=ajv.compile(schema),db=new Database(":memory:");
 const oracle=db.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and ?7 = ?8 as accepted");
 try{for(const kind of ["valid","producer","graph","path","owner","duplicate","missing"]){
  const receipt=structuredClone(fixture.receipt),declaration=fixture.declaration;
  if(kind==="producer")receipt.producer="foreign:build";if(kind==="graph")receipt.graph="c".repeat(64);if(kind==="path")receipt.artifacts[0].path="products/other";if(kind==="owner")receipt.artifacts[0].owner="foreign";if(kind==="duplicate")receipt.artifacts.push(structuredClone(receipt.artifacts[0]));if(kind==="missing")receipt.artifacts=[];
  const shape=valid(receipt),row=receipt.artifacts[0],expected=(oracle.get(receipt.producer,declaration.producer,receipt.graph,declaration.graph,row?.path??"",declaration.outputs[0].path,row?.owner??"",declaration.outputs[0].owner) as {accepted:number}).accepted===1&&receipt.artifacts.length===1;
  expect(shape&&expected).toBe(kind==="valid");if(kind==="valid")expect(readTaskGenerationReceiptDataV1(receipt,declaration)).toEqual(receipt);else expect(()=>readTaskGenerationReceiptDataV1(receipt,declaration)).toThrow();
 }}finally{db.close();}
});

test("receipt requires a complete canonical file inventory and immutable copied data",()=>{const missing=structuredClone(fixture.receipt);missing.artifacts[0].files.shift();expect(()=>readTaskGenerationReceiptDataV1(missing,fixture.declaration)).toThrow();const duplicate=structuredClone(fixture.receipt);duplicate.artifacts[0].files.push(duplicate.artifacts[0].files[0]);expect(()=>readTaskGenerationReceiptDataV1(duplicate,fixture.declaration)).toThrow();const copied=readTaskGenerationReceiptDataV1(fixture.receipt,fixture.declaration);expect(Object.isFrozen(copied.artifacts[0].files[0])).toBe(true);expect(copied).not.toBe(fixture.receipt);});

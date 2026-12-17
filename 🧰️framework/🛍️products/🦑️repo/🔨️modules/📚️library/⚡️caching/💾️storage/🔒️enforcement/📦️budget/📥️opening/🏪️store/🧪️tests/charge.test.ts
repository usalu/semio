import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireRepositoryProductsChargeV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./charge.json" with {type:"json"};

test("a Products receipt must agree with the committed allocation and the requested budget",()=>{
 const oracle=new Ajv({strict:false}).compile(schema),db=new Database(":memory:");
 try{
  const owner=db.query("SELECT count(*) AS owners, sum(CASE WHEN json_extract(value,'$.id')=?2 AND json_extract(value,'$.bytes')=?3 AND json_extract(value,'$.kind')='artifact-publication' AND json_extract(value,'$.phase')='committed' THEN 1 ELSE 0 END) AS matches FROM json_each(?1) WHERE json_extract(value,'$.owner')='repository:products-store'");
  for(const row of fixture.cases){
   const observed=owner.get(JSON.stringify(row.allocations),row.receipt.allocation,row.receipt.bytes) as {owners:number;matches:number|null};
   const accepted=oracle(row.receipt)&&row.receipt.owner==="repository:products-store"&&observed.owners===1&&observed.matches===1&&(row.expectedBytes===null||row.receipt.bytes===row.expectedBytes);
   expect(accepted,row.name).toBe(row.accepted);
   const check=()=>requireRepositoryProductsChargeV1(row.receipt,row.allocations,row.expectedBytes??undefined);
   if(row.accepted)expect(check(),row.name).toEqual(row.receipt);else expect(check,row.name).toThrow();
  }
 }finally{db.close();}
});

test("the mounted compiler admits only its exact receipt owner",()=>{
 const oracle=new Ajv({strict:false}).compile(schema);
 for(const row of fixture.storeOwnerCases){
  const receipt={version:1,allocation:"a".repeat(32),owner:row.owner,bytes:33554432};
  expect(oracle(receipt),row.owner).toBe(row.accepted);
  expect(validateJsonSchemaSubset(schema,receipt).length===0,row.owner).toBe(row.accepted);
 }
});

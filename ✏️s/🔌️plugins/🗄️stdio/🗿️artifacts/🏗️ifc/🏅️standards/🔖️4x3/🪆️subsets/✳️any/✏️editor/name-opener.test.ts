import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "./name-opener.schema.json";
import cases from "./name-opener-cases.json";

test("neutral selected Name cases match independent schema validation",()=>{
 const valid=new Ajv().compile(schema);
 for(const row of cases){
  const name="name" in row ? row.name : row.unit!.repeat(row.repeat!);
  expect({id:row.id,accepted:valid({entity:row.entity,entityId:"entityId" in row ? row.entityId : 16,name})}).toEqual({id:row.id,accepted:row.accepted});
 }
});

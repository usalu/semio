import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./physical-charges.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import compact from "../../🧬️schema/🗜️runtime/🔣️.json" with {type:"json"};
import projection from "../../🧪️tests/💳️charge-report/🔣️.json" with {type:"json"};

test("physical roster vectors follow SQLite and the authored cap",()=>{
 const db=new Database(":memory:");
 try {
  for(const row of fixture.cases){
   const ids=db.query("select json_extract(value,'$.id') id from json_each(?1) where json_type(value,'$.nestedIn') is null and json_type(value,'$.lentSinceMs') is null order by id").all(JSON.stringify(row.ledger)) as {id:string}[];
   expect(ids.map(x=>x.id),row.name).toEqual(row.expected);
  }
  expect(compact.definitions.Protocol).toEqual(schema.definitions.Protocol);
  expect(Reflect.get(schema.definitions.Protocol.const,"maximumChargeRows")).toBe(projection.limit);
  expect(compact.definitions.StatusReader).toEqual(schema.definitions.StatusReader);
  expect(schema.definitions.GrantCharges.properties.rows.maxItems).toBe(schema.definitions.StatusReader.const.maximumRosterEntries);
  const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/GrantCharges"});
  expect(validate({decisionAtMs:fixture.now,activeCount:1,truncated:false,committedMegabytes:1000,unrealizedMegabytes:800,rows:[{id:"parent00",basis:"grant",reservedMegabytes:1000,creditedMegabytes:200,committedMegabytes:1000,unrealizedMegabytes:800}]})).toBe(true);
  expect(validate({decisionAtMs:fixture.now,activeCount:1,truncated:true,committedMegabytes:1000,unrealizedMegabytes:800,rows:[]})).toBe(false);
 } finally {db.close();}
});

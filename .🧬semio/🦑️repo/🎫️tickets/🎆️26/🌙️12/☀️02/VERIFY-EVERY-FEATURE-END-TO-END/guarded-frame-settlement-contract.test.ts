import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./guarded-frame-settlement-cases.json";
import schema from "./guarded-frame-settlement-cases.schema.json";

test("guarded frame settlement contract holds until paid acceptance and both owners agree",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const select=db.query<{outcome:string},[string]>(`select case when json_extract(?1,'$.pending') or not json_extract(?1,'$.handback') or not json_extract(?1,'$.continuation') then 'held' when not json_extract(?1,'$.sameSource') or not json_extract(?1,'$.revision') or not json_extract(?1,'$.ack') or not json_extract(?1,'$.kernel') then 'refused' else 'committed' end as outcome`);
 for(const operation of fixture.operations)for(const row of fixture.cases){
  const oracle=select.get(JSON.stringify(row))!.outcome;
  expect(oracle).toBe(row.outcome);
  const local={epoch:1,commits:0},kernel={epoch:1,commits:0};
  const exposed=!row.pending&&row.handback;
  const accepted=exposed&&row.continuation&&row.sameSource&&row.revision&&row.ack;
  if(accepted&&row.kernel){kernel.commits++;kernel.epoch++;local.commits++;local.epoch++;}
  expect([kernel.commits,local.commits,kernel.epoch,local.epoch]).toEqual(row.outcome==="committed"?[1,1,2,2]:[0,0,1,1]);
  expect(operation.length).toBeGreaterThan(0);
 }
});

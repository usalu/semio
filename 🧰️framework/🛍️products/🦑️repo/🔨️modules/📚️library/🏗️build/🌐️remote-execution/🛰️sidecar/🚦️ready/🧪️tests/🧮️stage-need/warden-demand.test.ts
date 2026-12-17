import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readyStageWardenHoldsV1} from "../../🟦️.ts";
import rows from "./warden-demand.json" with {type:"json"};
import schema from "./warden-demand.schema.json" with {type:"json"};

test("stage guard charges the floor and learned demand",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of rows){
  const oracle=db.query("select case when ?1=0 then 0 when ?2='guard' and ?3-?4-?5>=?6 then 0 else 1 end held").get(Number(row.hold),row.level,row.available,row.floor,row.need,row.guard) as {held:number};
  expect(!!oracle.held,row.id).toBe(row.expected);
  const state={hold:row.hold,atMs:100000,level:row.level as "calm"|"guard"|"danger",host:{availableMegabytes:row.available},guardMegabytes:row.guard,suspended:[]};
  expect(readyStageWardenHoldsV1(state,row.floor,row.need,100000),row.id).toBe(row.expected);
 }}finally{db.close();}
});

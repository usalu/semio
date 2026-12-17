import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {dependencyMaintenanceV1} from "../🟦️.ts";

test("held consumers defer global retirement and refuse unfunded reclamation",()=>{
 const db=new Database(":memory:");try{expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);for(const row of cases){
  const oracle=db.query<{maintenance:number;refuse:number},[string]>("select json_extract(?1,'$.repository')=json_extract(?1,'$.original') maintenance, json_extract(?1,'$.repository')<>json_extract(?1,'$.original') and json_extract(?1,'$.pressure') refuse").get(JSON.stringify(row))!;
  expect(dependencyMaintenanceV1(row.repository,row.original,row.pressure),row.id).toEqual({maintenance:Boolean(oracle.maintenance),refuse:Boolean(oracle.refuse)});
  expect({maintenance:Boolean(oracle.maintenance),refuse:Boolean(oracle.refuse)},row.id).toEqual({maintenance:row.maintenance,refuse:row.refuse});
 }}finally{db.close();}
});

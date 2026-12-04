import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json" with {type:"json"};
import {playgroundComponentPassesV1} from "../🟦️.ts";

test("prototype component passes preserve host order, selection and singleton plans",()=>{
 const validate=new Ajv({strict:true}).compile({type:"array",items:{type:"object",additionalProperties:false,required:["host","missing","fresh","strategy","passes"],properties:{host:{type:"string"},missing:{type:"array",uniqueItems:true,items:{type:"string"}},fresh:{type:"boolean"},strategy:{enum:["grouped","per-component"]},passes:{type:"array",items:{type:"object",additionalProperties:false,required:["selected","freshLane"],properties:{selected:{type:"array",minItems:1,items:{type:"string"}},freshLane:{type:"boolean"}}}}}}});
 expect(validate(cases)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of cases){
  const actual=playgroundComponentPassesV1(row.host,new Set(row.missing),row.fresh,row.strategy as "grouped"|"per-component").map(pass=>({selected:[...pass.selected],freshLane:pass.freshLane}));
  expect(actual).toEqual(row.passes);
  if(row.strategy==="per-component"){
   const oracle=db.query(`WITH selected AS (SELECT value AS id, CAST(key AS INTEGER) AS position FROM json_each(?1)), ordered AS (SELECT id FROM selected WHERE id != ?2 ORDER BY position) SELECT json_group_array(id) AS ids FROM (SELECT ?2 AS id WHERE ?3 OR EXISTS(SELECT 1 FROM selected WHERE id=?2) UNION ALL SELECT id FROM ordered)`).get(JSON.stringify(row.missing),row.host,row.fresh?1:0) as {ids:string};
   expect(actual.map(pass=>pass.selected[0])).toEqual(JSON.parse(oracle.ids));
   expect(actual.every(pass=>pass.selected.length===1)).toBe(true);
  }
 }}finally{db.close();}
 expect(()=>playgroundComponentPassesV1("",new Set(),true)).toThrow();
});

import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {surfaceActionArgs} from "../surface-action.ts";

test("surface actions preserve payload while binding actual surface and optional window",()=>{
 const validate=new Ajv().compile({type:"array",items:{type:"object",required:["surface","args","expected"],properties:{surface:{type:"string"},args:{type:["object","null"]},window:{type:"string"},expected:{type:"object"}}}});expect(validate(cases)).toBe(true);
 const db=new Database(":memory:");try{for(const row of cases){const args=row.args??undefined,before=JSON.stringify(args),actual=surfaceActionArgs(row.surface,args,row.window);const oracle=db.query("select json_patch(json_patch(coalesce(?1, '{}'), json_object('surfaceId', ?2)), case when ?3 is null then '{}' else json_object('windowId',?3) end) as value").get(JSON.stringify(args??{}),row.surface,row.window??null) as {value:string};expect(actual).toEqual(row.expected);expect(actual).toEqual(JSON.parse(oracle.value));expect(JSON.stringify(args)).toBe(before);}}finally{db.close();}
});

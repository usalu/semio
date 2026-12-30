import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {join} from "node:path";

test("the shared room applicability vectors match SQLite",()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dir,"../../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌡️minimum-scope.json"),"utf8"));
 const validate=new Ajv().compile({type:"array",minItems:1,items:{type:"object",required:["id","room","mode","heatedRoom","direct","connected","occupied","section","expected"],properties:{id:{type:"string"},room:{type:"string"},mode:{type:"string"},heatedRoom:{type:"string"},direct:{type:["number","null"]},connected:{type:["number","null"]},occupied:{type:"string"},section:{enum:["5","6","8"]},expected:{enum:["Info","NotApplicable","UnverifiedBasis"]}},additionalProperties:false}});
 expect(validate(rows)).toBe(true);
 const db=new Database(":memory:");try{
  const query=db.query(`SELECT CASE WHEN trim(?1)='' THEN 'UnverifiedBasis' WHEN ?2='8' THEN CASE ?3 WHEN 'yes' THEN 'Info' WHEN 'no' THEN 'NotApplicable' ELSE 'UnverifiedBasis' END WHEN ?4='unheated' THEN 'NotApplicable' WHEN ?4='direct' AND ?5 IS NOT NULL THEN CASE WHEN ?5 >= CASE ?2 WHEN '5' THEN 12 ELSE 19 END THEN 'Info' ELSE 'NotApplicable' END WHEN ?4='connected' AND trim(?6)<>'' AND ?7 IS NOT NULL THEN CASE WHEN ?7 >= CASE ?2 WHEN '5' THEN 12 ELSE 19 END THEN 'Info' ELSE 'NotApplicable' END ELSE 'UnverifiedBasis' END AS status`);
  for(const row of rows){const result=query.get(row.room,row.section,row.occupied,row.mode,row.direct,row.heatedRoom,row.connected) as {status:string};expect(result.status,row.id).toBe(row.expected);}
 }finally{db.close();}
});

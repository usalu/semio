import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{buildOperationRequiresV1}from"../🟦️.ts";
import catalogue from"../🔣️catalog.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/📦️requirements.json"with{type:"json"};

test("Semio Inputs projects an admitted Graph without installing task dependencies",()=>{
 expect(new Ajv({strict:true,allowUnionTypes:true}).compile(schema)(catalogue)).toBe(true);
 const database=new Database(":memory:");
 try{
  const independent=database.query(`SELECT coalesce(
   (SELECT entry.value FROM json_each(op.value, '$.toolRequirements') entry WHERE entry.key = ?1),
   json_extract(op.value, '$.requires')
  ) AS requirement FROM json_each(?2,'$.operations') op WHERE json_extract(op.value, '$.name') = ?3`);
  for(const row of fixture.cases){
   const answer=independent.get(row.tool,JSON.stringify(catalogue),row.operation) as {requirement:string}|null;
   expect(answer?.requirement??"dependencies").toBe(row.requires);
   expect<string>(buildOperationRequiresV1(row.operation,row.tool??undefined)).toBe(row.requires);
  }
 }finally{database.close();}
});

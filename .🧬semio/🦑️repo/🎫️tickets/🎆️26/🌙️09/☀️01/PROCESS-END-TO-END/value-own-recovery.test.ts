import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/own-recovery.json";

test("shared frame recovery vectors follow the independent pending-state oracle",()=>{
 const keys=["unanchoredPending","emptyPending","requestPending","clearedPending"] as const;
 const schema={type:"object",additionalProperties:false,required:keys,properties:Object.fromEntries(keys.map(key=>[key,{type:"boolean"}]))};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try {
  const query=db.query("select ?1 and ?2 as pending");
  const cases=[[false,false],[true,false],[true,true],[true,false]] as const;
  for(const [index,key] of keys.entries()){const [anchored,request]=cases[index]!;const result=query.get(Number(anchored),Number(request)) as {pending:number};expect(fixture[key]).toBe(Boolean(result.pending));}
 } finally {db.close();}
});

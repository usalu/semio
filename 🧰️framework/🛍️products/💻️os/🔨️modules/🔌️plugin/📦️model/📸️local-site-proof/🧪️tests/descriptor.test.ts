import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import vectors from "./descriptor-vectors.json" with {type:"json"};
import schema from "./descriptor-schema.json" with {type:"json"};
import {requireExactLocalSiteDescriptorV1} from "../📄️descriptor.ts";

test("snapshot descriptors bind both exact authored files to the held model",()=>{
 expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of vectors){
  const expected=(db.query("select length(?1)>0 and length(?3)>0 and ?1=?2 and ?3=?4 as ok").get(row.authoredJson,row.modelJson,row.authoredPack,row.modelPack) as {ok:number}).ok===1;
  expect(row.accepted).toBe(expected);
  const bytes=(value:string)=>Uint8Array.from(Buffer.from(value,"hex"));
  const invoke=()=>requireExactLocalSiteDescriptorV1({json:bytes(row.authoredJson),pack:bytes(row.authoredPack)},{json:bytes(row.modelJson),pack:bytes(row.modelPack)});
  if(expected)expect(invoke).not.toThrow();else expect(invoke).toThrow();
 }}finally{db.close()}
});

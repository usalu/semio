import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("retained component claim requires issued scopes and a closed source identity",async()=>{
 const api=await import("../🟦️.ts"),validate=new Ajv().compile(schema),db=new Database(":memory:");try{
  expect(validate({sourceRoot:"/cut",sourceDigest:"a".repeat(64)})).toBe(true);expect(validate({sourceRoot:"/cut",sourceDigest:"a".repeat(64),extra:true})).toBe(false);
  for(const row of fixture.cases){const expected=Boolean(db.query("select ? and ? and ? and ?").values(Number(row.invocation),Number(row.batch),Number(row.source),Number(row.selection))[0]![0]);expect(expected).toBe(row.accept);}
  expect(()=>api.requireRetainedComponentClaimV1({},{} as never,{} as never)).toThrow();
  await expect(api.withRetainedComponentClaimV1({} as never,{} as never,{} as never,async()=>{})).rejects.toThrow();
 }finally{db.close();}
});

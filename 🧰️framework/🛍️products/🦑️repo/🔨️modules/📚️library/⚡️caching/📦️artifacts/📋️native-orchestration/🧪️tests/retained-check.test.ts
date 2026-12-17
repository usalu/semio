import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { loadProductFunctionsV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from "./retained-check.json" with {type:"json"};
test("the retained Cargo check dispatch requires its real owner",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:3}}},fixture)).toBe(true);
 const api=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["retainedCargoCheckOwnerV1"],{}),db=new Database(":memory:");
 try{for(const row of fixture.cases){let calls=0;const actual=()=>{calls++;};const candidate=row.owner==="function"?actual:row.owner==="invalid"?"not-a-function":undefined;const expected=(db.query("select ? = 'function'").values(row.owner)[0] as number[])[0]===1;expect(expected).toBe(row.accept);if(expected){expect(api.retainedCargoCheckOwnerV1({withRetainedCargoCheckV1:candidate})).toBe(actual);}else expect(()=>api.retainedCargoCheckOwnerV1({withRetainedCargoCheckV1:candidate})).toThrow();expect(calls).toBe(0);}}finally{db.close();}
});

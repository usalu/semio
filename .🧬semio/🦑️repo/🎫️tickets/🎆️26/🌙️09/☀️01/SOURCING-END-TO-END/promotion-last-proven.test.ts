import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from "./promotion-last-proven.json" with {type:"json"};
test("refused candidate uses only an issued optional last-proven owner",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:2}}},fixture)).toBe(true);
 const path=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts"),api=await loadProductFunctionsV1(new URL(`file://${path}`),["lastProvenOnRefusalV1"],{}),db=new Database(":memory:");
 try{for(const row of fixture.cases){let calls=0;const owner=row.owner==="present"?()=>{calls++;return {held:["a"],files:[]};}:undefined;const result=api.lastProvenOnRefusalV1(owner,[],[],()=>[]);const expected=(db.query("select case when ? = 'present' then 'settled' else 'blocked' end").values(row.owner)[0] as string[])[0];expect(expected).toBe(row.expected);expect(result===undefined?"blocked":"settled").toBe(expected);expect(calls).toBe(row.calls);}}finally{db.close();}
});

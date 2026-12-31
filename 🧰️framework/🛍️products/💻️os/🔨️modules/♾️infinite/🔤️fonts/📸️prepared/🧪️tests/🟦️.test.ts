import {test,expect} from "bun:test";
import {sealRetainedFontPreparationV1,withRetainedFontArtifactV1} from "../🟦️.ts";

test("forged retained font claims fail closed",async()=>{
 expect(()=>sealRetainedFontPreparationV1({},{} as never,{} as never,{} as never)).toThrow();
 await expect(withRetainedFontArtifactV1({} as never,{} as never,{} as never,async()=>{})).rejects.toThrow();
});

test("neutral font selection agrees with SQLite and schema",async()=>{
 const {Database}=await import("bun:sqlite"),{validateJsonSchemaSubset}=await import("../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"),schema=(await import("../🧬️schema/🔣️.json")).default,fixture=(await import("./🔣️.json")).default,db=new Database(":memory:");
 try{for(const row of fixture.cases){const actual=validateJsonSchemaSubset(schema.definitions.Selection,row.value).length===0;const sqlite=db.query("select json(?1)=json(?2) as accepted").get(JSON.stringify(row.value),JSON.stringify(schema.definitions.Selection.const)) as {accepted:number};expect(actual).toBe(row.accepted);expect(Boolean(sqlite.accepted)).toBe(row.accepted);}}finally{db.close();}
});

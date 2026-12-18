import {test,expect} from "bun:test";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../../../🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};
import rows from "./intent-schema.json" with {type:"json"};
/** 🧾️ Every intent field the product key hashes is admitted by the schema, and nothing else is. */
test("product intent schema admits exactly the hashed fields",()=>{for(const row of rows)expect([row.name,validateJsonSchemaSubset({...schema,$ref:"#/definitions/ProductIntent"},row.intent).length===0]).toEqual([row.name,row.valid]);});

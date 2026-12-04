import {validateJsonSchemaSubset} from "../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type OwnedSourceEditPayloadV1=Readonly<{version:1;kind:"source-edit";reason:"bytes"|"vanished";path:string}>;
/** 🧬️ Validates payload data only; it does not confer child or completion authority. */
export function readOwnedSourceEditPayloadV1(value:unknown):OwnedSourceEditPayloadV1{if(validateJsonSchemaSubset(schema,value).length)throw Error("Invalid owned source edit payload");return Object.freeze({...value as OwnedSourceEditPayloadV1});}

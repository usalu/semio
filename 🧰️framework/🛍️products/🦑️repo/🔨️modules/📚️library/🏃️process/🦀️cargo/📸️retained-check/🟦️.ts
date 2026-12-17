import {isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type RetainedCargoCheckRequestV1=Readonly<{version:1;root:string;digest:string;manifest:string}>;

/** 📥️ Reads the closed selection before acquiring any compiler resources. */
export function readRetainedCargoCheckRequestV1(value:unknown):RetainedCargoCheckRequestV1{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed retained Cargo check required");
 const row=value as RetainedCargoCheckRequestV1;
 if(!isAbsolute(row.root)||resolve(row.root)!==row.root||row.manifest.split("/").some(part=>part==="."||part===".."||part.endsWith(".")||part.endsWith(" ")))throw Error("Canonical retained Cargo check paths required");
 return Object.freeze({...row});
}

/** 📍 Selects Cargo arguments only for the exact held generation and physical manifest. */
export function retainedCargoCheckSelectionV1(request:RetainedCargoCheckRequestV1,held:Readonly<{root:string;digest:string}>,physicalManifest:string){
 const manifest=join(request.root,request.manifest);
 if(held.root!==request.root||held.digest!==request.digest||physicalManifest!==manifest)throw Error("Exact held Cargo check source and manifest required");
 return Object.freeze({cwd:held.root,manifest,arguments:Object.freeze(["check","--locked","--lib","--bins","--manifest-path",manifest])});
}
